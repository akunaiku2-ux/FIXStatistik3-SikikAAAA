package id.statforge.designsystem.theme

import androidx.compose.ui.graphics.Color

/** Statistical and status roles that are not part of Material's standard ColorScheme. */
data class StatForgeColorTokens(
    val success: Color,
    val onSuccess: Color,
    val successContainer: Color,
    val onSuccessContainer: Color,
    val warning: Color,
    val onWarning: Color,
    val warningContainer: Color,
    val onWarningContainer: Color,
    val missing: Color,
    val missingContainer: Color,
    val onMissingContainer: Color,
    val disabledContent: Color,
    val disabledContainer: Color,
    val chartBackground: Color,
    val chartAxis: Color,
    val focusInner: Color,
    val focusOuter: Color,
    val shadow: Color,
    val series: List<Color>,
) {
    init {
        require(series.size == SERIES_COUNT) { "Exactly $SERIES_COUNT series colors are required" }
    }

    fun series(index: Int): Color = series[index]

    companion object {
        const val SERIES_COUNT = 6
    }
}
