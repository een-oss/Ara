package ai.ara.app

import android.content.Context
import android.util.Log
import java.io.File
import java.io.PrintWriter
import java.io.StringWriter
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Catches any uncaught exception in the process, writes its stack trace to
 * `filesDir/crash.txt`, and then delegates to the previous default handler
 * (so the OS still kills the process and `adb logcat` still sees it). The
 * next launch's error screen can show this file's contents, which is the
 * only way a user can hand us a useful bug report without owning `adb`.
 *
 * Deliberately minimal: writes a plain text file, no network, no sensitive
 * state. The file is overwritten on every crash — we keep the latest, not
 * a history — so the file never grows unbounded.
 *
 * Call [install] once, from Application.onCreate, before any screen runs.
 */
object CrashReporter {
    private const val CRASH_FILE = "crash.txt"
    private const val TAG = "AraCrash"

    fun install(context: Context) {
        val appContext = context.applicationContext
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, throwable ->
            runCatching { write(appContext, thread, throwable) }
                .onFailure { Log.e(TAG, "failed to persist crash report", it) }
            previous?.uncaughtException(thread, throwable)
        }
    }

    /** Reads the last persisted crash, or null if there isn't one. */
    fun read(context: Context): String? {
        val f = File(context.filesDir, CRASH_FILE)
        return if (f.exists()) runCatching { f.readText() }.getOrNull() else null
    }

    /** Clears the last persisted crash after the user has seen it. */
    fun clear(context: Context) {
        runCatching { File(context.filesDir, CRASH_FILE).delete() }
    }

    private fun write(context: Context, thread: Thread, throwable: Throwable) {
        val sw = StringWriter()
        throwable.printStackTrace(PrintWriter(sw))
        val ts = SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(Date())
        val body = buildString {
            append("Ara crash report\n")
            append("time:   $ts\n")
            append("thread: ${thread.name}\n")
            append("model:  ${android.os.Build.MANUFACTURER} ${android.os.Build.MODEL}\n")
            append("api:    ${android.os.Build.VERSION.SDK_INT}\n")
            append("abi:    ${android.os.Build.SUPPORTED_ABIS.joinToString(",")}\n")
            append("app:    ${BuildVersion.name(context)}\n")
            append("\n")
            append(sw.toString())
        }
        File(context.filesDir, CRASH_FILE).writeText(body)
    }
}

private object BuildVersion {
    fun name(context: Context): String = runCatching {
        val pm = context.packageManager
        val info = pm.getPackageInfo(context.packageName, 0)
        val code = if (android.os.Build.VERSION.SDK_INT >= 28) info.longVersionCode else @Suppress("DEPRECATION") info.versionCode.toLong()
        "${info.versionName} ($code)"
    }.getOrDefault("unknown")
}
