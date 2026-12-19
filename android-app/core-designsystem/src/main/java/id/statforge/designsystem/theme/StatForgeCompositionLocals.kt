package id.statforge.designsystem.theme

import androidx.compose.runtime.staticCompositionLocalOf

private fun missingTheme(): Nothing = error("StatForgeTheme must provide this design-system role")

/** Exposes fallback status so the UI can explain an unhonored preference instead of hiding it. */
val LocalStatForgeColorResolution = staticCompositionLocalOf<ColorResolution> { missingTheme() }

/** Supplies one resolved color owner; an absent root fails rather than silently mixing palettes. */
val LocalStatForgeColors = staticCompositionLocalOf<ResolvedColors> { missingTheme() }

/** Keeps statistical chart roles independent from wallpaper-driven chrome personalization. */
val LocalStatForgeChartColors = staticCompositionLocalOf<ChartColorTokens> { missingTheme() }

/** Supplies semantic type roles, including the numeric styles that declare `tnum`. */
val LocalStatForgeTypography = staticCompositionLocalOf<StatForgeTypography> { missingTheme() }

/** Supplies StatForge shape tokens for custom surfaces instead of global Material replacements. */
val LocalStatForgeShapes = staticCompositionLocalOf<StatForgeShapes> { missingTheme() }

/** Supplies motion aliases that are resolved against the current reduced-motion value. */
val LocalStatForgeMotion = staticCompositionLocalOf<StatForgeMotion> { missingTheme() }

/**
 * Exposes the reduced-motion choice. The false fallback is not runtime evidence; product
 * compositions must provide the observed system/in-app value through `StatForgeTheme`.
 */
val LocalStatForgeReducedMotion = staticCompositionLocalOf<Boolean> { false }

/** Supplies stateless spacing defaults; interactive modifiers still enforce effective bounds. */
val LocalStatForgeSpacing = staticCompositionLocalOf<StatForgeSpacing> { StatForgeSpacing }
