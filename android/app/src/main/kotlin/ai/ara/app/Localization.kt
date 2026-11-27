package ai.ara.app

import android.content.Context
import android.content.res.Configuration
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import java.util.Locale

/**
 * Applies the user's in-app language choice (Settings/top-bar toggle) on top
 * of the context the Activity was created with. "system" leaves the phone's
 * locale untouched. Called from `MainActivity.attachBaseContext`, so every
 * resource read below it — including the splash and the first frame — is
 * already in the chosen language.
 */
fun wrapWithAppLocale(base: Context): Context {
    val tag = readAppLocalePref(base)
    if (tag == "system") return base
    val locale = Locale.forLanguageTag(tag)
    Locale.setDefault(locale)
    val config = Configuration(base.resources.configuration)
    config.setLocale(locale)
    config.setLayoutDirection(locale)
    return base.createConfigurationContext(config)
}

/**
 * Reads [LocalConfiguration] first so these recompose correctly if the
 * system language changes while Ara is running. A bare `Locale.getDefault()`
 * read is not observable to Compose (Android Lint's `NonObservableLocale`)
 * and would silently keep showing the old language's content until the
 * next unrelated recomposition happened to catch up.
 */
@Composable
fun isArabicLocale(): Boolean {
    val configuration = LocalConfiguration.current
    return remember(configuration) { Locale.getDefault().language == "ar" }
}

@Composable
fun currentLanguageTag(): String {
    val configuration = LocalConfiguration.current
    return remember(configuration) { Locale.getDefault().language }
}
