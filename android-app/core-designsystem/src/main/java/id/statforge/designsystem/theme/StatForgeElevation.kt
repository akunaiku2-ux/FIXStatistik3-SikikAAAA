package id.statforge.designsystem.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Custom StatForge surfaces only; Material component defaults are not globally overridden. */
enum class StatForgeElevationLevel(val elevation: Dp) {
    Level0(0.dp),
    Level1(1.dp),
    Level2(3.dp),
    Level3(6.dp),
    Level4(12.dp),
}

/** Maps only custom StatForge surfaces to tonal containers; Material defaults remain untouched. */
fun StatForgeElevationLevel.containerColor(colors: ResolvedColors): Color {
    val scheme = colors.colorScheme
    return when (this) {
        StatForgeElevationLevel.Level0 -> scheme.surface
        StatForgeElevationLevel.Level1 -> scheme.surfaceContainerLow
        StatForgeElevationLevel.Level2 -> scheme.surfaceContainer
        StatForgeElevationLevel.Level3 -> scheme.surfaceContainerHigh
        StatForgeElevationLevel.Level4 -> scheme.surfaceContainerHighest
    }
}
