package id.statforge.designsystem.components

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.AppBarColumn
import androidx.compose.material3.AppBarMenuState
import androidx.compose.material3.AppBarRow
import androidx.compose.material3.AppBarScope
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FloatingToolbarColors
import androidx.compose.material3.HorizontalFloatingToolbar
import androidx.compose.material3.Text
import androidx.compose.material3.VerticalFloatingToolbar
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography

/** Destination identity is stable across rail, pill, overflow, and deep-link presentations. */
data class StatForgeDestination(
    val id: String,
    val label: String,
    val labelResource: Int? = null,
) {
    init {
        require(id.isNotBlank()) { "Destination ID must not be blank" }
        require(label.isNotBlank()) { "Destination label must not be blank" }
    }

    companion object {
        val Default: List<StatForgeDestination> = listOf(
            StatForgeDestination(
                "data-studio",
                "Data Studio",
                R.string.statforge_destination_data_studio,
            ),
            StatForgeDestination(
                "analyze-console",
                "Analyze Console",
                R.string.statforge_destination_analyze_console,
            ),
            StatForgeDestination(
                "model-canvas",
                "Model Canvas",
                R.string.statforge_destination_model_canvas,
            ),
            StatForgeDestination(
                "output-studio",
                "Output Studio",
                R.string.statforge_destination_output_studio,
            ),
        )
    }
}

/** Compact navigation whose measured overflow keeps every destination reachable. */
@Composable
fun StatForgeHorizontalNavigation(
    selectedId: String,
    onNavigate: (String) -> Unit,
    modifier: Modifier = Modifier,
    destinations: List<StatForgeDestination> = StatForgeDestination.Default,
    overflowLabel: String? = null,
) {
    val resolvedOverflowLabel = overflowLabel ?: stringResource(R.string.statforge_more_destinations)
    validateDestinations(destinations, selectedId)
    HorizontalFloatingToolbar(
        expanded = true,
        modifier = modifier,
        colors = navigationToolbarColors(),
        contentPadding = PaddingValues(LocalStatForgeSpacing.current.sm),
        shape = LocalStatForgeShapes.current.pill,
    ) {
        AppBarRow(
            overflowIndicator = { menuState ->
                NavigationOverflow(
                    menuState = menuState,
                    label = resolvedOverflowLabel,
                    testTag = "horizontal-navigation-overflow",
                )
            },
        ) {
            addDestinationItems(
                destinations = destinations,
                selectedId = selectedId,
                onNavigate = onNavigate,
            )
        }
    }
}

/** Vertical navigation uses height constraints independently from horizontal width decisions. */
@Composable
fun StatForgeVerticalNavigation(
    selectedId: String,
    onNavigate: (String) -> Unit,
    modifier: Modifier = Modifier,
    destinations: List<StatForgeDestination> = StatForgeDestination.Default,
    overflowLabel: String? = null,
) {
    val resolvedOverflowLabel = overflowLabel ?: stringResource(R.string.statforge_more_destinations)
    validateDestinations(destinations, selectedId)
    VerticalFloatingToolbar(
        expanded = true,
        modifier = modifier,
        colors = navigationToolbarColors(),
        contentPadding = PaddingValues(LocalStatForgeSpacing.current.sm),
        shape = LocalStatForgeShapes.current.pill,
    ) {
        AppBarColumn(
            overflowIndicator = { menuState ->
                NavigationOverflow(
                    menuState = menuState,
                    label = resolvedOverflowLabel,
                    testTag = "vertical-navigation-overflow",
                )
            },
        ) {
            addDestinationItems(
                destinations = destinations,
                selectedId = selectedId,
                onNavigate = onNavigate,
            )
        }
    }
}

@Composable
private fun navigationToolbarColors(): FloatingToolbarColors {
    val colors = LocalStatForgeColors.current.colorScheme
    return FloatingToolbarColors(
        toolbarContainerColor = colors.surfaceContainerHigh,
        toolbarContentColor = colors.onSurface,
        fabContainerColor = colors.primaryContainer,
        fabContentColor = colors.onPrimaryContainer,
    )
}

/** Both orientations share destination IDs and callbacks; only their measured layout differs. */
private fun AppBarScope.addDestinationItems(
    destinations: List<StatForgeDestination>,
    selectedId: String,
    onNavigate: (String) -> Unit,
) {
    destinations.forEach { destination ->
        val selected = destination.id == selectedId
        customItem(
            appbarContent = {
                NavigationItem(
                    destination = destination,
                    selected = selected,
                    onClick = { onNavigate(destination.id) },
                )
            },
            menuContent = { menuState ->
                val interactionSource = remember { MutableInteractionSource() }
                DropdownMenuItem(
                    modifier = Modifier
                        .testTag("destination-menu-${destination.id}")
                        .statForgeFocusIndicator(
                            interactionSource = interactionSource,
                            shape = LocalStatForgeShapes.current.square,
                        ),
                    interactionSource = interactionSource,
                    text = {
                        Text(
                            text = navigationLabel(destination, selected),
                            style = LocalStatForgeTypography.current.labelSmall,
                            softWrap = true,
                        )
                    },
                    leadingIcon = { StatForgeSelectionIndicator(selected = selected) },
                    onClick = {
                        onNavigate(destination.id)
                        menuState.dismiss()
                    },
                )
            },
        )
    }
}

@Composable
private fun NavigationItem(
    destination: StatForgeDestination,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val colors = LocalStatForgeColors.current.colorScheme
    val shape = LocalStatForgeShapes.current.pill
    val interactionSource = remember { MutableInteractionSource() }
    Row(
        modifier = Modifier
            .minimumInteractiveComponentSize()
            .clip(shape)
            .background(if (selected) colors.primaryContainer else colors.surfaceContainer)
            .selectable(
                selected = selected,
                onClick = onClick,
                role = Role.Tab,
                interactionSource = interactionSource,
            )
            .statForgeFocusIndicator(
                interactionSource = interactionSource,
                shape = shape,
            )
            .testTag("destination-item-${destination.id}")
            .padding(
                horizontal = LocalStatForgeSpacing.current.sm,
                vertical = LocalStatForgeSpacing.current.xs,
            ),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = navigationLabel(destination, selected),
            style = LocalStatForgeTypography.current.labelSmall,
            color = if (selected) colors.onPrimaryContainer else colors.onSurface,
            softWrap = true,
        )
    }
}

@Composable
private fun NavigationOverflow(menuState: AppBarMenuState, label: String, testTag: String) {
    StatForgeButton(
        label = label,
        onClick = { menuState.show() },
        modifier = Modifier.testTag(testTag),
        tone = StatForgeButtonTone.TEXT,
    )
}

@Composable
private fun navigationLabel(destination: StatForgeDestination, selected: Boolean): String {
    val label = destination.labelResource?.let { stringResource(it) } ?: destination.label
    return if (selected) stringResource(R.string.statforge_selected_label, label) else label
}

/** Validates the single supplied destination state before any orientation renders it. */
fun validateDestinations(destinations: List<StatForgeDestination>, selectedId: String) {
    require(destinations.isNotEmpty()) { "At least one destination is required" }
    require(destinations.map { it.id }.distinct().size == destinations.size) {
        "Destination IDs must be unique"
    }
    require(destinations.any { it.id == selectedId }) { "selectedId must identify a destination" }
}
