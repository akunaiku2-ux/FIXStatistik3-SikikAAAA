package id.statforge.designsystem.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography
import id.statforge.designsystem.theme.StatForgeElevationLevel

/** Editorial result anatomy with stable values and an explicit, accessible disclosure action. */
@Composable
fun StatForgeResultCard(
    kicker: String,
    result: String,
    interpretation: String,
    metadata: String,
    expanded: Boolean,
    onExpandedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    expandLabel: String? = null,
    collapseLabel: String? = null,
    compareLabel: String? = null,
    onCompare: (() -> Unit)? = null,
    evidence: (@Composable () -> Unit)? = null,
    reference: (@Composable () -> Unit)? = null,
) {
    require((compareLabel == null) == (onCompare == null)) {
        "Compare requires both a localized label and a real callback"
    }
    val colors = LocalStatForgeColors.current
    val typography = LocalStatForgeTypography.current
    val resolvedExpandLabel = expandLabel ?: stringResource(R.string.statforge_show_details)
    val resolvedCollapseLabel = collapseLabel ?: stringResource(R.string.statforge_hide_details)
    val disclosureStateDescription = stringResource(
        if (expanded) R.string.statforge_expanded else R.string.statforge_collapsed,
    )
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = LocalStatForgeShapes.current.large,
        color = colors.colorScheme.surfaceContainerLow,
        contentColor = colors.colorScheme.onSurface,
        shadowElevation = StatForgeElevationLevel.Level1.elevation,
        border = BorderStroke(1.dp, colors.colorScheme.outlineVariant),
    ) {
        Column(Modifier.padding(LocalStatForgeSpacing.current.lg)) {
            Text(kicker, style = typography.kicker, softWrap = true)
            Text(
                result,
                style = typography.result,
                softWrap = true,
                modifier = Modifier.padding(top = LocalStatForgeSpacing.current.xs),
            )
            Text(
                interpretation,
                style = typography.body,
                softWrap = true,
                modifier = Modifier.padding(top = LocalStatForgeSpacing.current.sm),
            )
            Text(
                metadata,
                style = typography.metadata,
                softWrap = true,
                modifier = Modifier.padding(top = LocalStatForgeSpacing.current.sm),
            )
            StatForgeButton(
                label = if (expanded) resolvedCollapseLabel else resolvedExpandLabel,
                onClick = { onExpandedChange(!expanded) },
                tone = StatForgeButtonTone.TEXT,
                modifier = Modifier
                    .padding(top = LocalStatForgeSpacing.current.sm)
                    .semantics {
                        stateDescription = disclosureStateDescription
                        if (expanded) {
                            collapse(
                                label = resolvedCollapseLabel,
                                action = {
                                    onExpandedChange(false)
                                    true
                                },
                            )
                        } else {
                            expand(
                                label = resolvedExpandLabel,
                                action = {
                                    onExpandedChange(true)
                                    true
                                },
                            )
                        }
                    }
                    .align(Alignment.End),
            )
            if (evidence != null) {
                StatForgeDisclosureSlot(expanded = expanded) {
                    Column(Modifier.padding(top = LocalStatForgeSpacing.current.md)) { evidence() }
                }
            }
            if (reference != null) {
                StatForgeDisclosureSlot(expanded = expanded) {
                    Column(Modifier.padding(top = LocalStatForgeSpacing.current.md)) { reference() }
                }
            }
            if (compareLabel != null && onCompare != null) {
                StatForgeButton(
                    label = compareLabel,
                    onClick = onCompare,
                    tone = StatForgeButtonTone.SECONDARY,
                    modifier = Modifier.padding(top = LocalStatForgeSpacing.current.sm),
                )
            }
        }
    }
}
