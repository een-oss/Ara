// JNI bridge between ARA (Kotlin) and whisper.cpp for fully offline,
// on-device speech recognition. Model files are downloaded separately by
// the app (see assets/voice_packs.json); this library only loads and runs
// them. No network, no third-party service: audio never leaves the device.
#include <jni.h>
#include <string>
#include <vector>
#include <mutex>
#include "whisper.cpp/include/whisper.h"

static whisper_context* g_ctx = nullptr;
static std::mutex g_mutex;

extern "C" JNIEXPORT jlong JNICALL
Java_ai_ara_app_VoiceEngine_nativeInit(JNIEnv* env, jobject, jstring modelPath, jint threads) {
    std::lock_guard<std::mutex> lock(g_mutex);
    if (g_ctx) { whisper_free(g_ctx); g_ctx = nullptr; }
    const char* path = env->GetStringUTFChars(modelPath, nullptr);
    whisper_context_params cp = whisper_context_default_params();
    cp.use_gpu = false;
    g_ctx = whisper_init_from_file_with_params(path, cp);
    env->ReleaseStringUTFChars(modelPath, path);
    return g_ctx ? 1 : 0;  // 1 = ok, 0 = failed (Kotlin throws)
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_ara_app_VoiceEngine_nativeTranscribe(JNIEnv* env, jobject, jfloatArray pcm, jstring lang, jint threads) {
    std::lock_guard<std::mutex> lock(g_mutex);
    if (!g_ctx) return env->NewStringUTF("");
    jsize n = env->GetArrayLength(pcm);
    jfloat* data = env->GetFloatArrayElements(pcm, nullptr);
    const char* language = env->GetStringUTFChars(lang, nullptr);

    whisper_full_params wp = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
    wp.print_realtime = false;
    wp.print_progress = false;
    wp.print_timestamps = false;
    wp.print_special = false;
    wp.translate = false;
    wp.language = language;
    wp.n_threads = threads > 0 ? threads : 4;
    wp.single_segment = false;
    wp.no_timestamps = true;

    std::string out;
    if (whisper_full(g_ctx, wp, data, (int)n) == 0) {
        const int segs = whisper_full_n_segments(g_ctx);
        for (int i = 0; i < segs; i++) {
            out += whisper_full_get_segment_text(g_ctx, i);
        }
    }
    env->ReleaseFloatArrayElements(pcm, data, JNI_ABORT);
    env->ReleaseStringUTFChars(lang, language);
    // Trim leading spaces whisper tends to emit.
    size_t start = out.find_first_not_of(' ');
    return env->NewStringUTF(start == std::string::npos ? "" : out.c_str() + start);
}

extern "C" JNIEXPORT void JNICALL
Java_ai_ara_app_VoiceEngine_nativeFree(JNIEnv*, jobject) {
    std::lock_guard<std::mutex> lock(g_mutex);
    if (g_ctx) { whisper_free(g_ctx); g_ctx = nullptr; }
}
