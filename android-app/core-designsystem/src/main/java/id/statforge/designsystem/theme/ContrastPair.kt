package id.statforge.designsystem.theme

import androidx.compose.ui.graphics.Color

/** One enumerable foreground/ground requirement used by static and dynamic resolution. */
data class ContrastPair(
    val name: String,
    val foreground: Color,
    val background: Color,
    val minimum: Double,
    val family: ContrastFamily,
) {
    val ratio: Double get() = ColorContrast.ratio(foreground, background)
    val passes: Boolean get() = ratio >= minimum
}

/** Groups requirements by provenance; membership never lowers the pair's explicit threshold. */
enum class ContrastFamily {
    BASELINE,
    SUPPLEMENTAL_MATERIAL,
    FOCUS,
}
