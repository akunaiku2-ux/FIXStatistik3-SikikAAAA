package id.statforge.designsystem.components

import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.LocalStatForgeColors
import kotlin.math.max

/** The specified inside-bounds geometry: 2 dp outer ring, 1 dp gap, 2 dp inner ring. */
internal object StatForgeFocusRingSpec {
    val outerRingWidth: Dp = 2.dp
    val ringGapWidth: Dp = 1.dp
    val innerRingWidth: Dp = 2.dp
    val outerRingCenterInset: Dp = outerRingWidth * 0.5f
    val innerRingCenterInset: Dp = outerRingWidth + ringGapWidth + innerRingWidth * 0.5f
    val totalRingWidth: Dp = outerRingWidth + ringGapWidth + innerRingWidth
}

/**
 * Draws the StatForge dual-ring indicator from the owning control's existing focus interactions.
 *
 * The same [interactionSource] must be supplied to the owning clickable/selectable modifier. This
 * modifier deliberately adds no focus target, semantics, or key handler, so it cannot create a
 * second focus stop or replace the control's Enter/Space behavior. [shape] must be the shape used
 * by that control; the rings are drawn inside its bounds and do not change layout or touch bounds.
 */
@Composable
fun Modifier.statForgeFocusIndicator(
    interactionSource: InteractionSource,
    shape: Shape,
    enabled: Boolean = true,
): Modifier {
    val focused by interactionSource.collectIsFocusedAsState()
    val focusColors = LocalStatForgeColors.current.extensions
    if (!enabled || !focused) return this
    return this.drawWithContent {
        drawContent()
        drawStatForgeFocusIndicator(
            shape = shape,
            outerColor = focusColors.focusOuter,
            innerColor = focusColors.focusInner,
        )
    }
}

private fun DrawScope.drawStatForgeFocusIndicator(
    shape: Shape,
    outerColor: Color,
    innerColor: Color,
) {
    val outline = shape.createOutline(size, layoutDirection, this)
    val outerInset = with(density) { StatForgeFocusRingSpec.outerRingCenterInset.toPx() }
    val innerInset = with(density) { StatForgeFocusRingSpec.innerRingCenterInset.toPx() }
    val outerOutline = outline.insetForStatForgeFocus(outerInset) ?: return
    val innerOutline = outline.insetForStatForgeFocus(innerInset) ?: return
    val outerWidth = with(density) { StatForgeFocusRingSpec.outerRingWidth.toPx() }
    val innerWidth = with(density) { StatForgeFocusRingSpec.innerRingWidth.toPx() }
    drawOutline(outerOutline, outerColor, style = Stroke(outerWidth))
    drawOutline(innerOutline, innerColor, style = Stroke(innerWidth))
}

/**
 * Insets a rectangular or rounded outline while preserving its corner geometry.
 *
 * A generic path has no generally correct bounding-box inset, so it is rejected explicitly rather
 * than rendered with a misleading ring. StatForge's current shapes produce rectangle/rounded
 * outlines. Null means that the requested inset cannot fit inside the supplied bounds.
 */
internal fun Outline.insetForStatForgeFocus(insetPx: Float): Outline? {
    require(insetPx >= 0f) { "Focus ring inset must not be negative" }
    if (bounds.width <= insetPx * 2f || bounds.height <= insetPx * 2f) return null
    return when (this) {
        is Outline.Rectangle -> Outline.Rectangle(rect.deflate(insetPx))
        is Outline.Rounded -> Outline.Rounded(
            RoundRect(
                left = roundRect.left + insetPx,
                top = roundRect.top + insetPx,
                right = roundRect.right - insetPx,
                bottom = roundRect.bottom - insetPx,
                topLeftCornerRadius = roundRect.topLeftCornerRadius.shrinkForFocus(insetPx),
                topRightCornerRadius = roundRect.topRightCornerRadius.shrinkForFocus(insetPx),
                bottomRightCornerRadius = roundRect.bottomRightCornerRadius.shrinkForFocus(insetPx),
                bottomLeftCornerRadius = roundRect.bottomLeftCornerRadius.shrinkForFocus(insetPx),
            ),
        )
        is Outline.Generic -> throw IllegalArgumentException(
            "StatForge focus indicators require a rectangular or rounded outline",
        )
    }
}

private fun CornerRadius.shrinkForFocus(insetPx: Float): CornerRadius = CornerRadius(
    x = max(0f, x - insetPx),
    y = max(0f, y - insetPx),
)
