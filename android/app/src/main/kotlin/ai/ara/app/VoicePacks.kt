package ai.ara.app

import android.content.Context
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

/**
 * Offline voice packs (whisper.cpp models) — see docs/VOICE_DESIGN.md.
 * Catalog ships in assets/voice_packs.json with a verified SHA-256 per pack;
 * a pack is only usable after its checksum matches. Downloads resume from a
 * `.part` file with an HTTP Range header, same convention as the model
 * manager in the Rust core.
 */
data class VoicePack(
    val id: String,
    val nameAr: String,
    val nameEn: String,
    val tier: String,
    val modelFile: String,
    val sizeBytes: Long,
    val sha256: String,
    val sourceUrl: String,
    val recommended: Boolean,
) {
    fun displayName(arabic: Boolean) = if (arabic) nameAr else nameEn
}

object VoicePacks {
    /** Pure parse so unit tests can exercise it without Android. */
    fun parseCatalog(json: String): List<VoicePack> {
        val root = JSONObject(json)
        val arr = root.getJSONArray("packs")
        return (0 until arr.length()).map { i ->
            val p = arr.getJSONObject(i)
            VoicePack(
                id = p.getString("id"),
                nameAr = p.getString("display_name"),
                nameEn = p.getString("display_name_en"),
                tier = p.getString("tier"),
                modelFile = p.getString("model_file"),
                sizeBytes = p.getLong("file_size_bytes"),
                sha256 = p.getString("sha256"),
                sourceUrl = p.getString("source_url"),
                recommended = p.optBoolean("recommended", false),
            )
        }
    }

    // Cached after the first read (item 8f): the catalog ships inside the
    // APK and cannot change during a run, so re-reading assets on every
    // composition was wasted I/O.
    @Volatile private var cachedCatalog: List<VoicePack>? = null

    fun catalog(ctx: Context): List<VoicePack> =
        cachedCatalog ?: synchronized(this) {
            cachedCatalog ?: ctx.assets.open("voice_packs.json").bufferedReader()
                .use { parseCatalog(it.readText()) }
                .also { cachedCatalog = it }
        }

    private fun dir(ctx: Context) = File(ctx.filesDir, "voice_packs")

    fun modelFile(ctx: Context, pack: VoicePack) = File(dir(ctx), pack.modelFile)

    fun partFile(ctx: Context, pack: VoicePack) = File(dir(ctx), pack.modelFile + ".part")

    fun isInstalled(ctx: Context, pack: VoicePack): Boolean =
        modelFile(ctx, pack).let { it.exists() && it.length() == pack.sizeBytes }

    /** The installed pack to run, preferring quality when both exist. */
    fun installedPack(ctx: Context): VoicePack? {
        val packs = runCatching { catalog(ctx) }.getOrNull() ?: return null
        return packs.filter { isInstalled(ctx, it) }
            .sortedByDescending { it.tier == "quality" }
            .firstOrNull()
    }

    fun partialBytes(ctx: Context, pack: VoicePack): Long =
        partFile(ctx, pack).let { if (it.exists()) it.length() else 0L }

    fun delete(ctx: Context, pack: VoicePack) {
        modelFile(ctx, pack).delete()
        partFile(ctx, pack).delete()
        verifiedFile(ctx, pack).delete()
    }

    private fun verifiedFile(ctx: Context, pack: VoicePack) =
        File(dir(ctx), pack.modelFile + ".verified")

    // ---- Verified marker (item 8e) ----
    // After a download passes the size AND SHA-256 checks we record what was
    // verified, so the UI can distinguish "verified" from "file happens to
    // be there". Pure builders/parsers keep this unit-testable.
    fun markerContent(downloadedSize: Long, expectedSize: Long, downloadedAt: Long): String =
        JSONObject()
            .put("downloadedSize", downloadedSize)
            .put("expectedSize", expectedSize)
            .put("downloadedAt", downloadedAt)
            .put("verified", downloadedSize == expectedSize)
            .toString()

    fun markerIsValid(content: String, expectedSize: Long): Boolean =
        runCatching {
            val o = JSONObject(content)
            o.optBoolean("verified", false) &&
                o.optLong("downloadedSize", -1) == expectedSize &&
                o.optLong("expectedSize", -1) == expectedSize
        }.getOrDefault(false)

    /** True when the pack passed checksum verification at download time. */
    fun isVerified(ctx: Context, pack: VoicePack): Boolean =
        runCatching {
            val f = verifiedFile(ctx, pack)
            f.exists() && markerIsValid(f.readText(), pack.sizeBytes)
        }.getOrDefault(false)

    // ---- Failure backoff (item 8d) ----
    private val failures = java.util.concurrent.ConcurrentHashMap<String, Int>()
    private val lastFailureAt = java.util.concurrent.ConcurrentHashMap<String, Long>()

    /** Pure backoff curve: 15s, 30s, 60s, … capped at 5 minutes. */
    fun backoffSeconds(failures: Int): Long =
        minOf(15L shl (failures - 1).coerceIn(0, 5), 300L)

    /** Seconds the caller must wait before retrying this pack (0 = go). */
    fun retryDelaySeconds(packId: String, nowMs: Long): Long {
        val n = failures[packId] ?: return 0
        if (n <= 0) return 0
        val last = lastFailureAt[packId] ?: return 0
        val waitMs = backoffSeconds(n) * 1000 - (nowMs - last)
        return if (waitMs > 0) (waitMs + 999) / 1000 else 0
    }

    private fun recordFailure(packId: String) {
        failures.merge(packId, 1, Int::plus)
        lastFailureAt[packId] = System.currentTimeMillis()
    }

    private fun recordSuccess(packId: String) {
        failures.remove(packId)
        lastFailureAt.remove(packId)
    }

    /** Thrown when a retry is attempted inside the backoff window (8d). */
    class RetryLater(val waitSeconds: Long, val suggestNetworkChange: Boolean) :
        Exception("retry later")

    /** Streaming SHA-256, pure JVM so unit tests cover it. */
    fun sha256(file: File): String {
        val md = MessageDigest.getInstance("SHA-256")
        file.inputStream().use { input ->
            val buf = ByteArray(1 shl 20)
            while (true) {
                val n = input.read(buf)
                if (n < 0) break
                md.update(buf, 0, n)
            }
        }
        return md.digest().joinToString("") { "%02x".format(it) }
    }

    /**
     * Downloads [pack] resuming from any `.part`, verifies size AND SHA-256,
     * records a verified marker, then atomically renames into place.
     * Throws on failure; caller catches. [cancel] lets the UI abort between
     * chunks. Item 8:
     *  - 8c: a 416 or a size/checksum mismatch deletes the partial so the
     *    pack returns to the not-downloaded state and can be retried clean;
     *  - 8d: repeated failures impose a backoff ([RetryLater]);
     *  - 8f: progress callbacks are throttled to ~2/second (plus completion).
     */
    fun download(
        ctx: Context,
        pack: VoicePack,
        onProgress: (done: Long, total: Long) -> Unit,
        cancel: () -> Boolean,
    ) {
        require(pack.sourceUrl.startsWith("https://")) { "pack url must be https" }
        val wait = retryDelaySeconds(pack.id, System.currentTimeMillis())
        if (wait > 0) throw RetryLater(wait, (failures[pack.id] ?: 0) >= 3)
        try {
            downloadOnce(ctx, pack, onProgress, cancel)
            recordSuccess(pack.id)
        } catch (e: RetryLater) {
            throw e
        } catch (e: Exception) {
            if (e.message != "cancelled") recordFailure(pack.id)
            throw e
        }
    }

    private fun downloadOnce(
        ctx: Context,
        pack: VoicePack,
        onProgress: (done: Long, total: Long) -> Unit,
        cancel: () -> Boolean,
    ) {
        dir(ctx).mkdirs()
        val part = partFile(ctx, pack)
        val target = modelFile(ctx, pack)
        var done = if (part.exists()) part.length() else 0L
        val conn = (URL(pack.sourceUrl).openConnection() as HttpURLConnection).apply {
            connectTimeout = 15_000
            readTimeout = 30_000
            instanceFollowRedirects = true
            if (done > 0) setRequestProperty("Range", "bytes=$done-")
        }
        try {
            val code = conn.responseCode
            // 8c: 416 means the server rejects the resume offset; the partial
            // is unusable, so drop it and report a clean failure.
            if (code == 416) {
                part.delete()
                error("HTTP 416: resume rejected")
            }
            // 200 = full file, 206 = resumed; a 200 to a resume request restarts.
            if (code !in 200..299) error("HTTP $code")
            if (code == 200 && done > 0) { part.delete(); done = 0 }
            val total = done + conn.contentLengthLong
            var lastProgressAt = 0L
            conn.inputStream.use { input ->
                FileOutputStream(part, /* append = */ done > 0).use { out ->
                    val buf = ByteArray(1 shl 16)
                    while (true) {
                        if (cancel()) error("cancelled")
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        done += n
                        // 8f: at most ~2 progress updates per second, always
                        // one at completion.
                        val now = System.currentTimeMillis()
                        if (now - lastProgressAt >= 500 || done == total) {
                            lastProgressAt = now
                            onProgress(done, total)
                        }
                    }
                }
            }
            // 8c: a size mismatch means the file is wrong; do not keep it.
            if (done != pack.sizeBytes) {
                part.delete()
                error("size mismatch: $done != ${pack.sizeBytes}")
            }
            if (sha256(part) != pack.sha256) {
                part.delete()
                error("checksum mismatch")
            }
            // 8e: record what was verified before the atomic rename.
            verifiedFile(ctx, pack).writeText(
                markerContent(done, pack.sizeBytes, System.currentTimeMillis()),
            )
            if (!part.renameTo(target)) error("rename failed")
        } finally {
            conn.disconnect()
        }
    }
}
