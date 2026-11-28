package ai.ara.app

import android.content.Context
import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext

/**
 * True when motion should be minimized app-wide. Two independent sources,
 * either one is enough:
 *  - Ara's own "Reduce motion" switch in Settings (per-app, always available).
 *  - The system's "Remove animations" developer setting
 *    (`ANIMATOR_DURATION_SCALE == 0`) — the de-facto signal Android apps
 *    check in the absence of a direct platform "Reduce Motion" API.
 * Every AnimatedVisibility/AnimatedContent/animateContentSize call in the app
 * should read [motionMillis] rather than hardcoding a duration, so turning
 * this on actually removes the animation instead of just hiding its visible
 * effect behind a near-zero number.
 */
val LocalReduceMotion = compositionLocalOf { false }

private const val PREFS = "ara_ui_prefs"
private const val KEY_REDUCE_MOTION = "reduce_motion"
private const val KEY_THEME_MODE = "theme_mode"
private const val KEY_DYNAMIC_COLOR = "dynamic_color"
private const val KEY_TERMS_ACCEPTED = "terms_accepted_v1"
private const val KEY_APP_LOCALE = "app_locale"

/** User-chosen app language: "system" (follow the phone, the default), "ar", "en", "tr" or "es". */
fun readAppLocalePref(ctx: Context): String =
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(KEY_APP_LOCALE, null) ?: "system"

fun writeAppLocalePref(ctx: Context, tag: String) {
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString(KEY_APP_LOCALE, tag).apply()
}

fun readReduceMotionPref(ctx: Context): Boolean =
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getBoolean(KEY_REDUCE_MOTION, false)

fun writeReduceMotionPref(ctx: Context, value: Boolean) {
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putBoolean(KEY_REDUCE_MOTION, value).apply()
}

/** User-chosen appearance: follow the system (default) or force light/dark. */
enum class ThemeMode { System, Light, Dark }

fun readThemeModePref(ctx: Context): ThemeMode =
    when (ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(KEY_THEME_MODE, null)) {
        "light" -> ThemeMode.Light
        "dark" -> ThemeMode.Dark
        else -> ThemeMode.System
    }

fun readTermsAcceptedPref(ctx: Context): Boolean =
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getBoolean(KEY_TERMS_ACCEPTED, false)

fun writeTermsAcceptedPref(ctx: Context, accepted: Boolean) {
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putBoolean(KEY_TERMS_ACCEPTED, accepted).apply()
}

fun readDynamicColorPref(ctx: Context): Boolean =
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getBoolean(KEY_DYNAMIC_COLOR, false)

fun writeDynamicColorPref(ctx: Context, on: Boolean) {
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putBoolean(KEY_DYNAMIC_COLOR, on).apply()
}

fun writeThemeModePref(ctx: Context, mode: ThemeMode) {
    val v = when (mode) {
        ThemeMode.Light -> "light"
        ThemeMode.Dark -> "dark"
        ThemeMode.System -> "system"
    }
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString(KEY_THEME_MODE, v).apply()
}

@Composable
fun systemRemovesAnimations(): Boolean {
    val ctx = LocalContext.current
    return remember {
        runCatching {
            Settings.Global.getFloat(ctx.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
        }.getOrDefault(false)
    }
}

/** Short, consistent animation duration — 0 (i.e. no animation) when
 *  [LocalReduceMotion] is on, so the UI stays fully understandable with
 *  motion disabled rather than just playing it faster. */
@Composable
fun motionMillis(normal: Int = 200): Int = if (LocalReduceMotion.current) 0 else normal
