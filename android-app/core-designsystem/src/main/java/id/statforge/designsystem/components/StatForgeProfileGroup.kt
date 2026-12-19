package id.statforge.designsystem.components

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.ButtonGroup
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography

/** Stable profile IDs are contract data; list position is never used as selection state. */
data class StatForgeProfileOption(
    val id: String,
    val label: String,
    val labelResource: Int? = null,
) {
    init {
        require(id.isNotBlank()) { "Profile ID must not be blank" }
        require(label.isNotBlank()) { "Profile label must not be blank" }
    }

    companion object {
        val Default: List<StatForgeProfileOption> = listOf(
            StatForgeProfileOption("spss", "SPSS", R.string.statforge_profile_spss),
            StatForgeProfileOption("stata", "Stata", R.string.statforge_profile_stata),
            StatForgeProfileOption("eviews", "EViews", R.string.statforge_profile_eviews),
            StatForgeProfileOption("smartpls", "SmartPLS", R.string.statforge_profile_smartpls),
            StatForgeProfileOption("neutral", "Neutral", R.string.statforge_profile_neutral),
        )
    }
}

/**
 * Custom items preserve wrapping labels, radio semantics, stable IDs, and real overflow actions.
 * The root reduced MotionScheme also governs Material's internal group animations.
 */
@Composable
fun StatForgeProfileGroup(
    selectedId: String,
    onSelected: (String) -> Unit,
    modifier: Modifier = Modifier,
    options: List<StatForgeProfileOption> = StatForgeProfileOption.Default,
    overflowLabel: String? = null,
    pillPreferred: Boolean = false,
) {
    val resolvedOverflowLabel = overflowLabel ?: stringResource(R.string.statforge_more_profiles)
    require(options.isNotEmpty()) { "At least one profile option is required" }
    require(options.map { it.id }.distinct().size == options.size) { "Profile IDs must be unique" }
    require(options.any { it.id == selectedId }) { "selectedId must identify a supplied option" }
    val colors = LocalStatForgeColors.current.colorScheme
    val shapes = LocalStatForgeShapes.current
    ButtonGroup(
        overflowIndicator = { menuState ->
            StatForgeButton(
                label = resolvedOverflowLabel,
                onClick = { menuState.show() },
                modifier = Modifier.testTag("profile-overflow"),
                tone = StatForgeButtonTone.TEXT,
            )
        },
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(LocalStatForgeSpacing.current.xs),
    ) {
        // Intrinsic, unweighted widths are required for ButtonGroup's overflow measurement.
        options.forEachIndexed { index, option ->
            val selected = option.id == selectedId
            customItem(
                buttonGroupContent = {
                    ProfileChoice(
                        id = option.id,
                        label = profileLabel(option, selected),
                        selected = selected,
                        onClick = { onSelected(option.id) },
                        shape = shapes.connected(
                            index = index,
                            count = options.size,
                            pillPreferred = pillPreferred,
                        ),
                    )
                },
                menuContent = { menuState ->
                    val interactionSource = remember { MutableInteractionSource() }
                    DropdownMenuItem(
                        modifier = Modifier
                            .testTag("profile-menu-${option.id}")
                            .statForgeFocusIndicator(
                                interactionSource = interactionSource,
                                shape = LocalStatForgeShapes.current.square,
                            ),
                        interactionSource = interactionSource,
                        text = {
                            Text(
                                profileLabel(option, selected),
                                style = LocalStatForgeTypography.current.label,
                                softWrap = true,
                            )
                        },
                        leadingIcon = { StatForgeSelectionIndicator(selected = selected) },
                        onClick = {
                            onSelected(option.id)
                            menuState.dismiss()
                        },
                    )
                },
            )
        }
    }
}

@Composable
private fun profileLabel(option: StatForgeProfileOption, selected: Boolean): String {
    val label = option.labelResource?.let { stringResource(it) } ?: option.label
    return if (selected) stringResource(R.string.statforge_selected_label, label) else label
}

@Composable
private fun ProfileChoice(
    id: String,
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    shape: Shape,
) {
    val colors = LocalStatForgeColors.current.colorScheme
    val typography = LocalStatForgeTypography.current
    val interactionSource = remember { MutableInteractionSource() }
    Row(
        modifier = Modifier
            .minimumInteractiveComponentSize()
            .clip(shape)
            .background(if (selected) colors.primaryContainer else colors.surfaceContainer)
            .selectable(
                selected = selected,
                onClick = onClick,
                role = Role.RadioButton,
                interactionSource = interactionSource,
            )
            .statForgeFocusIndicator(
                interactionSource = interactionSource,
                shape = shape,
            )
            .testTag("profile-item-$id")
            .padding(
                horizontal = LocalStatForgeSpacing.current.sm,
                vertical = LocalStatForgeSpacing.current.xs,
            ),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = label,
            style = typography.labelSmall,
            color = if (selected) colors.onPrimaryContainer else colors.onSurface,
            softWrap = true,
        )
    }
}
