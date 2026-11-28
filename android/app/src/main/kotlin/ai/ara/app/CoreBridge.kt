package ai.ara.app

import android.annotation.SuppressLint
import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.OpenableColumns
import android.util.Base64
import java.security.SecureRandom
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import uniffi.ara_ffi.AraCore
import uniffi.ara_ffi.CancelHandle
import uniffi.ara_ffi.ProgressListener
import uniffi.ara_ffi.TextListener

/**
 * Kotlin side of the bridge. Owns the single [AraCore] instance, gathers
 * Android-only facts (thermal state, device model) and runs every core call
 * off the main thread. All decisions (model fit, tool policy, context) are
 * made in Rust; this class only adapts types.
 */
/** Thrown when the wrapped conversation key exists but the Android Keystore
 *  key protecting it was invalidated - the startup screen recognizes this
 *  type and offers the "start fresh" recovery path (code-review item 6b). */
class ConversationKeyInvalidatedException(message: String) : Exception(message)

@SuppressLint("StaticFieldLeak") // the singleton only ever holds applicationContext (below), never an Activity
class CoreBridge private constructor(private val context: Context) {

    /** Application context for app-level helpers that outlive any screen
     *  (model downloads, item 16). Never an Activity. */
    internal fun context(): Context = context

    val core: AraCore = AraCore(context.filesDir.resolve("ara").path, conversationKey(context))

    /**
     * The 32-byte data-encryption key for the on-disk conversation store
     * (T1.8/ADR-018). Generated once, stored wrapped by the same Android
     * Keystore KEK [KeyVault] uses for API keys — the raw key never touches
     * disk — and handed to the Rust core on every start, which seals the
     * conversation files with it (migrating any plaintext files a
     * pre-encryption install left behind).
     *
     * If the wrapped key exists but can no longer be decrypted (Keystore
     * key invalidated, e.g. after a device lock change) we fail loudly
     * instead of silently generating a fresh key: a fresh key would make
     * every existing conversation permanently unreadable while the app
     * looked merely "empty", which is a much worse failure to discover.
     */
    private fun conversationKey(context: Context): ByteArray {
        val vault = KeyVault(context)
        vault.get(DEK_ID)?.let { return Base64.decode(it, Base64.NO_WRAP) }
        if (vault.has(DEK_ID)) {
            // The wrapped key exists but can no longer be decrypted (Keystore
            // key invalidated, e.g. after a device lock change). Fail loudly
            // with a dedicated type so the startup screen can offer its
            // recovery path (code-review item 6b) - silently generating a
            // fresh key would make every existing conversation permanently
            // unreadable while the app looked merely "empty".
            throw ConversationKeyInvalidatedException(
                "The conversation encryption key is stored but can no longer be decrypted " +
                    "(the Android Keystore key was invalidated). Existing conversations cannot " +
                    "be recovered without it; refusing to silently start over with a new key.",
            )
        }
        val dek = ByteArray(32)
        SecureRandom().nextBytes(dek)
        vault.put(DEK_ID, Base64.encodeToString(dek, Base64.NO_WRAP))
        return dek
    }

    companion object {
        internal const val DEK_ID = "conversation_dek"
        @Volatile private var instance: CoreBridge? = null
        fun get(context: Context): CoreBridge =
            instance ?: synchronized(this) {
                instance ?: CoreBridge(context.applicationContext).also { instance = it }
            }

        /**
         * Same singleton as [get], but opens the on-disk store (SQLite index,
         * model/conversation/mission directories) off the main thread. The
         * first frame must render before this finishes — callers show a
         * loading state (the splash screen) until it completes instead of
         * blocking [android.app.Activity.onCreate].
         */
        suspend fun getAsync(context: Context): CoreBridge =
            instance ?: withContext(Dispatchers.IO) { get(context) }
    }

    fun hostHintsJson(): String {
        val hints = JSONObject()
            .put("device_model", Build.MODEL)
            .put("os_version", Build.VERSION.RELEASE)
        thermalState()?.let { hints.put("thermal", it) }
        return hints.toString()
    }

    private fun thermalState(): String? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return null
        val pm = context.getSystemService(PowerManager::class.java) ?: return null
        return when (pm.currentThermalStatus) {
            PowerManager.THERMAL_STATUS_NONE -> "none"
            PowerManager.THERMAL_STATUS_LIGHT -> "light"
            PowerManager.THERMAL_STATUS_MODERATE -> "moderate"
            PowerManager.THERMAL_STATUS_SEVERE -> "severe"
            else -> "critical"
        }
    }

    suspend fun <T> io(block: AraCore.() -> T): T = withContext(Dispatchers.IO) { core.block() }

    suspend fun models(mode: String, language: String, persona: String): JSONObject =
        io { JSONObject(models(hostHintsJson(), mode, language, persona)) }

    suspend fun personas(): List<JSONObject> = io { JSONArray(personas()) }.objects()

    suspend fun download(id: String, cancel: CancelHandle, onProgress: (Long, Long) -> Unit) = io {
        downloadModel(id, object : ProgressListener {
            override fun onProgress(done: ULong, total: ULong) = onProgress(done.toLong(), total.toLong())
        }, cancel)
    }

    suspend fun send(convId: String, text: String, cancel: CancelHandle, onText: (String) -> Unit): JSONObject =
        io {
            JSONObject(sendMessage(convId, text, object : TextListener {
                override fun onText(text: String) = onText(text)
            }, cancel))
        }

    // Item 17: encrypted backup export/import and full data wipe.
    suspend fun exportBackup(passphrase: String): ByteArray = io { exportBackup(passphrase) }
    suspend fun importBackup(archive: ByteArray, passphrase: String): Int =
        io { importBackup(archive, passphrase).toInt() }
    suspend fun wipeData() = io { wipeData() }

    suspend fun conversations(): JSONArray = io { JSONArray(conversations()) }
    suspend fun conversation(id: String): JSONObject = io { JSONObject(conversation(id)) }
}

/**
 * Call at the top of any `catch (e: Exception)` block around a suspend call.
 * `CancellationException` is a subtype of `Exception`, so a bare catch would
 * otherwise swallow it — breaking structured concurrency: cancelling a
 * screen's `rememberCoroutineScope()` (e.g. leaving the screen mid-request)
 * would then surface as a user-visible "error" instead of silently stopping,
 * and the coroutine would never actually finish cancelling.
 */
fun Throwable.rethrowIfCancellation(): Throwable {
    if (this is CancellationException) throw this
    return this
}

fun JSONArray.objects(): List<JSONObject> = (0 until length()).map { getJSONObject(it) }

/** Display name + byte size of a picked document, read without opening it. */
fun nameAndSize(ctx: Context, uri: Uri): Pair<String, Long> {
    ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)
        ?.use { c ->
            if (c.moveToFirst()) {
                val name = c.getString(0) ?: "file.txt"
                val size = if (c.isNull(1)) 0L else c.getLong(1)
                return name to size
            }
        }
    return (uri.lastPathSegment ?: "file.txt") to 0L
}

fun JSONArray.strings(): List<String> = (0 until length()).map { getString(it) }

fun JSONObject.optStringOrNull(key: String): String? =
    if (isNull(key)) null else optString(key).takeIf { it.isNotEmpty() }
