package ai.ara.app

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Theme spec A7: WCAG contrast guards for both schemes. Text pairs must
 * reach 4.5:1, interactive outlines 3:1 against their surface. If a
 * palette tweak ever drops below these ratios, this test fails on CI
 * instead of shipping unreadable text.
 */
class ThemeContrastTest {
    private fun contrast(a: Color, b: Color): Double {
        val l1 = a.luminance().toDouble()
        val l2 = b.luminance().toDouble()
        val hi = maxOf(l1, l2)
        val lo = minOf(l1, l2)
        return (hi + 0.05) / (lo + 0.05)
    }

    private fun assertContrast(name: String, a: Color, b: Color, min: Double) {
        val ratio = contrast(a, b)
        assertTrue("$name: %.2f:1 < %.1f:1".format(ratio, min), ratio >= min)
    }

    private fun checkScheme(
        label: String,
        primary: Color, onPrimary: Color,
        primaryContainer: Color, onPrimaryContainer: Color,
        tertiaryContainer: Color, onTertiaryContainer: Color,
        background: Color, onBackground: Color,
        surface: Color, onSurface: Color,
        surfaceVariant: Color, onSurfaceVariant: Color,
        surfaceContainerHighest: Color,
        errorContainer: Color, onErrorContainer: Color,
        outline: Color,
        status: AraColors,
    ) {
        assertContrast("$label onSurface/surface", onSurface, surface, 4.5)
        assertContrast("$label onBackground/background", onBackground, background, 4.5)
        assertContrast("$label onSurfaceVariant/surfaceVariant", onSurfaceVariant, surfaceVariant, 4.5)
        assertContrast("$label onSurfaceVariant/surfaceContainerHighest", onSurfaceVariant, surfaceContainerHighest, 4.5)
        assertContrast("$label onSurface/surfaceContainerHighest", onSurface, surfaceContainerHighest, 4.5)
        assertContrast("$label primary/background", primary, background, 4.5)
        assertContrast("$label onPrimary/primary", onPrimary, primary, 4.5)
        assertContrast("$label onPrimaryContainer/primaryContainer", onPrimaryContainer, primaryContainer, 4.5)
        assertContrast("$label onTertiaryContainer/tertiaryContainer", onTertiaryContainer, tertiaryContainer, 4.5)
        assertContrast("$label onErrorContainer/errorContainer", onErrorContainer, errorContainer, 4.5)
        assertContrast("$label outline/surface", outline, surface, 3.0)
        assertContrast("$label outline/background", outline, background, 3.0)
        assertContrast("$label onSuccess/success", status.onSuccess, status.success, 3.0)
        assertContrast("$label onSuccessContainer/successContainer", status.onSuccessContainer, status.successContainer, 4.5)
        assertContrast("$label onWarning/warning", status.onWarning, status.warning, 3.0)
    }

    @Test
    fun lightSchemeContrast() = checkScheme(
        "light",
        AraLight.primary, AraLight.onPrimary,
        AraLight.primaryContainer, AraLight.onPrimaryContainer,
        AraLight.tertiaryContainer, AraLight.onTertiaryContainer,
        AraLight.background, AraLight.onBackground,
        AraLight.surface, AraLight.onSurface,
        AraLight.surfaceVariant, AraLight.onSurfaceVariant,
        AraLight.surfaceContainerHighest,
        AraLight.errorContainer, AraLight.onErrorContainer,
        AraLight.outline,
        AraStatusLight,
    )

    @Test
    fun darkSchemeContrast() = checkScheme(
        "dark",
        AraDark.primary, AraDark.onPrimary,
        AraDark.primaryContainer, AraDark.onPrimaryContainer,
        AraDark.tertiaryContainer, AraDark.onTertiaryContainer,
        AraDark.background, AraDark.onBackground,
        AraDark.surface, AraDark.onSurface,
        AraDark.surfaceVariant, AraDark.onSurfaceVariant,
        AraDark.surfaceContainerHighest,
        AraDark.errorContainer, AraDark.onErrorContainer,
        AraDark.outline,
        AraStatusDark,
    )
}
