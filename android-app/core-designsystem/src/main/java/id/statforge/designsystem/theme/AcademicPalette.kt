package id.statforge.designsystem.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color

private data class AccentColors(
    val primary: Color,
    val onPrimary: Color,
    val primaryContainer: Color,
    val onPrimaryContainer: Color,
    val secondary: Color,
    val onSecondary: Color,
    val secondaryContainer: Color,
    val onSecondaryContainer: Color,
    val tertiary: Color,
    val onTertiary: Color,
    val tertiaryContainer: Color,
    val onTertiaryContainer: Color,
    val error: Color,
    val onError: Color,
    val errorContainer: Color,
    val onErrorContainer: Color,
    val success: Color,
    val onSuccess: Color,
    val successContainer: Color,
    val onSuccessContainer: Color,
    val warning: Color,
    val onWarning: Color,
    val warningContainer: Color,
    val onWarningContainer: Color,
    val series: List<Color>,
)

private data class NeutralColors(
    val background: Color,
    val onBackground: Color,
    val surface: Color,
    val onSurface: Color,
    val surfaceVariant: Color,
    val onSurfaceVariant: Color,
    val surfaceContainerLowest: Color,
    val surfaceContainerLow: Color,
    val surfaceContainer: Color,
    val surfaceContainerHigh: Color,
    val surfaceContainerHighest: Color,
    val inverseSurface: Color,
    val inverseOnSurface: Color,
    val outline: Color,
    val outlineVariant: Color,
    val missing: Color,
    val missingContainer: Color,
    val onMissingContainer: Color,
    val disabledContent: Color,
    val disabledContainer: Color,
    val focusInner: Color,
    val focusOuter: Color,
)

private val LightAccents = AccentColors(
    primary = color(0x00596B),
    onPrimary = color(0xFFFFFF),
    primaryContainer = color(0xC7E8EE),
    onPrimaryContainer = color(0x00333D),
    secondary = color(0x4B5563),
    onSecondary = color(0xFFFFFF),
    secondaryContainer = color(0xE2E4E9),
    onSecondaryContainer = color(0x2E3238),
    tertiary = color(0x7A5300),
    onTertiary = color(0xFFFFFF),
    tertiaryContainer = color(0xFFE0A3),
    onTertiaryContainer = color(0x3E2A00),
    error = color(0xA32A32),
    onError = color(0xFFFFFF),
    errorContainer = color(0xFFDAD6),
    onErrorContainer = color(0x410007),
    success = color(0x256B45),
    onSuccess = color(0xFFFFFF),
    successContainer = color(0xD5F0DF),
    onSuccessContainer = color(0x123B26),
    warning = color(0x7A5300),
    onWarning = color(0xFFFFFF),
    warningContainer = color(0xFFE0A3),
    onWarningContainer = color(0x3E2A00),
    series = listOf(
        color(0x00596B), color(0x4B4E9B), color(0x7A5300),
        color(0x8A3B67), color(0x2F6B3A), color(0x55616D),
    ),
)

private val DarkAccents = AccentColors(
    primary = color(0x7CD5E5),
    onPrimary = color(0x00363F),
    primaryContainer = color(0x00505F),
    onPrimaryContainer = color(0xC7E8EE),
    secondary = color(0xC5CBD4),
    onSecondary = color(0x2B3138),
    secondaryContainer = color(0x424A53),
    onSecondaryContainer = color(0xE1E6EE),
    tertiary = color(0xF2C66D),
    onTertiary = color(0x3E2A00),
    tertiaryContainer = color(0x5C4308),
    onTertiaryContainer = color(0xFFE0A3),
    error = color(0xFFB4AB),
    onError = color(0x690005),
    errorContainer = color(0x8C1D25),
    onErrorContainer = color(0xFFDAD6),
    success = color(0x9BD6A5),
    onSuccess = color(0x123B26),
    successContainer = color(0x214F32),
    onSuccessContainer = color(0xD5F0DF),
    warning = color(0xF2C66D),
    onWarning = color(0x3E2A00),
    warningContainer = color(0x5C4308),
    onWarningContainer = color(0xFFE0A3),
    series = listOf(
        color(0x7CD5E5), color(0xC3C5FF), color(0xF2C66D),
        color(0xFFB1D4), color(0x9BD6A5), color(0xBECBD6),
    ),
)

private val LightNeutrals = NeutralColors(
    background = color(0xF6F8F9),
    onBackground = color(0x191C1E),
    surface = color(0xF6F8F9),
    onSurface = color(0x191C1E),
    surfaceVariant = color(0xDDE3E6),
    onSurfaceVariant = color(0x3F4A4E),
    surfaceContainerLowest = color(0xFFFFFF),
    surfaceContainerLow = color(0xF0F3F5),
    surfaceContainer = color(0xE9EEF0),
    surfaceContainerHigh = color(0xE2E8EB),
    surfaceContainerHighest = color(0xD8E0E4),
    inverseSurface = color(0x2E3133),
    inverseOnSurface = color(0xF0F1F2),
    outline = color(0x5F6E73),
    outlineVariant = color(0x8A999F),
    missing = color(0x5F6E73),
    missingContainer = color(0xE2E8EB),
    onMissingContainer = color(0x3F4A4E),
    disabledContent = color(0x4F5D63),
    disabledContainer = color(0xE2E8EB),
    focusInner = color(0xFFFFFF),
    focusOuter = color(0x00596B),
)

private val DarkNeutrals = NeutralColors(
    background = color(0x101416),
    onBackground = color(0xE2E8EA),
    surface = color(0x101416),
    onSurface = color(0xE2E8EA),
    surfaceVariant = color(0x3D484C),
    onSurfaceVariant = color(0xC4D0D4),
    surfaceContainerLowest = color(0x0A0D0F),
    surfaceContainerLow = color(0x181D20),
    surfaceContainer = color(0x1E2427),
    surfaceContainerHigh = color(0x293135),
    surfaceContainerHighest = color(0x343E42),
    inverseSurface = color(0xE2E8EA),
    inverseOnSurface = color(0x2E3133),
    outline = color(0x93A4AA),
    outlineVariant = color(0x65767C),
    missing = color(0xC4D0D4),
    missingContainer = color(0x293135),
    onMissingContainer = color(0xE2E8EA),
    disabledContent = color(0x9AA8AE),
    disabledContainer = color(0x293135),
    focusInner = color(0x00363F),
    focusOuter = color(0x7CD5E5),
)

private val AmoledNeutrals = NeutralColors(
    background = Color.Black,
    onBackground = color(0xF2F5F6),
    surface = Color.Black,
    onSurface = color(0xF2F5F6),
    surfaceVariant = color(0x101416),
    onSurfaceVariant = color(0xC4D0D4),
    surfaceContainerLowest = Color.Black,
    surfaceContainerLow = color(0x0A0D0F),
    surfaceContainer = color(0x101416),
    surfaceContainerHigh = color(0x181D20),
    surfaceContainerHighest = color(0x293135),
    inverseSurface = color(0xF2F5F6),
    inverseOnSurface = color(0x101416),
    outline = color(0xA7B8BE),
    outlineVariant = color(0x65767C),
    missing = color(0xC4D0D4),
    missingContainer = color(0x181D20),
    onMissingContainer = color(0xF2F5F6),
    disabledContent = color(0x9AA8AE),
    disabledContainer = color(0x181D20),
    focusInner = color(0x00363F),
    focusOuter = color(0x7CD5E5),
)

/** Constant across Light, Dark, and AMOLED; every literal already occurs in the Academic table. */
private object FixedRoles {
    val primaryFixed = color(0xC7E8EE)
    val primaryFixedDim = color(0x7CD5E5)
    val onPrimaryFixed = color(0x00333D)
    val onPrimaryFixedVariant = color(0x00505F)
    val secondaryFixed = color(0xE2E4E9)
    val secondaryFixedDim = color(0xC5CBD4)
    val onSecondaryFixed = color(0x2E3238)
    val onSecondaryFixedVariant = color(0x424A53)
    val tertiaryFixed = color(0xFFE0A3)
    val tertiaryFixedDim = color(0xF2C66D)
    val onTertiaryFixed = color(0x3E2A00)
    val onTertiaryFixedVariant = color(0x5C4308)
}

private fun color(rgb: Int): Color = Color(0xFF000000L or rgb.toLong())

/**
 * The single owner of StatForge's opaque Academic Light, Dark, and AMOLED colors.
 *
 * Material roles not listed in the design-language table use explicit aliases of reviewed
 * StatForge tokens. Fixed roles are constant across modes, as required by Material. No default
 * Material palette is allowed to leak into an Academic fallback.
 */
object AcademicPalette {
    val light: ResolvedColors = resolve(
        accents = LightAccents,
        neutrals = LightNeutrals,
        inversePrimary = DarkAccents.primary,
        darkTheme = false,
    )

    val dark: ResolvedColors = resolve(
        accents = DarkAccents,
        neutrals = DarkNeutrals,
        inversePrimary = LightAccents.primary,
        darkTheme = true,
    )

    val amoled: ResolvedColors = resolve(
        accents = DarkAccents,
        neutrals = AmoledNeutrals,
        inversePrimary = LightAccents.primary,
        darkTheme = true,
    )

    fun forMode(darkTheme: Boolean, amoled: Boolean): ResolvedColors = when {
        darkTheme && amoled -> this.amoled
        darkTheme -> dark
        else -> light
    }

    private fun resolve(
        accents: AccentColors,
        neutrals: NeutralColors,
        inversePrimary: Color,
        darkTheme: Boolean,
    ): ResolvedColors {
        val scheme = ColorScheme(
            primary = accents.primary,
            onPrimary = accents.onPrimary,
            primaryContainer = accents.primaryContainer,
            onPrimaryContainer = accents.onPrimaryContainer,
            inversePrimary = inversePrimary,
            secondary = accents.secondary,
            onSecondary = accents.onSecondary,
            secondaryContainer = accents.secondaryContainer,
            onSecondaryContainer = accents.onSecondaryContainer,
            tertiary = accents.tertiary,
            onTertiary = accents.onTertiary,
            tertiaryContainer = accents.tertiaryContainer,
            onTertiaryContainer = accents.onTertiaryContainer,
            background = neutrals.background,
            onBackground = neutrals.onBackground,
            surface = neutrals.surface,
            onSurface = neutrals.onSurface,
            surfaceVariant = neutrals.surfaceVariant,
            onSurfaceVariant = neutrals.onSurfaceVariant,
            surfaceTint = accents.primary,
            inverseSurface = neutrals.inverseSurface,
            inverseOnSurface = neutrals.inverseOnSurface,
            error = accents.error,
            onError = accents.onError,
            errorContainer = accents.errorContainer,
            onErrorContainer = accents.onErrorContainer,
            outline = neutrals.outline,
            outlineVariant = neutrals.outlineVariant,
            scrim = Color.Black,
            surfaceBright = if (darkTheme) neutrals.surfaceContainerHighest else neutrals.surfaceContainerLowest,
            surfaceDim = if (darkTheme) neutrals.surfaceContainerLowest else neutrals.surfaceContainerHighest,
            surfaceContainer = neutrals.surfaceContainer,
            surfaceContainerHigh = neutrals.surfaceContainerHigh,
            surfaceContainerHighest = neutrals.surfaceContainerHighest,
            surfaceContainerLow = neutrals.surfaceContainerLow,
            surfaceContainerLowest = neutrals.surfaceContainerLowest,
            primaryFixed = FixedRoles.primaryFixed,
            primaryFixedDim = FixedRoles.primaryFixedDim,
            onPrimaryFixed = FixedRoles.onPrimaryFixed,
            onPrimaryFixedVariant = FixedRoles.onPrimaryFixedVariant,
            secondaryFixed = FixedRoles.secondaryFixed,
            secondaryFixedDim = FixedRoles.secondaryFixedDim,
            onSecondaryFixed = FixedRoles.onSecondaryFixed,
            onSecondaryFixedVariant = FixedRoles.onSecondaryFixedVariant,
            tertiaryFixed = FixedRoles.tertiaryFixed,
            tertiaryFixedDim = FixedRoles.tertiaryFixedDim,
            onTertiaryFixed = FixedRoles.onTertiaryFixed,
            onTertiaryFixedVariant = FixedRoles.onTertiaryFixedVariant,
        )
        val extensions = StatForgeColorTokens(
            success = accents.success,
            onSuccess = accents.onSuccess,
            successContainer = accents.successContainer,
            onSuccessContainer = accents.onSuccessContainer,
            warning = accents.warning,
            onWarning = accents.onWarning,
            warningContainer = accents.warningContainer,
            onWarningContainer = accents.onWarningContainer,
            missing = neutrals.missing,
            missingContainer = neutrals.missingContainer,
            onMissingContainer = neutrals.onMissingContainer,
            disabledContent = neutrals.disabledContent,
            disabledContainer = neutrals.disabledContainer,
            chartBackground = neutrals.background,
            chartAxis = neutrals.outline,
            focusInner = neutrals.focusInner,
            focusOuter = neutrals.focusOuter,
            shadow = Color.Black,
            series = accents.series,
        )
        return ResolvedColors(scheme, extensions)
    }
}
