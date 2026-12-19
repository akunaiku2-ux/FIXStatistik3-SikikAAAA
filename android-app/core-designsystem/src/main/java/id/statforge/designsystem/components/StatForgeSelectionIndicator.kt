package id.statforge.designsystem.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp

/**
 * Draws a decorative selection indicator without emoji text.
 * Parent selectable semantics or a localized selected label owns the accessible state.
 */
@Composable
internal fun StatForgeSelectionIndicator(
    selected: Boolean,
    modifier: Modifier = Modifier,
    color: Color = LocalContentColor.current,
) {
    Canvas(modifier = modifier.size(18.dp)) {
        val strokeWidth = 2.dp.toPx()
        if (selected) {
            val elbow = Offset(size.width * 0.43f, size.height * 0.74f)
            drawLine(
                color = color,
                start = Offset(size.width * 0.20f, size.height * 0.52f),
                end = elbow,
                strokeWidth = strokeWidth,
                cap = StrokeCap.Round,
            )
            drawLine(
                color = color,
                start = elbow,
                end = Offset(size.width * 0.82f, size.height * 0.26f),
                strokeWidth = strokeWidth,
                cap = StrokeCap.Round,
            )
        } else {
            drawCircle(
                color = color,
                radius = size.minDimension * 0.30f,
                center = center,
                style = Stroke(width = strokeWidth),
            )
        }
    }
}
