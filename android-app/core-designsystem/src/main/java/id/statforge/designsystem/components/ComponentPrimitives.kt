package id.statforge.designsystem.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.AssistChip
import androidx.compose.material3.AssistChipDefaults
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonColors
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.SplitButtonDefaults
import androidx.compose.material3.SplitButtonLayout
import androidx.compose.material3.SplitButtonShapes
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography
import id.statforge.designsystem.theme.ResolvedColors

/** A real gateway fraction, normalized and validated before it reaches a progress composable. */
@JvmInline
value class NormalizedProgress private constructor(val value: Float) {
    init {
        require(value.isFinite() && value in 0f..1f) {
            "Progress must be finite and normalized to 0..1"
        }
    }

    companion object {
        fun of(value: Float): NormalizedProgress = NormalizedProgress(value)
    }
}

/** Pure submission policy; the composable also guards the callback, not just the enabled visual. */
data class StatForgeActionPolicy(val busy: Boolean, val cancelSupported: Boolean) {
    val canSubmit: Boolean get() = !busy
    val canCancel: Boolean get() = cancelSupported
    val showsCancel: Boolean get() = busy && cancelSupported
}

/** Shared action semantics prevent individual button families from inventing local color roles. */
enum class StatForgeButtonTone {
    PRIMARY,
    SECONDARY,
    ERROR,
    TEXT,
}

/**
 * Applies StatForge tokens and effective touch bounds while the caller supplies a real action.
 * Labels wrap instead of being truncated to preserve localized content.
 */
@Composable
fun StatForgeButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    tone: StatForgeButtonTone = StatForgeButtonTone.PRIMARY,
) {
    val colors = LocalStatForgeColors.current
    val scheme = colors.colorScheme
    val extensions = colors.extensions
    val typography = LocalStatForgeTypography.current
    val shapes = LocalStatForgeShapes.current
    val buttonColors = when (tone) {
        StatForgeButtonTone.PRIMARY -> ButtonDefaults.buttonColors(
            containerColor = scheme.primary,
            contentColor = scheme.onPrimary,
            disabledContainerColor = extensions.disabledContainer,
            disabledContentColor = extensions.disabledContent,
        )
        StatForgeButtonTone.SECONDARY -> ButtonDefaults.buttonColors(
            containerColor = scheme.secondaryContainer,
            contentColor = scheme.onSecondaryContainer,
            disabledContainerColor = extensions.disabledContainer,
            disabledContentColor = extensions.disabledContent,
        )
        StatForgeButtonTone.ERROR -> ButtonDefaults.buttonColors(
            containerColor = scheme.error,
            contentColor = scheme.onError,
            disabledContainerColor = extensions.disabledContainer,
            disabledContentColor = extensions.disabledContent,
        )
        StatForgeButtonTone.TEXT -> ButtonDefaults.textButtonColors(
            containerColor = androidx.compose.ui.graphics.Color.Transparent,
            contentColor = scheme.primary,
            disabledContainerColor = androidx.compose.ui.graphics.Color.Transparent,
            disabledContentColor = extensions.disabledContent,
        )
    }
    val content: @Composable () -> Unit = {
        Text(
            text = label,
            style = typography.label,
            softWrap = true,
            overflow = TextOverflow.Visible,
        )
    }
    val interactionSource = remember { MutableInteractionSource() }
    val buttonModifier = modifier
        .minimumInteractiveComponentSize()
        .statForgeFocusIndicator(
            interactionSource = interactionSource,
            shape = shapes.medium,
            enabled = enabled,
        )
    when (tone) {
        StatForgeButtonTone.TEXT -> TextButton(
            onClick = onClick,
            modifier = buttonModifier,
            enabled = enabled,
            shape = shapes.medium,
            interactionSource = interactionSource,
            colors = buttonColors,
            contentPadding = PaddingValues(
                horizontal = LocalStatForgeSpacing.current.lg,
                vertical = LocalStatForgeSpacing.current.sm,
            ),
            content = { content() },
        )
        StatForgeButtonTone.PRIMARY, StatForgeButtonTone.SECONDARY, StatForgeButtonTone.ERROR ->
            Button(
                onClick = onClick,
                modifier = buttonModifier,
                enabled = enabled,
                shape = shapes.medium,
                interactionSource = interactionSource,
                colors = buttonColors,
                contentPadding = PaddingValues(
                    horizontal = LocalStatForgeSpacing.current.lg,
                    vertical = LocalStatForgeSpacing.current.sm,
                ),
                content = { content() },
            )
    }
}

/**
 * Blocks duplicate submission while busy and exposes cancel only when a real callback exists.
 * Busy visuals never substitute for the callback guard in the submission policy.
 */
@Composable
fun StatForgeSubmitButton(
    label: String,
    onClick: () -> Unit,
    busy: Boolean,
    modifier: Modifier = Modifier,
    busyLabel: String? = null,
    cancelLabel: String? = null,
    onCancel: (() -> Unit)? = null,
    tone: StatForgeButtonTone = StatForgeButtonTone.PRIMARY,
) {
    val policy = StatForgeActionPolicy(busy = busy, cancelSupported = onCancel != null)
    val resolvedBusyLabel = busyLabel ?: stringResource(R.string.statforge_working)
    val resolvedCancelLabel = cancelLabel ?: stringResource(R.string.statforge_cancel)
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(LocalStatForgeSpacing.current.sm),
    ) {
        StatForgeButton(
            label = if (busy) resolvedBusyLabel else label,
            onClick = { if (policy.canSubmit) onClick() },
            enabled = policy.canSubmit,
            tone = tone,
        )
        if (policy.showsCancel && onCancel != null) {
            StatForgeButton(
                label = resolvedCancelLabel,
                onClick = onCancel,
                enabled = policy.canCancel,
                tone = StatForgeButtonTone.TEXT,
            )
        }
    }
}

internal fun splitButtonLeadingColors(colors: ResolvedColors): ButtonColors = ButtonColors(
    containerColor = colors.colorScheme.primary,
    contentColor = colors.colorScheme.onPrimary,
    disabledContainerColor = colors.extensions.disabledContainer,
    disabledContentColor = colors.extensions.disabledContent,
)

internal fun splitButtonTrailingColors(colors: ResolvedColors): ButtonColors = ButtonColors(
    containerColor = Color.Transparent,
    contentColor = colors.colorScheme.primary,
    disabledContainerColor = colors.extensions.disabledContainer,
    disabledContentColor = colors.extensions.disabledContent,
)

internal fun splitButtonBorder(colors: ResolvedColors, enabled: Boolean): BorderStroke = BorderStroke(
    width = 1.dp,
    color = if (enabled) colors.colorScheme.outline else colors.extensions.disabledContent,
)

internal fun filterChipBorder(
    colors: ResolvedColors,
    enabled: Boolean,
    selected: Boolean,
): BorderStroke = BorderStroke(
    width = if (selected) 0.dp else 1.dp,
    color = when {
        enabled && selected -> Color.Transparent
        !enabled -> colors.extensions.disabledContent
        else -> colors.colorScheme.outline
    },
)

internal fun assistChipBorder(colors: ResolvedColors, enabled: Boolean): BorderStroke = BorderStroke(
    width = 1.dp,
    color = if (enabled) colors.colorScheme.outline else colors.extensions.disabledContent,
)

internal fun statForgePanelBorder(colors: ResolvedColors): BorderStroke = BorderStroke(
    width = 1.dp,
    color = colors.colorScheme.outline,
)

/** A primary action and a distinct contextual action, using the pinned stable split layout. */
@Composable
fun StatForgeSplitButton(
    leadingLabel: String,
    onLeadingClick: () -> Unit,
    trailingLabel: String,
    onTrailingClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val resolvedColors = LocalStatForgeColors.current
    val typography = LocalStatForgeTypography.current
    val shapes = LocalStatForgeShapes.current
    val leadingShape = shapes.connected(index = 0, count = 2)
    val trailingShape = shapes.connected(index = 1, count = 2)
    val leadingInteractionSource = remember { MutableInteractionSource() }
    val trailingInteractionSource = remember { MutableInteractionSource() }
    SplitButtonLayout(
        leadingButton = {
            SplitButtonDefaults.LeadingButton(
                onClick = onLeadingClick,
                modifier = Modifier.statForgeFocusIndicator(
                    interactionSource = leadingInteractionSource,
                    shape = leadingShape,
                    enabled = enabled,
                ),
                enabled = enabled,
                shapes = SplitButtonShapes(leadingShape, leadingShape, null),
                interactionSource = leadingInteractionSource,
                colors = splitButtonLeadingColors(resolvedColors),
                contentPadding = PaddingValues(
                    horizontal = LocalStatForgeSpacing.current.md,
                    vertical = LocalStatForgeSpacing.current.sm,
                ),
            ) {
                Text(leadingLabel, style = typography.label, softWrap = true)
            }
        },
        trailingButton = {
            SplitButtonDefaults.TrailingButton(
                onClick = onTrailingClick,
                modifier = Modifier.statForgeFocusIndicator(
                    interactionSource = trailingInteractionSource,
                    shape = trailingShape,
                    enabled = enabled,
                ),
                enabled = enabled,
                shapes = SplitButtonShapes(trailingShape, trailingShape, null),
                interactionSource = trailingInteractionSource,
                colors = splitButtonTrailingColors(resolvedColors),
                elevation = null,
                border = splitButtonBorder(resolvedColors, enabled),
                contentPadding = PaddingValues(
                    horizontal = LocalStatForgeSpacing.current.md,
                    vertical = LocalStatForgeSpacing.current.sm,
                ),
            ) {
                Text(trailingLabel, style = typography.label, softWrap = true)
            }
        },
        modifier = modifier.minimumInteractiveComponentSize(),
        spacing = LocalStatForgeSpacing.current.xs,
    )
}

/**
 * Uses selected state, a leading vector indicator, tokens, and effective touch bounds together.
 * The visual selected state cannot be represented by color alone.
 */
@Composable
fun StatForgeFilterChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val colors = LocalStatForgeColors.current
    val scheme = colors.colorScheme
    val ext = colors.extensions
    val typography = LocalStatForgeTypography.current
    val shape = LocalStatForgeShapes.current.small
    val interactionSource = remember { MutableInteractionSource() }
    FilterChip(
        selected = selected,
        onClick = onClick,
        label = {
            Text(label, style = typography.labelSmall, softWrap = true, overflow = TextOverflow.Visible)
        },
        modifier = modifier
            .minimumInteractiveComponentSize()
            .statForgeFocusIndicator(
                interactionSource = interactionSource,
                shape = shape,
                enabled = enabled,
            ),
        enabled = enabled,
        interactionSource = interactionSource,
        leadingIcon = {
            StatForgeSelectionIndicator(selected = selected)
        },
        shape = shape,
        border = filterChipBorder(colors, enabled, selected),
        colors = FilterChipDefaults.filterChipColors(
            containerColor = scheme.surfaceContainer,
            labelColor = scheme.onSurface,
            iconColor = scheme.onSurfaceVariant,
            disabledContainerColor = ext.disabledContainer,
            disabledLabelColor = ext.disabledContent,
            disabledLeadingIconColor = ext.disabledContent,
            disabledTrailingIconColor = ext.disabledContent,
            selectedContainerColor = scheme.primaryContainer,
            disabledSelectedContainerColor = ext.disabledContainer,
            selectedLabelColor = scheme.onPrimaryContainer,
            selectedLeadingIconColor = scheme.onPrimaryContainer,
            selectedTrailingIconColor = scheme.onPrimaryContainer,
        ),
    )
}

/** An issue is an action with a visible symbol and text, never a color-only severity badge. */
@Composable
fun StatForgeIssueChip(
    label: String,
    symbol: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    isError: Boolean = true,
) {
    val colors = LocalStatForgeColors.current
    val scheme = colors.colorScheme
    val ext = colors.extensions
    val container = if (isError) scheme.errorContainer else ext.warningContainer
    val content = if (isError) scheme.onErrorContainer else ext.onWarningContainer
    val shape = LocalStatForgeShapes.current.small
    val interactionSource = remember { MutableInteractionSource() }
    AssistChip(
        onClick = onClick,
        label = { Text(label, style = LocalStatForgeTypography.current.labelSmall, softWrap = true) },
        modifier = modifier
            .minimumInteractiveComponentSize()
            .statForgeFocusIndicator(
                interactionSource = interactionSource,
                shape = shape,
                enabled = enabled,
            ),
        enabled = enabled,
        interactionSource = interactionSource,
        leadingIcon = { Text(symbol, style = LocalStatForgeTypography.current.labelSmall) },
        shape = shape,
        border = assistChipBorder(colors, enabled),
        colors = AssistChipDefaults.assistChipColors(
            containerColor = container,
            labelColor = content,
            leadingIconContentColor = content,
            trailingIconContentColor = content,
            disabledContainerColor = ext.disabledContainer,
            disabledLabelColor = ext.disabledContent,
            disabledLeadingIconContentColor = ext.disabledContent,
            disabledTrailingIconContentColor = ext.disabledContent,
        ),
    )
}
