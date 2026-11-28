package ai.ara.app

import android.content.Context
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Handler
import android.os.Looper
import kotlin.concurrent.thread
import kotlin.math.min

/**
 * Offline speech recognition through the bundled whisper.cpp library
 * (libara_voice.so, see docs/VOICE_DESIGN.md). Audio is recorded with
 * AudioRecord at 16 kHz mono and transcribed on-device; nothing leaves
 * the phone.
 */
object VoiceEngine {
    val available: Boolean = runCatching { System.loadLibrary("ara_voice") }.isSuccess

    private var loadedPath: String? = null

    private external fun nativeInit(modelPath: String, threads: Int): Long
    private external fun nativeTranscribe(pcm: FloatArray, lang: String, threads: Int): String
    private external fun nativeFree()

    /** Loads the pack's model once; subsequent calls reuse it. */
    @Synchronized
    fun ensureLoaded(modelPath: String): Boolean {
        if (!available) return false
        if (loadedPath == modelPath) return true
        val ok = nativeInit(modelPath, Runtime.getRuntime().availableProcessors().coerceIn(2, 6)) == 1L
        loadedPath = if (ok) modelPath else null
        return ok
    }

    @Synchronized
    fun transcribe(pcm: FloatArray, whisperLang: String): String {
        if (loadedPath == null) return ""
        return runCatching {
            nativeTranscribe(pcm, whisperLang, Runtime.getRuntime().availableProcessors().coerceIn(2, 6))
        }.getOrDefault("")
    }

    @Synchronized
    fun release() {
        if (available && loadedPath != null) runCatching { nativeFree() }
        loadedPath = null
    }
}

/** Whisper language code ("ar", "en", "tr", "es", "auto") from the user's
 *  voice-language preference; "auto" lets whisper detect the language. */
fun voiceLanguagePref(ctx: Context): String =
    ctx.getSharedPreferences("ara_ui_prefs", Context.MODE_PRIVATE).getString("voice_lang", "auto") ?: "auto"

fun writeVoiceLanguagePref(ctx: Context, value: String) {
    ctx.getSharedPreferences("ara_ui_prefs", Context.MODE_PRIVATE).edit().putString("voice_lang", value).apply()
}

/** Concrete BCP-47 tag for Android's SpeechRecognizer/TTS when the pref is
 *  "auto": fall back to the UI language, matching previous behavior. */
fun voiceSpeechTag(ctx: Context, arabic: Boolean): String = when (voiceLanguagePref(ctx)) {
    "ar" -> "ar-EG"
    "en" -> "en-US"
    "tr" -> "tr-TR"
    "es" -> "es-ES"
    else -> if (arabic) "ar-EG" else "en-US"
}

/**
 * Mic input through the offline engine. Same contract as [VoiceInput]:
 * recognized text is delivered via [onFinal] for the user to review/edit —
 * never sent automatically.
 */
class WhisperInput(private val context: Context) : MicInput {
    private var recorder: AudioRecord? = null
    private var recording = false
    private val main = Handler(Looper.getMainLooper())

    override fun isAvailable(): Boolean = VoiceEngine.available && VoicePacks.installedPack(context) != null

    override fun start(
        languageTag: String,
        onPartial: (String) -> Unit,
        onFinal: (String) -> Unit,
        onError: (VoiceError) -> Unit,
        onReady: () -> Unit,
    ) {
        stop()
        val pack = VoicePacks.installedPack(context)
        if (pack == null) { onError(VoiceError.NotAvailable); return }
        val minBuf = AudioRecord.getMinBufferSize(16000, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT)
        if (minBuf <= 0) { onError(VoiceError.NotAvailable); return }
        val rec = try {
            AudioRecord(MediaRecorder.AudioSource.MIC, 16000, AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT, minBuf * 2)
        } catch (e: Exception) { onError(VoiceError.Other); return }
        if (rec.state != AudioRecord.STATE_INITIALIZED) { rec.release(); onError(VoiceError.NotAvailable); return }
        recorder = rec
        recording = true
        val lang = voiceLanguagePref(context)
        val modelPath = VoicePacks.modelFile(context, pack).absolutePath
        thread(name = "ara-whisper") {
            val samples = ArrayList<Short>(16000 * 30)
            val buf = ShortArray(4096)
            try {
                rec.startRecording()
                main.post { onReady() }
                while (recording) {
                    val n = rec.read(buf, 0, buf.size)
                    if (n > 0) for (i in 0 until n) samples.add(buf[i])
                }
            } catch (e: Exception) { /* fall through to transcribe what we have */ }
            runCatching { rec.stop() }
            rec.release()
            val text = if (samples.size < 1600) {
                ""  // under 0.1 s of audio: treat as no speech
            } else if (!VoiceEngine.ensureLoaded(modelPath)) {
                main.post { onError(VoiceError.NotAvailable) }
                return@thread
            } else {
                val pcm = FloatArray(samples.size) { i -> samples[i] / 32768f }
                VoiceEngine.transcribe(pcm, lang)
            }
            main.post {
                if (text.isBlank()) onError(VoiceError.NoSpeech) else onFinal(text)
            }
        }
    }

    override fun stop() {
        recording = false
        recorder = null
    }
}
