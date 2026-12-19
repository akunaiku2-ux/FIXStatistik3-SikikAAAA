package id.statforge.designsystem.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.ButtonGroup
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography

/** Stable profile IDs are contract data; list position is never used as selection state. */
data class StatForgeProfileOption(val id: String, val label: String) {
    init {
        require(id.isNotBlank()) { "Profile ID must not be blank" }
        require(label.isNotBlank()) { "Profile label must not be blank" }
    }

    companion object {
        val Default: List<StatForgeProfileOption> = listOf(
            StatForgeProfileOption("spss", "SPSS"),
            StatForgeProfileOption("stata", "Stata"),
            StatForgeProfileOption("eviews", "EViews"),
            StatForgeProfileOption("smartpls", "SmartPLS"),
            StatForgeProfileOption("neutral", "Neutral"),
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
    overflowLabel: String = "More profiles",
    pillPreferred: Boolean = false,
) {
    require(options.isNotEmpty()) { "At least one profile option is required" }
    require(options.map { it.id }.distinct().size == options.size) { "Profile IDs must be unique" }
    require(options.any { it.id == selectedId }) { "selectedId must identify a supplied option" }
    val colors = LocalStatForgeColors.current.colorScheme
    val shapes = LocalStatForgeShapes.current
    ButtonGroup(
        overflowIndicator = { menuState ->
            StatForgeButton(
                label = overflowLabel,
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
                        label = option.label,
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
                    DropdownMenuItem(
                        modifier = Modifier.testTag("profile-menu-${option.id}"),
                        text = {
                            Text(
                                if (selected) "Selected · ${option.label}" else option.label,
                                style = LocalStatForgeTypography.current.label,
                                softWrap = true,
                            )
                        },
                        leadingIcon = { Text(if (selected) "✓" else "○") },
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
private fun ProfileChoice(
    id: String,
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    shape: Shape,
) {
    val colors = LocalStatForgeColors.current.colorScheme
    val typography = LocalStatForgeTypography.current
    Row(
        modifier = Modifier
            .testTag("profile-item-$id")
            .minimumInteractiveComponentSize()
            .clip(shape)
            .background(if (selected) colors.primaryContainer else colors.surfaceContainer)
            .selectable(
                selected = selected,
                onClick = onClick,
                role = Role.RadioButton,
            )
            .padding(
                horizontal = LocalStatForgeSpacing.current.sm,
                vertical = LocalStatForgeSpacing.current.xs,
            ),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = if (selected) "Selected · $label" else label,
            style = typography.labelSmall,
            color = if (selected) colors.onPrimaryContainer else colors.onSurface,
            softWrap = true,
        )
    }
}
