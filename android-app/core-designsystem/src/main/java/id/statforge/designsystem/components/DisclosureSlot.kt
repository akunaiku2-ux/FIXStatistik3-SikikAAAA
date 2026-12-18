package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.hideFromAccessibility

/**
 * Keeps disclosure content composed while changing only its visibility modifier.
 *
 * Collapsed content is measured with the incoming constraints but reports zero bounds, clips its
 * drawing, and is hidden from accessibility. The content call itself is never conditional, so
 * remembered values and observable slot state survive both collapse and expansion.
 */
@Composable
internal fun StatForgeDisclosureSlot(
    expanded: Boolean,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    StatForgeDisclosureContent(expanded) { visibilityModifier ->
        Box(modifier = modifier.then(visibilityModifier)) {
            content()
        }
    }
}

/** Runtime-policy seam; UI rendering and semantics bounds still require Android UI tests. */
@Composable
internal fun StatForgeDisclosureContent(
    expanded: Boolean,
    content: @Composable (Modifier) -> Unit,
) {
    val visibilityModifier = remember(expanded) {
        if (expanded) {
            Modifier
        } else {
            Modifier
                .clearAndSetSemantics { hideFromAccessibility() }
                .clipToBounds()
                .layout { measurable, constraints ->
                    val placeable = measurable.measure(constraints)
                    layout(width = 0, height = 0) {
                        placeable.placeRelative(x = 0, y = 0)
                    }
                }
        }
    }
    content(visibilityModifier)
}
