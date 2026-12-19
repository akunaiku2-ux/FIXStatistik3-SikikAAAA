package id.statforge.designsystem.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color

/** Root color preferences. AMOLED is effective only together with darkTheme. */
data class ColorRequest(
    val darkTheme: Boolean = false,
    val amoled: Boolean = false,
    val dynamicColor: Boolean = false,
    val highContrast: Boolean = false,
)

/**
 * Injectable platform snapshot. [isHighContrast] is true only when the caller has actually
 * resolved a high-contrast scheme; merely requesting high contrast must never set it implicitly.
 */
data class DynamicColorInput(
    val supported: Boolean = false,
    val lightScheme: ColorScheme? = null,
    val darkScheme: ColorScheme? = null,
    val isHighContrast: Boolean = false,
)

/** Distinguishes accepted sources from fallback so preference status is not inferred from color. */
enum class ResolvedColorSource {
    ACADEMIC,
    DYNAMIC,
    ACADEMIC_FALLBACK,
}

/** Records why a requested source was not honored; NONE is reserved for an accepted source. */
enum class ColorFallbackReason {
    NONE,
    DYNAMIC_UNSUPPORTED,
    DYNAMIC_UNAVAILABLE,
    HIGH_CONTRAST_UNAVAILABLE,
    CONTRAST_REJECTED,
}

/** Resolved roles and status stay bound to the original request and Academic chart subtree. */
data class ColorResolution(
    val colors: ResolvedColors,
    val chartColors: ChartColorTokens,
    val source: ResolvedColorSource,
    val fallbackReason: ColorFallbackReason,
    val highContrastHonored: Boolean,
    val request: ColorRequest,
    val rejectedPairs: List<ContrastPair> = emptyList(),
) {
    val isFallback: Boolean get() = source == ResolvedColorSource.ACADEMIC_FALLBACK
    val preferenceHonored: Boolean get() = !isFallback && highContrastHonored
}

/** Pure, JVM-testable color-source policy; Android context lookup stays outside this object. */
object DynamicColorResolver {
    fun resolve(request: ColorRequest, dynamicInput: DynamicColorInput = DynamicColorInput()): ColorResolution {
        val academic = AcademicPalette.forMode(
            darkTheme = request.darkTheme,
            amoled = request.amoled,
        )
        val chartColors = academicChartColors(academic)

        if (!request.dynamicColor) {
            return if (request.highContrast) {
                fallback(request, academic, chartColors, ColorFallbackReason.HIGH_CONTRAST_UNAVAILABLE)
            } else {
                ColorResolution(
                    colors = academic,
                    chartColors = chartColors,
                    source = ResolvedColorSource.ACADEMIC,
                    fallbackReason = ColorFallbackReason.NONE,
                    highContrastHonored = true,
                    request = request,
                )
            }
        }
        if (!dynamicInput.supported) {
            return fallback(request, academic, chartColors, ColorFallbackReason.DYNAMIC_UNSUPPORTED)
        }
        val selected = (if (request.darkTheme) dynamicInput.darkScheme else dynamicInput.lightScheme)
            ?: return fallback(request, academic, chartColors, ColorFallbackReason.DYNAMIC_UNAVAILABLE)
        if (request.highContrast && !dynamicInput.isHighContrast) {
            return fallback(request, academic, chartColors, ColorFallbackReason.HIGH_CONTRAST_UNAVAILABLE)
        }

        val scheme = if (request.darkTheme && request.amoled) {
            remapDynamicAmoled(selected)
        } else {
            selected
        }
        // Academic data/status/chart/focus/series roles are never recolored by a wallpaper.
        val candidate = ResolvedColors(scheme, academic.extensions)
        val failures = AcademicContrastPolicy.failures(candidate)
        if (failures.isNotEmpty()) {
            return fallback(
                request = request,
                academic = academic,
                chartColors = chartColors,
                reason = ColorFallbackReason.CONTRAST_REJECTED,
                rejectedPairs = failures,
            )
        }
        return ColorResolution(
            colors = candidate,
            chartColors = chartColors,
            source = ResolvedColorSource.DYNAMIC,
            fallbackReason = ColorFallbackReason.NONE,
            highContrastHonored = !request.highContrast || dynamicInput.isHighContrast,
            request = request,
        )
    }

    /**
     * Apply the exact Dynamic + AMOLED neutral remap to one resolved dynamic dark scheme.
     * Accent, container, on-accent, inversePrimary, and fixed roles remain from that same scheme.
     * surfaceBright/Dim use reviewed container aliases; pure black is the surfaceDim lower floor.
     */
    fun remapDynamicAmoled(scheme: ColorScheme): ColorScheme {
        val black = Color.Black
        val lowest = black
        val low = color(0x0A0D0F)
        val container = color(0x101416)
        val high = color(0x181D20)
        val highest = color(0x293135)
        val onSurface = color(0xF2F5F6)
        return scheme.copy(
            background = black,
            onBackground = onSurface,
            surface = black,
            onSurface = onSurface,
            surfaceVariant = container,
            onSurfaceVariant = color(0xC4D0D4),
            surfaceTint = scheme.primary,
            inverseSurface = onSurface,
            inverseOnSurface = container,
            outline = color(0xA7B8BE),
            outlineVariant = color(0x65767C),
            scrim = black,
            surfaceBright = highest,
            surfaceDim = lowest,
            surfaceContainerLowest = lowest,
            surfaceContainerLow = low,
            surfaceContainer = container,
            surfaceContainerHigh = high,
            surfaceContainerHighest = highest,
        )
    }

    fun academicChartColors(academic: ResolvedColors): ChartColorTokens = ChartColorTokens(
        background = academic.extensions.chartBackground,
        text = academic.colorScheme.onSurface,
        axis = academic.extensions.chartAxis,
        series = academic.extensions.series,
    )

    private fun fallback(
        request: ColorRequest,
        academic: ResolvedColors,
        chartColors: ChartColorTokens,
        reason: ColorFallbackReason,
        rejectedPairs: List<ContrastPair> = emptyList(),
    ): ColorResolution = ColorResolution(
        colors = academic,
        chartColors = chartColors,
        source = ResolvedColorSource.ACADEMIC_FALLBACK,
        fallbackReason = reason,
        highContrastHonored = false,
        rejectedPairs = rejectedPairs,
        request = request,
    )

    private fun color(rgb: Int): Color = Color(0xFF000000L or rgb.toLong())
}
