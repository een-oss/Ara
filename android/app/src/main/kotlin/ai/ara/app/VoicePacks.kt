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

    fun catalog(ctx: Context): List<VoicePack> =
        ctx.assets.open("voice_packs.json").bufferedReader().use { parseCatalog(it.readText()) }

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
    }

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
     * Downloads [pack] resuming from any `.part`, verifies SHA-256, then
     * atomically renames into place. Throws on failure; caller catches.
     * [cancel] lets the UI abort between chunks.
     */
    fun download(
        ctx: Context,
        pack: VoicePack,
        onProgress: (done: Long, total: Long) -> Unit,
        cancel: () -> Boolean,
    ) {
        require(pack.sourceUrl.startsWith("https://")) { "pack url must be https" }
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
            // 200 = full file, 206 = resumed; a 200 to a resume request restarts.
            if (code !in 200..299) error("HTTP $code")
            if (code == 200 && done > 0) { part.delete(); done = 0 }
            val total = done + conn.contentLengthLong
            conn.inputStream.use { input ->
                FileOutputStream(part, /* append = */ done > 0).use { out ->
                    val buf = ByteArray(1 shl 16)
                    while (true) {
                        if (cancel()) error("cancelled")
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        done += n
                        onProgress(done, total)
                    }
                }
            }
            if (done != pack.sizeBytes) error("size mismatch: $done != ${pack.sizeBytes}")
            if (sha256(part) != pack.sha256) {
                part.delete()
                error("checksum mismatch")
            }
            if (!part.renameTo(target)) error("rename failed")
        } finally {
            conn.disconnect()
        }
    }
}
