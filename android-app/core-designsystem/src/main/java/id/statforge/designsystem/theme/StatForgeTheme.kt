package id.statforge.designsystem.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider

/** Injectable root theme used by product code and JVM-call-shape compilation. */
@Composable
fun StatForgeTheme(
    request: ColorRequest,
    dynamicInput: DynamicColorInput,
    typography: StatForgeTypography = StatForgeTypography.Default,
    shapes: StatForgeShapes = StatForgeShapes.Default,
    motion: StatForgeMotion = StatForgeMotion.Default,
    reducedMotion: Boolean = false,
    content: @Composable () -> Unit,
) {
    val resolution = DynamicColorResolver.resolve(request, dynamicInput)
    CompositionLocalProvider(
        LocalStatForgeColorResolution provides resolution,
        LocalStatForgeColors provides resolution.colors,
        LocalStatForgeChartColors provides resolution.chartColors,
        LocalStatForgeTypography provides typography,
        LocalStatForgeShapes provides shapes,
        LocalStatForgeMotion provides motion,
        LocalStatForgeReducedMotion provides reducedMotion,
        LocalStatForgeSpacing provides StatForgeSpacing,
    ) {
        MaterialExpressiveTheme(
            colorScheme = resolution.colors.colorScheme,
            motionScheme = motion.material(reducedMotion),
            shapes = shapes.material,
            typography = typography.material,
            content = content,
        )
    }
}

/** Android root with injectable token owners and platform dynamic lookup at the outer boundary. */
@Composable
fun StatForgeTheme(
    request: ColorRequest,
    typography: StatForgeTypography = StatForgeTypography.Default,
    shapes: StatForgeShapes = StatForgeShapes.Default,
    motion: StatForgeMotion = StatForgeMotion.Default,
    motionPreference: StatForgeMotionPreference = StatForgeMotionPreference.SYSTEM,
    reducedMotion: Boolean? = null,
    content: @Composable () -> Unit,
) {
    val resolvedReducedMotion = reducedMotion ?: motionPreference.isReduced(rememberSystemReducedMotion())
    StatForgeTheme(
        request = request,
        dynamicInput = platformDynamicColorInput(request),
        typography = typography,
        shapes = shapes,
        motion = motion,
        reducedMotion = resolvedReducedMotion,
        content = content,
    )
}

/** Convenience root; only this outer shell may read the system dark-theme state. */
@Composable
fun StatForgeTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    amoled: Boolean = false,
    dynamicColor: Boolean = false,
    highContrast: Boolean = false,
    motionPreference: StatForgeMotionPreference = StatForgeMotionPreference.SYSTEM,
    reducedMotion: Boolean? = null,
    content: @Composable () -> Unit,
) {
    StatForgeTheme(
        request = ColorRequest(
            darkTheme = darkTheme,
            amoled = amoled,
            dynamicColor = dynamicColor,
            highContrast = highContrast,
        ),
        motionPreference = motionPreference,
        reducedMotion = reducedMotion,
        content = content,
    )
}

/** Keeps the complete chart subtree on the root resolver's explicit Academic chart roles. */
@Composable
fun StatForgeChartTheme(content: @Composable () -> Unit) {
    val resolution = LocalStatForgeColorResolution.current
    CompositionLocalProvider(
        LocalStatForgeChartColors provides resolution.chartColors,
        content = content,
    )
}
