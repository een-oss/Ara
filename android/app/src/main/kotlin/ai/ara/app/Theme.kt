package ai.ara.app

/*
 * The Ara Material3 theme, extracted from MainActivity.kt (theme spec A1).
 * Brand violet is kept (#7C3AED light / #A78BFA dark). Fixes from the
 * theme review:
 *  - surfaceContainerHighest is NEUTRAL so plain Cards stop rendering
 *    violet; primaryContainer is now emphasis-only (A2);
 *  - tertiary is a distinct amber used for the cloud indicator and the
 *    tool-confirmation card (A3);
 *  - a semantic AraColors extension (success/warning/info) via
 *    CompositionLocal, so status never borrows the brand primary (A4);
 *  - contrast: onSurfaceVariant light #4B5563, outlines >= 3:1 (A5),
 *    full role set in both schemes (A6), checked by ThemeContrastTest;
 *  - optional "match system colors" on Android 12+ (A8), default OFF;
 *  - system bars follow the IN-APP theme, not the system one (A9).
 */

import android.app.Activity
import android.os.Build
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp

internal val AraLight = lightColorScheme(
    // Matches the ARA web app: violet accent, white background, light-gray
    // flat cards, near-black headings, gray secondary text.
    primary = Color(0xFF7C3AED),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFF3E8FF),
    onPrimaryContainer = Color(0xFF2E1065),
    secondary = Color(0xFF7C3AED),
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFF3E8FF),
    onSecondaryContainer = Color(0xFF2E1065),
    // A3: amber, visibly not violet - cloud indicator, confirmation cards.
    tertiary = Color(0xFFB45309),
    onTertiary = Color.White,
    tertiaryContainer = Color(0xFFFEF3C7),
    onTertiaryContainer = Color(0xFF3B2A06),
    background = Color(0xFFFFFFFF),
    onBackground = Color(0xFF111827),
    surface = Color(0xFFFFFFFF),
    onSurface = Color(0xFF111827),
    surfaceVariant = Color(0xFFF4F4F6),
    onSurfaceVariant = Color(0xFF4B5563), // A5: was #6B7280 (4.0:1), now > 4.5:1
    surfaceTint = Color(0xFFFFFFFF),
    surfaceContainerLowest = Color(0xFFFFFFFF),
    surfaceContainerLow = Color(0xFFF9F9FB),
    surfaceContainer = Color(0xFFF4F4F6),
    surfaceContainerHigh = Color(0xFFEFEFF2),
    // A2: neutral, not violet - this is the default Card container.
    surfaceContainerHighest = Color(0xFFE9E9EE),
    surfaceDim = Color(0xFFDEDEE4),
    surfaceBright = Color(0xFFFFFFFF),
    error = Color(0xFFB3261E),
    onError = Color.White,
    errorContainer = Color(0xFFF9DEDC),
    onErrorContainer = Color(0xFF410E0B),
    outline = Color(0xFF8E93A0), // A5: >= 3:1 against surface for input borders
    outlineVariant = Color(0xFFE5E7EB),
    inverseSurface = Color(0xFF322F35),
    inverseOnSurface = Color(0xFFF5EFF7),
    inversePrimary = Color(0xFFA78BFA),
    scrim = Color.Black,
)

internal val AraDark = darkColorScheme(
    primary = Color(0xFFA78BFA),
    onPrimary = Color(0xFF2E1065),
    primaryContainer = Color(0xFF2B2550),
    onPrimaryContainer = Color(0xFFEDE9FE),
    secondary = Color(0xFFA78BFA),
    onSecondary = Color(0xFF2E1065),
    secondaryContainer = Color(0xFF2B2550),
    onSecondaryContainer = Color(0xFFEDE9FE),
    tertiary = Color(0xFFFBBF24),
    onTertiary = Color(0xFF3B2A06),
    tertiaryContainer = Color(0xFF3B2A06),
    onTertiaryContainer = Color(0xFFFEF3C7),
    background = Color(0xFF0E0D14),
    onBackground = Color(0xFFEDEBF5),
    surface = Color(0xFF17151F),
    onSurface = Color(0xFFEDEBF5),
    surfaceVariant = Color(0xFF211F2C),
    onSurfaceVariant = Color(0xFFA9A6BD),
    surfaceTint = Color(0xFF17151F),
    surfaceContainerLowest = Color(0xFF0E0D14),
    surfaceContainerLow = Color(0xFF17151F),
    surfaceContainer = Color(0xFF17151F),
    surfaceContainerHigh = Color(0xFF211F2C),
    surfaceContainerHighest = Color(0xFF2A2838), // A2: neutral dark card
    surfaceDim = Color(0xFF0E0D14),
    surfaceBright = Color(0xFF38353F),
    error = Color(0xFFF2B8B5),
    onError = Color(0xFF601410),
    errorContainer = Color(0xFF8C1D18),
    onErrorContainer = Color(0xFFF9DEDC),
    outline = Color(0xFF6E6B88), // A5
    outlineVariant = Color(0xFF3A3750),
    inverseSurface = Color(0xFFE6E0E9),
    inverseOnSurface = Color(0xFF322F35),
    inversePrimary = Color(0xFF7C3AED),
    scrim = Color.Black,
)

private val AraShapes = Shapes(
    small = RoundedCornerShape(12.dp),
    medium = RoundedCornerShape(20.dp),
    large = RoundedCornerShape(20.dp),
    extraLarge = RoundedCornerShape(28.dp),
)

/**
 * Semantic status colors (A4): success ("installed", security scan OK),
 * warning (thermal notice), info. Status must never borrow the brand
 * primary: violet means "Ara/action", never "state".
 */
data class AraColors(
    val success: Color,
    val onSuccess: Color,
    val successContainer: Color,
    val onSuccessContainer: Color,
    val warning: Color,
    val onWarning: Color,
    val info: Color,
    val onInfo: Color,
)

internal val AraStatusLight = AraColors(
    success = Color(0xFF15803D),
    onSuccess = Color.White,
    successContainer = Color(0xFFDCFCE7),
    onSuccessContainer = Color(0xFF052E16),
    warning = Color(0xFFB45309),
    onWarning = Color.White,
    info = Color(0xFF0369A1),
    onInfo = Color.White,
)

internal val AraStatusDark = AraColors(
    success = Color(0xFF4ADE80),
    onSuccess = Color(0xFF052E16),
    successContainer = Color(0xFF14532D),
    onSuccessContainer = Color(0xFFDCFCE7),
    warning = Color(0xFFFBBF24),
    onWarning = Color(0xFF3B2A06),
    info = Color(0xFF38BDF8),
    onInfo = Color(0xFF082F49),
)

val LocalAraColors = staticCompositionLocalOf { AraStatusLight }

@Composable
fun AraTheme(mode: ThemeMode = ThemeMode.System, content: @Composable () -> Unit) {
    val dark = when (mode) {
        ThemeMode.System -> isSystemInDarkTheme()
        ThemeMode.Light -> false
        ThemeMode.Dark -> true
    }
    // A8: wallpaper-based dynamic colors, opt-in only (Android 12+).
    val ctx = LocalContext.current
    val dynamic = readDynamicColorPref(ctx) && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    val scheme = when {
        dynamic && dark -> dynamicDarkColorScheme(ctx)
        dynamic -> dynamicLightColorScheme(ctx)
        dark -> AraDark
        else -> AraLight
    }
    // A9: status/nav icon contrast follows the IN-APP theme, so a dark
    // Ara on a light phone (or the reverse) never draws invisible icons.
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            (view.context as? androidx.activity.ComponentActivity)?.enableEdgeToEdge(
                statusBarStyle = SystemBarStyle.auto(
                    android.graphics.Color.TRANSPARENT,
                    android.graphics.Color.TRANSPARENT,
                ) { dark },
                navigationBarStyle = SystemBarStyle.auto(
                    android.graphics.Color.TRANSPARENT,
                    android.graphics.Color.TRANSPARENT,
                ) { dark },
            )
        }
    }
    CompositionLocalProvider(LocalAraColors provides if (dark) AraStatusDark else AraStatusLight) {
        MaterialTheme(colorScheme = scheme, shapes = AraShapes, typography = AraTypography, content = content)
    }
}
