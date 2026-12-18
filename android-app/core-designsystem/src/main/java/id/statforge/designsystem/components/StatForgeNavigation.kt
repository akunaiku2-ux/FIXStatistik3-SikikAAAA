package id.statforge.designsystem.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FloatingToolbarColors
import androidx.compose.material3.HorizontalFloatingToolbar
import androidx.compose.material3.Text
import androidx.compose.material3.VerticalFloatingToolbar
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography

/** Destination identity is stable across rail, pill, overflow, and deep-link presentations. */
data class StatForgeDestination(val id: String, val label: String) {
    init {
        require(id.isNotBlank()) { "Destination ID must not be blank" }
        require(label.isNotBlank()) { "Destination label must not be blank" }
    }

    companion object {
        val Default: List<StatForgeDestination> = listOf(
            StatForgeDestination("data-studio", "Data Studio"),
            StatForgeDestination("analyze-console", "Analyze Console"),
            StatForgeDestination("model-canvas", "Model Canvas"),
            StatForgeDestination("output-studio", "Output Studio"),
        )
    }
}

@Composable
fun StatForgeHorizontalNavigation(
    selectedId: String,
    onNavigate: (String) -> Unit,
    modifier: Modifier = Modifier,
    destinations: List<StatForgeDestination> = StatForgeDestination.Default,
    overflowLabel: String = "More destinations",
) {
    validateDestinations(destinations, selectedId)
    HorizontalFloatingToolbar(
        expanded = true,
        modifier = modifier,
        colors = navigationToolbarColors(),
        contentPadding = PaddingValues(LocalStatForgeSpacing.current.sm),
        shape = LocalStatForgeShapes.current.pill,
    ) {
        destinations.forEach { destination ->
            NavigationItem(
                destination = destination,
                selected = destination.id == selectedId,
                onClick = { onNavigate(destination.id) },
            )
        }
        NavigationOverflow(
            destinations = destinations,
            selectedId = selectedId,
            onNavigate = onNavigate,
            label = overflowLabel,
        )
    }
}

@Composable
fun StatForgeVerticalNavigation(
    selectedId: String,
    onNavigate: (String) -> Unit,
    modifier: Modifier = Modifier,
    destinations: List<StatForgeDestination> = StatForgeDestination.Default,
    overflowLabel: String = "More destinations",
) {
    validateDestinations(destinations, selectedId)
    VerticalFloatingToolbar(
        expanded = true,
        modifier = modifier,
        colors = navigationToolbarColors(),
        contentPadding = PaddingValues(LocalStatForgeSpacing.current.sm),
        shape = LocalStatForgeShapes.current.pill,
    ) {
        destinations.forEach { destination ->
            NavigationItem(
                destination = destination,
                selected = destination.id == selectedId,
                onClick = { onNavigate(destination.id) },
            )
        }
        NavigationOverflow(
            destinations = destinations,
            selectedId = selectedId,
            onNavigate = onNavigate,
            label = overflowLabel,
        )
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

@Composable
private fun NavigationItem(
    destination: StatForgeDestination,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val colors = LocalStatForgeColors.current.colorScheme
    Row(
        modifier = Modifier
            .minimumInteractiveComponentSize()
            .clip(LocalStatForgeShapes.current.pill)
            .background(if (selected) colors.primaryContainer else colors.surfaceContainer)
            .selectable(selected = selected, onClick = onClick, role = Role.Tab)
            .padding(
                horizontal = LocalStatForgeSpacing.current.sm,
                vertical = LocalStatForgeSpacing.current.xs,
            ),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = if (selected) "Selected · ${destination.label}" else destination.label,
            style = LocalStatForgeTypography.current.labelSmall,
            color = if (selected) colors.onPrimaryContainer else colors.onSurface,
            softWrap = true,
        )
    }
}

@Composable
private fun NavigationOverflow(
    destinations: List<StatForgeDestination>,
    selectedId: String,
    onNavigate: (String) -> Unit,
    label: String,
) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        StatForgeButton(
            label = label,
            onClick = { expanded = true },
            tone = StatForgeButtonTone.TEXT,
        )
        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
        ) {
            destinations.forEach { destination ->
                val selected = destination.id == selectedId
                DropdownMenuItem(
                    text = {
                        Text(
                            if (selected) "Selected · ${destination.label}" else destination.label,
                            softWrap = true,
                        )
                    },
                    leadingIcon = { Text(if (selected) "✓" else "○") },
                    onClick = {
                        onNavigate(destination.id)
                        expanded = false
                    },
                )
            }
        }
    }
}

fun validateDestinations(destinations: List<StatForgeDestination>, selectedId: String) {
    require(destinations.isNotEmpty()) { "At least one destination is required" }
    require(destinations.map { it.id }.distinct().size == destinations.size) {
        "Destination IDs must be unique"
    }
    require(destinations.any { it.id == selectedId }) { "selectedId must identify a destination" }
}
