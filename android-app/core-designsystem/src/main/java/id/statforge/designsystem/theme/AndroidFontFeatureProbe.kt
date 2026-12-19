package id.statforge.designsystem.theme

import android.graphics.Typeface
import android.os.Build
import android.text.TextPaint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import java.util.Locale
import kotlin.math.abs

private const val DIGIT_PROBE = "0123456789"

/**
 * Creates a probe keyed by the current measurer, density/font scale, and locale.
 * Results are not remembered: every verify call measures the current resolved inputs again.
 */
@Composable
fun rememberAndroidFontFeatureProbe(): FontFeatureProbe {
    val measurer = rememberTextMeasurer()
    val density = LocalDensity.current
    val context = LocalContext.current
    val locale = context.resources.configuration.locales[0]
    return remember(measurer, density, locale) {
        AndroidFontFeatureProbe(measurer, density, locale)
    }
}

/** Android-only implementation; local JVM tests must never treat its stubs as runtime evidence. */
class AndroidFontFeatureProbe(
    private val measurer: TextMeasurer,
    private val density: Density,
    private val locale: Locale,
) : FontFeatureProbe {
    override fun verify(style: TextStyle, sample: String): FontFeatureReport {
        require(style.fontSize.isSp) { "Font probing requires an sp text size" }
        require(style.fontFeatureSettings == StatForgeTypography.TABULAR_NUMBERS) {
            "Font probing requires the numeric tnum style"
        }
        val layout = measurer.measure(
            text = DIGIT_PROBE,
            style = style,
            softWrap = false,
            maxLines = 1,
            layoutDirection = LayoutDirection.Ltr,
        )
        val positions = (0..DIGIT_PROBE.length).map { offset ->
            layout.getHorizontalPosition(offset, usePrimaryDirection = true)
        }
        val advances = positions.zipWithNext { first, second -> abs(second - first) }
        val typeface = resolveExactPlatformTypeface(style)
        val missingGlyphs = mutableListOf<Char>()
        if (typeface != null) {
            val paint = TextPaint()
            paint.typeface = typeface
            paint.textSize = style.fontSize.value *
                this@AndroidFontFeatureProbe.density.density *
                this@AndroidFontFeatureProbe.density.fontScale
            paint.fontFeatureSettings = style.fontFeatureSettings
            paint.textLocale = locale
            sample.forEach { character ->
                if (!paint.hasGlyph(character.toString())) missingGlyphs += character
            }
        }
        return FontFeatureReport(
            family = style.fontFamily ?: FontFamily.Default,
            featureSettings = style.fontFeatureSettings,
            advances = advances,
            missingGlyphs = missingGlyphs,
            // A null typeface means the glyph/weight half was not verified, so the full report fails.
            measuredOnAndroidRuntime = typeface != null,
        )
    }

    private fun resolveExactPlatformTypeface(style: TextStyle): Typeface? {
        val base = when (style.fontFamily) {
            null, FontFamily.Default, FontFamily.SansSerif -> Typeface.DEFAULT
            FontFamily.Monospace -> Typeface.MONOSPACE
            FontFamily.Serif -> Typeface.SERIF
            else -> return null
        }
        val weight = style.fontWeight?.weight ?: FontWeight.Normal.weight
        val italic = style.fontStyle == FontStyle.Italic
        if (Build.VERSION.SDK_INT >= 28) {
            return Typeface.create(base, weight, italic).takeIf { resolved ->
                resolved.weight == weight && resolved.isItalic == italic
            }
        }
        // Older APIs cannot resolve arbitrary weights exactly; do not substitute bold and claim success.
        return if (weight == FontWeight.Normal.weight && !italic) base else null
    }
}
