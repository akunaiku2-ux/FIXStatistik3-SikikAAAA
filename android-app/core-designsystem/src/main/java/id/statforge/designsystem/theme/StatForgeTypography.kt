package id.statforge.designsystem.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

/**
 * Single semantic type owner. Declaring `tnum` here is not evidence of equal advances;
 * [FontFeatureProbe] must verify the resolved platform font and fallback glyphs at runtime.
 */
class StatForgeTypography(
    val hero: TextStyle = textStyle(36, 44, FontWeight.W700),
    val result: TextStyle = textStyle(28, 36, FontWeight.W700),
    val section: TextStyle = textStyle(22, 28, FontWeight.W600),
    val cardTitle: TextStyle = textStyle(16, 24, FontWeight.W600),
    val body: TextStyle = textStyle(16, 24, FontWeight.W400, tracking = 0.2),
    val bodyCompact: TextStyle = textStyle(14, 20, FontWeight.W400, tracking = 0.1),
    val metadata: TextStyle = textStyle(12, 16, FontWeight.W500, tracking = 0.2),
    val label: TextStyle = textStyle(14, 20, FontWeight.W600, tracking = 0.1),
    val labelSmall: TextStyle = textStyle(12, 16, FontWeight.W600, tracking = 0.2),
    val kicker: TextStyle = textStyle(12, 16, FontWeight.W700, tracking = 0.8),
    val numeric: TextStyle = textStyle(
        size = 14,
        lineHeight = 20,
        weight = FontWeight.W500,
        featureSettings = TABULAR_NUMBERS,
    ),
    val numericLarge: TextStyle = textStyle(
        size = 24,
        lineHeight = 32,
        weight = FontWeight.W700,
        featureSettings = TABULAR_NUMBERS,
    ),
    val code: TextStyle = textStyle(
        size = 14,
        lineHeight = 20,
        weight = FontWeight.W400,
        family = FontFamily.Monospace,
    ),
) {
    /** Material defaults for shared roles; semantic locals retain the exact variants above. */
    val material: Typography = Typography(
        fontFamily = FontFamily.Default,
        displaySmall = hero,
        headlineMedium = result,
        headlineSmall = numericLarge,
        titleLarge = section,
        titleMedium = cardTitle,
        bodyLarge = body,
        bodyMedium = bodyCompact,
        bodySmall = metadata,
        labelLarge = label,
        labelMedium = labelSmall,
    )

    companion object {
        const val TABULAR_NUMBERS = "tnum"
        val Default = StatForgeTypography()
    }
}

private fun textStyle(
    size: Int,
    lineHeight: Int,
    weight: FontWeight,
    tracking: Double = 0.0,
    family: FontFamily = FontFamily.Default,
    featureSettings: String? = null,
): TextStyle = TextStyle(
    fontFamily = family,
    fontWeight = weight,
    fontSize = size.sp,
    lineHeight = lineHeight.sp,
    letterSpacing = tracking.sp,
    fontFeatureSettings = featureSettings,
)

/** A numeric text composable must use these roles rather than recreating a local TextStyle. */
fun StatForgeTypography.numeric(large: Boolean = false): TextStyle =
    if (large) numericLarge else numeric

/** Exercises digits, Latin, mathematical signs, and Greek fallback glyphs on a real runtime. */
const val DEFAULT_FONT_PROBE_SAMPLE = "0123456789AaZz−+,.%±=≈∞βχ²"

/** Allows only floating-point noise in digit advances; glyph and runtime gates remain separate. */
const val DIGIT_ADVANCE_TOLERANCE_PX = 0.01f

/** Expected probe input; the interface is implemented by the Android runtime probe, not JVM fakes. */
interface FontFeatureProbe {
    fun verify(style: TextStyle, sample: String = DEFAULT_FONT_PROBE_SAMPLE): FontFeatureReport
}

/**
 * Combines measured advances/glyph results with an explicit runtime flag.
 * Host tests must assert that flag directly rather than copying it to force a passing report.
 */
data class FontFeatureReport(
    val family: FontFamily,
    val featureSettings: String?,
    val advances: List<Float>,
    val missingGlyphs: List<Char>,
    /** True only when Compose advances and exact platform glyph/weight probes both ran on Android. */
    val measuredOnAndroidRuntime: Boolean,
) {
    val hasEqualDigitAdvances: Boolean
        get() = advances.size == 10 &&
            advances.all { it.isFinite() && it > 0f } &&
            (advances.max() - advances.min()) <= DIGIT_ADVANCE_TOLERANCE_PX
    val passes: Boolean
        get() = measuredOnAndroidRuntime &&
            featureSettings == StatForgeTypography.TABULAR_NUMBERS &&
            hasEqualDigitAdvances &&
            missingGlyphs.isEmpty()
}
