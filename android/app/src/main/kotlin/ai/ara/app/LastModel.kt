package ai.ara.app

/**
 * Which downloaded model the app loads at start (pure, so JVM tests cover it).
 *
 * The Rust core keeps the loaded model in memory only. After Android kills the
 * app nothing is loaded, so the chat screen fell back to the first-run
 * "download a model" card even though the model file was still on disk - the
 * owner reported exactly that on 2026-11-29 ("ليه النموذج المنزل مش بيتحفظ",
 * and "جاري تنزيل النموذج" every time he opened the app).
 *
 * The id loaded last is remembered in SharedPreferences. When there is no
 * memory yet - a fresh install, or a download that finished but was never
 * loaded - the single model installed on disk is loaded instead.
 *
 * Cloud ids ("cloud:...") are never remembered: they are a routing choice,
 * not a downloaded file.
 */
object LastModel {
    const val PREFS = "chat_session"
    const val KEY = "last_model"
    const val CLOUD_PREFIX = "cloud:"

    /** Ordered ids worth trying, given what the core reports, the remembered
     *  id and the models installed on disk. Empty means nothing to load. */
    fun candidates(loaded: String?, remembered: String?, installed: List<String>): List<String> {
        if (loaded != null) return emptyList()
        val out = ArrayList<String>(2)
        val rememberedLocal = remembered?.takeUnless { it.startsWith(CLOUD_PREFIX) }
        if (rememberedLocal != null && (installed.isEmpty() || rememberedLocal in installed)) {
            out.add(rememberedLocal)
        }
        if (installed.size == 1 && installed[0] !in out) out.add(installed[0])
        return out
    }

    /** The id to remember after a load, or null when nothing local is loaded. */
    fun toRemember(loaded: String?): String? = loaded?.takeUnless { it.startsWith(CLOUD_PREFIX) }
}
