package ai.ara.app

import android.content.Context
import android.content.res.Configuration
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import java.util.Locale

/**
 * Every language the in-app picker offers, in the order it shows them.
 * "system" follows the phone. Each tag needs its own `values-<tag>` folder;
 * `LocaleCoverageTest` fails the build if one is missing or if a language
 * folder exists that the picker never offers. "id" is Indonesian, whose
 * resources Android keeps under the legacy qualifier `values-in`.
 */
val SUPPORTED_LANGUAGE_TAGS = listOf(
    "system", "ar", "en", "tr", "es", "fr", "de", "ru", "fa", "ur", "id", "pt", "it",
    "hi", "zh", "ko", "ja", "nl", "pl", "uk", "bn", "vi", "ms", "sw", "el",
)

/**
 * Applies the user's in-app language choice (Settings) on top of the context
 * the Activity was created with. "system" leaves the phone's own locale in
 * place. Called from `MainActivity.attachBaseContext`, so every resource read
 * below it - including the splash and the first frame - is already in the
 * chosen language.
 *
 * The process default locale is set on both paths. It used to be set only
 * when a language was chosen, so picking Arabic and then going back to
 * "system" left Arabic as `Locale.getDefault()` for the rest of the process:
 * the phone's own language never came back, and anything that reads the
 * default locale (the voice language, formatters) kept answering in Arabic
 * until the app was killed.
 */
fun wrapWithAppLocale(base: Context): Context {
    val tag = readAppLocalePref(base)
    val system = base.resources.configuration.locales[0]
    val locale = if (tag == "system" || tag.isBlank()) {
        if (system.language.isNullOrEmpty()) Locale.getDefault() else system
    } else {
        Locale.forLanguageTag(tag)
    }
    Locale.setDefault(locale)
    if (tag == "system" || tag.isBlank()) return base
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
