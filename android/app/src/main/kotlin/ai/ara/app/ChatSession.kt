package ai.ara.app

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import org.json.JSONObject
import uniffi.ara_ffi.CancelHandle
import uniffi.ara_ffi.FfiException
import java.util.concurrent.atomic.AtomicLong

/**
 * App-level chat state and the send job, hoisted out of the chat screen
 * (code-review item 1, 2026-11-28). Before this, every piece of chat state
 * lived in `remember`/`rememberCoroutineScope` inside a tab that
 * `AnimatedContent` disposes on switch — so leaving the tab lost the open
 * conversation, the input text, and any in-flight reply, and cancelled the
 * coroutine while the blocking native call kept running with nowhere to
 * deliver its result. State and jobs now live as long as the process and
 * survive tab switches and rotation; the screen is only a renderer.
 *
 * `cancel` still stops the native call when the user presses Stop.
 */
class ChatSession private constructor(private val app: Context) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    var convId by mutableStateOf<String?>(null)
    val bubbles = mutableStateListOf<Bubble>()
    var streaming by mutableStateOf<String?>(null)
    var cancel by mutableStateOf<CancelHandle?>(null)
    var input by mutableStateOf("")
    var pending by mutableStateOf<JSONObject?>(null)
    /** The outcome of the last approved action, shown on the confirmation
     *  card until dismissed (code-review item 14). */
    var lastConfirmResult by mutableStateOf<String?>(null)
    var notice by mutableStateOf<String?>(null)
    var loaded by mutableStateOf<String?>(null)
    var persona by mutableStateOf("general")
    var personas by mutableStateOf(emptyList<JSONObject>())
    private var personasLoaded = false

    // Voice engines are process-scoped too (code-review item 7h): TTS in
    // particular must be created once and shutdown never during UI churn.
    val voiceInput = VoiceInput(app)
    val whisperInput = WhisperInput(app)
    val voiceOutput = VoiceOutput(app)
    /** True while a spoken reply is playing (drives the stop-speaking control). */
    var speaking by mutableStateOf(false)

    init {
        voiceOutput.onProblem = { problem ->
            when (problem) {
                SpeechProblem.LanguageMissing -> notice = app.getString(R.string.voice_tts_language_missing)
            }
        }
        voiceOutput.speakingChanged = { isSpeaking -> speaking = isSpeaking }
    }

    private val modelPrefs = app.getSharedPreferences(LastModel.PREFS, Context.MODE_PRIVATE)

    /** True while a refresh is in flight: ChatScreen asks twice (once for the
     *  model, once after the router/cloud setup) and a second pass would only
     *  repeat the same load and catalog scan. */
    private var refreshing = false

    /** Refreshes the loaded-model state. The core keeps the loaded model in
     *  memory only, so after every app start nothing was loaded and the
     *  first-run "download a model" card and a "no model loaded" error showed
     *  even though the model file was on disk. Now the model loaded last is
     *  remembered and reloaded here; with no memory yet (a download that was
     *  never loaded) the single installed model is loaded instead. A
     *  remembered id whose file is gone is dropped. See [LastModel]. */
    fun refreshLoaded(bridge: CoreBridge) {
        if (refreshing) return
        refreshing = true
        scope.launch {
            try {
                var id = bridge.io { loadedModel() }
                if (id == null) {
                    val remembered = modelPrefs.getString(LastModel.KEY, null)
                    val installed = installedLocalIds(bridge)
                    for (candidate in LastModel.candidates(id, remembered, installed)) {
                        runCatching { bridge.io { loadModel(candidate) } }
                        id = bridge.io { loadedModel() }
                        if (id != null) break
                    }
                    if (id == null && remembered != null) {
                        // The remembered file is gone (deleted or never
                        // finished): drop it so the next start is clean.
                        modelPrefs.edit().remove(LastModel.KEY).apply()
                    }
                }
                LastModel.toRemember(id)?.let {
                    modelPrefs.edit().putString(LastModel.KEY, it).apply()
                }
                // ARA Cloud counts as a ready model: with no local model
                // loaded the core answers through it, so the composer must
                // stay enabled.
                if (id == null && runCatching { bridge.io { onlineReady() } }.getOrDefault(false)) {
                    id = "cloud:ara-online/proxy"
                }
                loaded = id
            } finally {
                refreshing = false
            }
        }
    }

    /** Ids of the models whose files are fully installed on this device. */
    private suspend fun installedLocalIds(bridge: CoreBridge): List<String> = runCatching {
        val rows = bridge.models("automatic", "", "").optJSONArray("models")
        (0 until (rows?.length() ?: 0)).mapNotNull { i ->
            val row = rows?.optJSONObject(i) ?: return@mapNotNull null
            if (row.optJSONObject("install")?.optString("state") != "installed") return@mapNotNull null
            // The model spec is flattened into the row, so the id is top-level.
            row.optString("id").takeUnless { it.isBlank() }
        }
    }.getOrDefault(emptyList())

    fun ensurePersonas(bridge: CoreBridge) {
        if (personasLoaded) return
        personasLoaded = true
        scope.launch { personas = bridge.personas() }
    }

    /** Opens an existing conversation, replacing the visible bubbles. */
    fun openConversation(bridge: CoreBridge, id: String?) {
        convId = id
        pending = null
        if (id == null) {
            bubbles.clear()
            return
        }
        scope.launch {
            runCatching { bridge.conversation(id) }.getOrNull()?.let {
                persona = it.optString("persona", "general")
                bubbles.clear()
                bubbles.addAll(visibleBubbles(it))
            }
        }
    }

    fun send(bridge: CoreBridge, speakReplies: Boolean, speechLanguageTag: String) {
        val text = input.trim()
        if (text.isEmpty() || cancel != null) return
        input = ""
        notice = null
        bubbles.add(Bubble.fresh(true, text))
        val handle = CancelHandle()
        val answeringModel = loaded
        cancel = handle
        streaming = ""
        scope.launch {
            try {
                val id = convId ?: bridge.io { createConversation("", persona) }.also { convId = it }
                val r = bridge.send(id, text, handle) { t -> streaming = (streaming ?: "") + t }
                val shown = r.optString("text").ifBlank { streaming.orEmpty() }.trim()
                if (shown.isNotEmpty()) {
                    bubbles.add(Bubble.fresh(false, shown, answeringModel))
                    if (speakReplies) voiceOutput.speak(shown, speechLanguageTag)
                }
                pending = r.optJSONObject("pending_confirmation")
                r.optJSONArray("tool_events")?.objects()?.forEach { e ->
                    val o = e.getJSONObject("outcome")
                    if (o.getString("outcome") == "run_on_host") {
                        val c = o.getJSONObject("call")
                        // A host action must never take the reply down with it.
                        try {
                            HostActions.run(app, c.getString("tool"), c.getJSONObject("arguments"))?.let { notice = it }
                        } catch (e2: Exception) {
                            e2.rethrowIfCancellation()
                            notice = e2.message
                        }
                    }
                }
            } catch (e: FfiException.Cancelled) {
                streaming?.takeIf { it.isNotBlank() }?.let { bubbles.add(Bubble.fresh(false, it.trim() + " …")) }
            } catch (e: Exception) {
                // Code-review item 3: every failure - not only FFI ones - ends
                // here; the user's text goes back into the input so it is
                // never lost, and the notice is a human sentence, not a
                // stack trace.
                e.rethrowIfCancellation()
                input = text
                notice = e.message?.takeIf { it.isNotBlank() }
                    ?.let { onlineErrorMessage(app, it) }
                    ?: app.getString(R.string.chat_send_failed)
            } finally {
                streaming = null
                cancel = null
            }
        }
    }

    /** Regenerate (message actions, code-review item 9): resend the last
     *  user message after dropping everything from it onward. Local only -
     *  the core keeps its own conversation history. */
    fun regenerate(bridge: CoreBridge, speakReplies: Boolean, speechLanguageTag: String) {
        val idx = bubbles.indexOfLast { it.fromUser }
        if (idx < 0 || cancel != null) return
        val text = bubbles[idx].text
        while (bubbles.size > idx) bubbles.removeAt(bubbles.size - 1)
        input = text
        send(bridge, speakReplies, speechLanguageTag)
    }

    /** Edit & resend: the text goes back into the input for review; the
     *  original bubble and everything after it leave the visible list. */
    fun editAndResend(b: Bubble) {
        val idx = bubbles.indexOfFirst { it.id == b.id }
        if (idx < 0 || cancel != null) return
        input = b.text
        while (bubbles.size > idx) bubbles.removeAt(bubbles.size - 1)
    }

    /** Delete one message from the visible list (local only). */
    fun deleteMessage(b: Bubble) {
        bubbles.removeAll { it.id == b.id }
    }

    /** Approves or declines the pending tool confirmation card. */
    fun confirm(bridge: CoreBridge, approved: Boolean) {
        val p = pending ?: return
        pending = null
        if (!approved) return
        val call = p.getJSONObject("call").toString()
        scope.launch {
            try {
                val d = JSONObject(bridge.io { confirmAction(call, true) })
                // Item 14: the result stays visible on the card, not only
                // in the transient notice line.
                lastConfirmResult = when (d.getString("outcome")) {
                    "run_on_host" -> {
                        val c = d.getJSONObject("call")
                        HostActions.run(app, c.getString("tool"), c.getJSONObject("arguments"))
                            ?: app.getString(R.string.action_done)
                    }
                    "denied" -> d.optString("reason")
                    else -> d.getString("outcome")
                }
            } catch (e: Exception) {
                e.rethrowIfCancellation()
                lastConfirmResult = e.message
            }
        }
    }

    companion object {
        @Volatile private var instance: ChatSession? = null
        fun get(context: Context): ChatSession =
            instance ?: synchronized(this) {
                instance ?: ChatSession(context.applicationContext).also { instance = it }
            }
    }
}

/** A message as displayed. Tool data messages are hidden from the user.
 *  [id] is unique per process run so LazyColumn keys never confuse one
 *  bubble for another (code-review item 10). */
data class Bubble(val id: Long, val fromUser: Boolean, val text: String, val via: String? = null) {
    companion object {
        private val nextId = AtomicLong(1)
        fun fresh(fromUser: Boolean, text: String, via: String? = null) = Bubble(nextId.getAndIncrement(), fromUser, text, via)
    }
}

fun visibleBubbles(conv: JSONObject): List<Bubble> =
    conv.getJSONArray("messages").objects().mapNotNull { m ->
        val content = m.getString("content")
        when (m.getString("role")) {
            "user" -> if (content.startsWith("<tool_response>")) null else Bubble.fresh(true, content)
            "assistant" -> content.substringBefore("<tool_call>").trim()
                .takeIf { it.isNotEmpty() }?.let { Bubble.fresh(false, it) }
            else -> null
        }
    }

/**
 * App-level model-download jobs (code-review items 1 and 16). These used
 * to run in the Models screen's `rememberCoroutineScope`: leaving the tab
 * cancelled the coroutine while the blocking native download kept writing
 * to disk with no progress UI and no way to press Cancel. The jobs now
 * live here; the screen only observes [active]. Downloads run under a
 * foreground service (item 16) with a progress notification, survive
 * configuration changes and process death (the pending list is persisted
 * and re-enqueued, and the core resumes from the bytes already on disk),
 * and auto-resume up to twice after a network failure once connectivity
 * returns. Cancel reaches the native side through [CancelHandle].
 */
class ModelDownloads private constructor() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    data class Dl(val done: Long, val total: Long, val cancel: CancelHandle,
                  @Volatile var userCancelled: Boolean = false,
                  /** Controls 8: true while auto-resume waits for the
                   *  network - shown as "download paused (no network)". */
                  val waitingForNetwork: Boolean = false)

    /** model id -> live download. Compose-observable. */
    val active = mutableStateMapOf<String, Dl>()

    /** Latest failure, shown by the observing screen. */
    var lastError by mutableStateOf<String?>(null)

    /** Set by the observing screen to refresh its model list on completion;
     *  cleared when the screen leaves so no dead state is touched. */
    var onChanged: (() -> Unit)? = null

    private var prefs: android.content.SharedPreferences? = null

    /** Unfinished downloads persisted for auto-resume after process death. */
    data class Pending(val partial: Long, val total: Long)

    fun pending(): Map<String, Pending> {
        val p = prefs ?: return emptyMap()
        return p.all.keys.mapNotNull { key ->
            val parts = (p.getString(key, null) ?: return@mapNotNull null).split('|')
            if (parts.size != 2) return@mapNotNull null
            key to Pending(parts[0].toLongOrNull() ?: 0, parts[1].toLongOrNull() ?: 0)
        }.toMap()
    }

    fun markPending(id: String, partial: Long, total: Long) {
        prefs?.edit()?.putString(id, "$partial|$total")?.apply()
    }

    private fun unmarkPending(id: String) {
        prefs?.edit()?.remove(id)?.apply()
    }

    /** Cancel from the UI or the notification action. */
    fun cancel(id: String) {
        active[id]?.let { it.userCancelled = true; it.cancel.cancel() }
    }

    /**
     * Start a download through the foreground service, which owns the
     * notification and the pending-list bookkeeping and calls
     * [startInternal] back with the bridge.
     */
    fun start(context: android.content.Context, id: String, partial: Long, totalSize: Long) {
        prefs = context.applicationContext
            .getSharedPreferences(PREFS, android.content.Context.MODE_PRIVATE)
        if (active.containsKey(id)) return
        ModelDownloadService.start(context, id, partial, totalSize)
    }

    /**
     * Run one download job, auto-resuming after network failures (item
     * 16): the core continues from the bytes already on disk, so a retry
     * never restarts from zero. Called by [ModelDownloadService].
     */
    fun startInternal(bridge: CoreBridge, id: String, partial: Long, totalSize: Long) {
        if (active.containsKey(id)) return
        if (prefs == null) prefs = bridge.context().applicationContext
            .getSharedPreferences(PREFS, android.content.Context.MODE_PRIVATE)
        val cancel = CancelHandle()
        val dl = Dl(partial, totalSize, cancel)
        active[id] = dl
        scope.launch {
            var attempt = 0
            try {
                while (true) {
                    try {
                        bridge.download(id, cancel) { d, t -> active[id] = Dl(d, t, cancel, dl.userCancelled, waitingForNetwork = false) }
                        break
                    } catch (e: FfiException.Cancelled) {
                        throw e
                    } catch (e: Exception) {
                        e.rethrowIfCancellation()
                        if (dl.userCancelled || attempt >= 2) throw e
                        attempt++
                        val last = active[id]
                        active[id] = Dl(last?.done ?: dl.done, last?.total ?: dl.total,
                            cancel, dl.userCancelled, waitingForNetwork = true)
                        awaitNetwork(bridge.context())
                        dl.userCancelled = active[id]?.userCancelled ?: true
                    }
                }
            } catch (e: FfiException.Cancelled) {
                // User pressed Stop: not an error, nothing to show.
            } catch (e: Exception) {
                e.rethrowIfCancellation()
                lastError = e.message ?: e.toString()
            } finally {
                active.remove(id)
                unmarkPending(id)
                onChanged?.invoke()
            }
        }
    }

    companion object {
        private const val PREFS = "model_downloads_pending"
        @Volatile private var instance: ModelDownloads? = null
        fun get(): ModelDownloads =
            instance ?: synchronized(this) {
                instance ?: ModelDownloads().also { instance = it }
            }
    }
}

/**
 * Suspend until any default network is available again (auto-resume,
 * item 16). The user cancel path sets the Dl flag and cancels the native
 * handle; this wait ends when the download retry loop next runs.
 */
private suspend fun awaitNetwork(context: android.content.Context) =
    kotlinx.coroutines.suspendCancellableCoroutine<Unit> { cont ->
        val cm = context.getSystemService(android.net.ConnectivityManager::class.java)
        if (cm == null) { cont.resume(Unit) {}; return@suspendCancellableCoroutine }
        val callback = object : android.net.ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: android.net.Network) {
                cm.unregisterNetworkCallback(this)
                cont.resume(Unit) {}
            }
        }
        cont.invokeOnCancellation { runCatching { cm.unregisterNetworkCallback(callback) } }
        runCatching { cm.registerDefaultNetworkCallback(callback) }
            .onFailure { cont.resume(Unit) {} }
    }
