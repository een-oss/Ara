package ai.ara.app

import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.speech.tts.TextToSpeech
import java.util.Locale

/**
 * Voice in/out via Android's own speech APIs.
 *
 * Honesty note (code-review item 7a): `SpeechRecognizer` is PROVIDED by the
 * device but is NOT guaranteed to run on it. Depending on the recognizer
 * the phone ships (usually Google's), audio may leave the device and the
 * recognizer may need the network. Ara therefore:
 *  - prefers a real on-device recognizer when the phone offers one
 *    (API 31+, `createOnDeviceSpeechRecognizer`), and always sets
 *    `EXTRA_PREFER_OFFLINE`;
 *  - uses the fully offline whisper engine ([WhisperInput]) whenever its
 *    voice pack is installed - that path never leaves the phone;
 *  - refuses SpeechRecognizer entirely while strict offline mode is on
 *    (the chat screen prompts for the voice pack instead, item 7c).
 *
 * `TextToSpeech` is likewise the device's own engine. No third-party or
 * paid speech service is used anywhere - a deliberate product decision by
 * the owner.
 */
class VoiceInput(private val context: Context) : MicInput {
    private var recognizer: SpeechRecognizer? = null

    override fun isAvailable(): Boolean = SpeechRecognizer.isRecognitionAvailable(context)

    /** True when the phone offers a recognizer that runs fully on-device
     *  (API 31+). Used to prefer it and to label the active engine (7g). */
    fun onDeviceAvailable(): Boolean =
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
            SpeechRecognizer.isOnDeviceRecognitionAvailable(context)

    /** Starts listening once. `onFinal` is called at most once per [start]
     *  call (the user reviews/edits the recognized text before sending —
     *  same rule as every other prefilled input in this app, never auto-sent). */
    override fun start(
        languageTag: String,
        onPartial: (String) -> Unit,
        onFinal: (String) -> Unit,
        onError: (VoiceError) -> Unit,
        onReady: () -> Unit,
    ) {
        stop()
        if (!isAvailable()) {
            onError(VoiceError.NotAvailable)
            return
        }
        val r = if (onDeviceAvailable()) {
            SpeechRecognizer.createOnDeviceSpeechRecognizer(context)
        } else {
            SpeechRecognizer.createSpeechRecognizer(context)
        }
        recognizer = r
        r.setRecognitionListener(
            object : RecognitionListener {
                override fun onResults(results: Bundle) {
                    val text = results.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                        ?.firstOrNull().orEmpty()
                    onFinal(text)
                }
                override fun onPartialResults(results: Bundle) {
                    val text = results.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                        ?.firstOrNull().orEmpty()
                    if (text.isNotEmpty()) onPartial(text)
                }
                override fun onError(error: Int) {
                    onError(
                        when (error) {
                            SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT ->
                                VoiceError.NoSpeech
                            SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> VoiceError.NoPermission
                            SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT ->
                                VoiceError.Network
                            SpeechRecognizer.ERROR_SERVER -> VoiceError.Server
                            SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED,
                            SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE,
                            -> VoiceError.LanguageUnsupported
                            else -> VoiceError.Other
                        },
                    )
                }
                override fun onReadyForSpeech(params: Bundle?) = onReady()
                override fun onBeginningOfSpeech() {}
                override fun onRmsChanged(rmsdB: Float) {}
                override fun onBufferReceived(buffer: ByteArray?) {}
                override fun onEndOfSpeech() {}
                override fun onEvent(eventType: Int, params: Bundle?) {}
            },
        )
        r.startListening(
            Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
                putExtra(RecognizerIntent.EXTRA_LANGUAGE, languageTag)
                putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
                // Ask the recognizer to stay on-device where it can (7b);
                // honored or ignored at the recognizer's discretion.
                putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
            },
        )
    }

    override fun stop() {
        recognizer?.let {
            runCatching { it.stopListening() }
            it.destroy()
        }
        recognizer = null
    }
}

enum class VoiceError { NotAvailable, NoPermission, NoSpeech, Network, Server, LanguageUnsupported, Other }

/** Shared mic contract: Android SpeechRecognizer (device-provided) and the
 *  offline whisper engine ([WhisperInput]) both implement it; the chat screen
 *  picks whisper when its pack is installed. Recognized text is always
 *  delivered for review/edit first — never sent automatically.
 *  [onReady] fires when the engine is actually listening (7g feedback). */
interface MicInput {
    fun isAvailable(): Boolean
    fun start(
        languageTag: String,
        onPartial: (String) -> Unit,
        onFinal: (String) -> Unit,
        onError: (VoiceError) -> Unit,
        onReady: () -> Unit = {},
    )
    fun stop()
}

/** What [VoiceOutput.speak] reports through [VoiceOutput.onProblem]. */
enum class SpeechProblem { LanguageMissing }

/**
 * The TTS engine the device already ships — no API key, no cost. Created
 * ONCE per process (code-review item 7h: it used to be rebuilt with every
 * ChatScreen composition).
 *
 * Item 7h fixes:
 *  - `speak` calls made before the engine finishes initializing are queued
 *    and spoken once it is ready (previously dropped silently);
 *  - the `setLanguage` result is checked: missing/unsupported voice data is
 *    reported through [onProblem] instead of failing silently;
 *  - Markdown markers and URLs are stripped so they are not read out loud.
 */
class VoiceOutput(context: Context) {
    private var ready = false
    private val pendingQueue = ArrayDeque<Pair<String, String>>()
    var onProblem: ((SpeechProblem) -> Unit)? = null
    /** Called on the main thread when speaking starts/stops (stop control). */
    var speakingChanged: ((Boolean) -> Unit)? = null

    private val tts: TextToSpeech = TextToSpeech(context.applicationContext) { status ->
        ready = status == TextToSpeech.SUCCESS
        if (ready) {
            tts.setOnUtteranceProgressListener(object : android.speech.tts.UtteranceProgressListener() {
                override fun onStart(utteranceId: String?) { speakingChanged?.invoke(true) }
                override fun onDone(utteranceId: String?) { speakingChanged?.invoke(false) }
                @Deprecated("old API")
                override fun onError(utteranceId: String?) { speakingChanged?.invoke(false) }
            })
            while (pendingQueue.isNotEmpty()) {
                val (text, tag) = pendingQueue.removeFirst()
                speakNow(text, tag)
            }
        }
    }

    val isSpeaking: Boolean get() = ready && runCatching { tts.isSpeaking }.getOrDefault(false)

    fun speak(text: String, languageTag: String) {
        if (text.isBlank()) return
        if (!ready) {
            pendingQueue.addLast(text to languageTag)
            return
        }
        speakNow(text, languageTag)
    }

    private fun speakNow(text: String, languageTag: String) {
        val langResult = runCatching { tts.setLanguage(Locale.forLanguageTag(languageTag)) }
            .getOrDefault(TextToSpeech.LANG_NOT_SUPPORTED)
        if (langResult == TextToSpeech.LANG_MISSING_DATA || langResult == TextToSpeech.LANG_NOT_SUPPORTED) {
            onProblem?.invoke(SpeechProblem.LanguageMissing)
            return
        }
        tts.speak(stripForSpeech(text), TextToSpeech.QUEUE_FLUSH, null, "ara-reply")
    }

    fun stop() {
        runCatching { tts.stop() }
        speakingChanged?.invoke(false)
    }

    fun shutdown() {
        runCatching { tts.shutdown() }
    }

    companion object {
        private val URL_RE = Regex("https?://\\S+")
        private val MD_RE = Regex("[*#>`]|\\[(.*?)]\\(.*?\\)")

        /** Markdown markers and URLs read aloud are noise (7h). */
        fun stripForSpeech(text: String): String =
            MD_RE.replace(text) { m -> m.groups[1]?.value ?: " " }
                .let { URL_RE.replace(it, " ") }
                .replace(Regex("\\s+"), " ")
                .trim()
    }
}

private const val VOICE_PREFS = "ara_ui_prefs"
private const val KEY_SPEAK_REPLIES = "speak_replies"
private const val KEY_ENTER_SENDS = "enter_sends"

/** "Enter sends" (controls spec 1): default OFF - Enter adds a new line.
 *  When on, the keyboard action becomes Send. */
fun readEnterSendsPref(ctx: Context): Boolean =
    ctx.getSharedPreferences(VOICE_PREFS, Context.MODE_PRIVATE).getBoolean(KEY_ENTER_SENDS, false)

fun writeEnterSendsPref(ctx: Context, value: Boolean) {
    ctx.getSharedPreferences(VOICE_PREFS, Context.MODE_PRIVATE).edit().putBoolean(KEY_ENTER_SENDS, value).apply()
}

fun readSpeakRepliesPref(ctx: Context): Boolean =
    ctx.getSharedPreferences(VOICE_PREFS, Context.MODE_PRIVATE).getBoolean(KEY_SPEAK_REPLIES, false)

fun writeSpeakRepliesPref(ctx: Context, value: Boolean) {
    ctx.getSharedPreferences(VOICE_PREFS, Context.MODE_PRIVATE).edit().putBoolean(KEY_SPEAK_REPLIES, value).apply()
}
