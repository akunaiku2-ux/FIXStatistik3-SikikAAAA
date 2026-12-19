package id.statforge.designsystem.theme

import androidx.compose.ui.graphics.Color

/** Explicit Academic chart ground, text, axes, and redundantly encoded series roles. */
data class ChartColorTokens(
    val background: Color,
    val text: Color,
    val axis: Color,
    val series: List<Color>,
) {
    init {
        require(series.size == StatForgeColorTokens.SERIES_COUNT) {
            "Exactly ${StatForgeColorTokens.SERIES_COUNT} series colors are required"
        }
    }

    fun series(index: Int): Color = series[index]
}
