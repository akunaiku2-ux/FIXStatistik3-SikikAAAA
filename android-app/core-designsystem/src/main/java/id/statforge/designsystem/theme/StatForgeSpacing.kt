package id.statforge.designsystem.theme

import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The single spacing, readable-measure, gutter, and effective-touch-bound owner. */
object StatForgeSpacing {
    val xs: Dp = 4.dp
    val sm: Dp = 8.dp
    val md: Dp = 12.dp
    val lg: Dp = 16.dp
    val xl: Dp = 24.dp
    val xxl: Dp = 32.dp
    val xxxl: Dp = 48.dp
    val huge: Dp = 64.dp

    val touchMin: Dp = 48.dp
    val contentReadingMax: Dp = 600.dp
    val contentFormMax: Dp = 560.dp
    val contentOutputMax: Dp = 840.dp
    val contentDataMax: Dp = 1200.dp
    val sheetMax: Dp = 640.dp

    val gutterCompact: Dp = 16.dp
    val gutterMedium: Dp = 24.dp
    val gutterExpanded: Dp = 32.dp
}

/** Minimum bounds only; non-overlap and real activation still require layout/runtime verification. */
fun Modifier.statForgeTouchTarget(): Modifier = defaultMinSize(
    minWidth = StatForgeSpacing.touchMin,
    minHeight = StatForgeSpacing.touchMin,
)
