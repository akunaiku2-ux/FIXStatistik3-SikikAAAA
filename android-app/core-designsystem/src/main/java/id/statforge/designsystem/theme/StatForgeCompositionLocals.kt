package id.statforge.designsystem.theme

import androidx.compose.runtime.staticCompositionLocalOf

private fun missingTheme(): Nothing = error("StatForgeTheme must provide this design-system role")

val LocalStatForgeColorResolution = staticCompositionLocalOf<ColorResolution> { missingTheme() }
val LocalStatForgeColors = staticCompositionLocalOf<ResolvedColors> { missingTheme() }
val LocalStatForgeChartColors = staticCompositionLocalOf<ChartColorTokens> { missingTheme() }
val LocalStatForgeTypography = staticCompositionLocalOf<StatForgeTypography> { missingTheme() }
val LocalStatForgeShapes = staticCompositionLocalOf<StatForgeShapes> { missingTheme() }
val LocalStatForgeMotion = staticCompositionLocalOf<StatForgeMotion> { missingTheme() }
val LocalStatForgeReducedMotion = staticCompositionLocalOf<Boolean> { false }
val LocalStatForgeSpacing = staticCompositionLocalOf<StatForgeSpacing> { StatForgeSpacing }
