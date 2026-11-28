package ai.ara.app

/*
 * Theme spec B10: one bundled Arabic-capable family (Tajawal, OFL) so
 * Arabic never falls back to a random OEM font with different metrics;
 * Latin uses the same family's Latin glyphs. Body/label line heights sit
 * near 1.6x so Arabic diacritics never clip; headings stay tighter.
 */

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

private val Tajawal = FontFamily(
    Font(R.font.tajawal_regular, FontWeight.Normal),
    Font(R.font.tajawal_medium, FontWeight.Medium),
    Font(R.font.tajawal_bold, FontWeight.Bold),
)

private fun style(size: Int, weight: FontWeight, heightFactor: Float) = TextStyle(
    fontFamily = Tajawal,
    fontWeight = weight,
    fontSize = size.sp,
    lineHeight = (size * heightFactor).sp,
)

val AraTypography = Typography(
    headlineSmall = style(24, FontWeight.Bold, 1.3f),
    titleLarge = style(22, FontWeight.Bold, 1.3f),
    titleMedium = style(16, FontWeight.Medium, 1.4f),
    titleSmall = style(14, FontWeight.Medium, 1.4f),
    bodyLarge = style(16, FontWeight.Normal, 1.6f),
    bodyMedium = style(14, FontWeight.Normal, 1.6f),
    bodySmall = style(12, FontWeight.Normal, 1.6f),
    labelLarge = style(14, FontWeight.Medium, 1.5f),
    labelMedium = style(12, FontWeight.Medium, 1.5f),
    labelSmall = style(11, FontWeight.Medium, 1.5f),
)
