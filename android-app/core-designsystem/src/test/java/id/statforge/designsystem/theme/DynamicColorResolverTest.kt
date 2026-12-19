package id.statforge.designsystem.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class DynamicColorResolverTest {
    @Test
    fun academicDefaultIgnoresWallpaperAndAmoledIsDarkOnly() {
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(darkTheme = false, amoled = true),
            DynamicColorInput(
                supported = true,
                lightScheme = AcademicPalette.dark.colorScheme,
                darkScheme = AcademicPalette.dark.colorScheme,
            ),
        )
        assertSame(AcademicPalette.light, resolution.colors)
        assertEquals(ResolvedColorSource.ACADEMIC, resolution.source)
        assertEquals(ColorFallbackReason.NONE, resolution.fallbackReason)
        assertTrue(resolution.preferenceHonored)
    }

    @Test
    fun passingDynamicSchemeIsAcceptedWithoutRecoloringAcademicExtensions() {
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(dynamicColor = true),
            DynamicColorInput(supported = true, lightScheme = AcademicPalette.light.colorScheme),
        )
        assertEquals(ResolvedColorSource.DYNAMIC, resolution.source)
        assertSame(AcademicPalette.light.colorScheme, resolution.colors.colorScheme)
        assertSame(AcademicPalette.light.extensions, resolution.colors.extensions)
        assertEquals(ColorFallbackReason.NONE, resolution.fallbackReason)
        assertTrue(resolution.preferenceHonored)
    }

    @Test
    fun unsupportedAndUnavailableDynamicUseCompleteAcademicFallback() {
        val unsupported = DynamicColorResolver.resolve(
            ColorRequest(darkTheme = true, dynamicColor = true),
        )
        assertSame(AcademicPalette.dark, unsupported.colors)
        assertEquals(ColorFallbackReason.DYNAMIC_UNSUPPORTED, unsupported.fallbackReason)
        assertTrue(unsupported.isFallback)
        assertFalse(unsupported.preferenceHonored)

        val unavailable = DynamicColorResolver.resolve(
            ColorRequest(darkTheme = true, dynamicColor = true),
            DynamicColorInput(supported = true, lightScheme = AcademicPalette.light.colorScheme),
        )
        assertSame(AcademicPalette.dark, unavailable.colors)
        assertEquals(ColorFallbackReason.DYNAMIC_UNAVAILABLE, unavailable.fallbackReason)
        assertSame(AcademicPalette.dark.extensions, unavailable.colors.extensions)
    }

    @Test
    fun highContrastRequestNeedsAnActuallyResolvedHighContrastScheme() {
        val request = ColorRequest(dynamicColor = true, highContrast = true)
        val unverified = DynamicColorResolver.resolve(
            request,
            DynamicColorInput(supported = true, lightScheme = AcademicPalette.light.colorScheme),
        )
        assertSame(AcademicPalette.light, unverified.colors)
        assertEquals(ColorFallbackReason.HIGH_CONTRAST_UNAVAILABLE, unverified.fallbackReason)
        assertFalse(unverified.highContrastHonored)

        val verified = DynamicColorResolver.resolve(
            request,
            DynamicColorInput(
                supported = true,
                lightScheme = AcademicPalette.light.colorScheme,
                isHighContrast = true,
            ),
        )
        assertEquals(ResolvedColorSource.DYNAMIC, verified.source)
        assertTrue(verified.highContrastHonored)
        assertSame(AcademicPalette.light.colorScheme, verified.colors.colorScheme)
    }

    @Test
    fun highContrastWithoutDynamicLookupUsesStaticFallbackAndExposesStatus() {
        val resolution = DynamicColorResolver.resolve(ColorRequest(highContrast = true))
        assertSame(AcademicPalette.light, resolution.colors)
        assertEquals(ResolvedColorSource.ACADEMIC_FALLBACK, resolution.source)
        assertEquals(ColorFallbackReason.HIGH_CONTRAST_UNAVAILABLE, resolution.fallbackReason)
        assertFalse(resolution.preferenceHonored)
    }

    @Test
    fun crossFamilyFailureRejectsWholeMixedModeAndRecordsActualPairs() {
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(darkTheme = false, dynamicColor = true),
            DynamicColorInput(supported = true, lightScheme = AcademicPalette.dark.colorScheme),
        )
        assertSame(AcademicPalette.light, resolution.colors)
        assertEquals(ColorFallbackReason.CONTRAST_REJECTED, resolution.fallbackReason)
        assertTrue(resolution.rejectedPairs.any { it.name == "success/surface" })
        assertTrue(resolution.rejectedPairs.any { it.name == "warning/surface" })
        assertTrue(resolution.rejectedPairs.any { it.name == "outline/warningContainer" })
        resolution.rejectedPairs.forEach { pair ->
            assertFalse(pair.passes)
            assertEquals(
                ColorContrast.ratio(pair.foreground, pair.background),
                pair.ratio,
                0.0,
            )
        }
    }

    @Test
    fun componentBoundaryFailureRejectsAnOtherwiseCoherentDynamicScheme() {
        val dynamic = AcademicPalette.light.colorScheme.copy(
            outline = Color.Black,
            errorContainer = Color.Black,
            onErrorContainer = Color.White,
        )
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(dynamicColor = true),
            DynamicColorInput(supported = true, lightScheme = dynamic),
        )

        assertEquals(ColorFallbackReason.CONTRAST_REJECTED, resolution.fallbackReason)
        assertEquals(listOf("outline/errorContainer"), resolution.rejectedPairs.map { it.name })
        assertSame(AcademicPalette.light, resolution.colors)
    }

    @Test
    fun primaryPanelBoundaryFailureRejectsAnOtherwiseCoherentDynamicScheme() {
        val dynamic = AcademicPalette.light.colorScheme.copy(
            outline = Color.Black,
            primaryContainer = Color.Black,
            onPrimaryContainer = Color.White,
        )
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(dynamicColor = true),
            DynamicColorInput(supported = true, lightScheme = dynamic),
        )

        assertEquals(ColorFallbackReason.CONTRAST_REJECTED, resolution.fallbackReason)
        assertEquals(listOf("outline/primaryContainer"), resolution.rejectedPairs.map { it.name })
        assertSame(AcademicPalette.light, resolution.colors)
    }

    @Test
    fun dynamicAmoledAppliesExactNeutralRemapAndKeepsAcademicAmoledExtensions() {
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(darkTheme = true, amoled = true, dynamicColor = true),
            DynamicColorInput(supported = true, darkScheme = AcademicPalette.dark.colorScheme),
        )
        assertEquals(ResolvedColorSource.DYNAMIC, resolution.source)
        assertColorSchemesEqual(AcademicPalette.amoled.colorScheme, resolution.colors.colorScheme)
        assertSame(AcademicPalette.amoled.extensions, resolution.colors.extensions)
        assertEquals(Color.Black, resolution.colors.colorScheme.background)
        assertEquals(Color.Black, resolution.colors.colorScheme.surface)
        assertEquals(Color.Black, resolution.chartColors.background)
        assertEquals(AcademicPalette.amoled.extensions.series, resolution.chartColors.series)
    }

    @Test
    fun amoledRemapPreservesDynamicAccentsAndUpdatesSurfaceTint() {
        val accent = Color(0xFF123456)
        val dynamic = AcademicPalette.dark.colorScheme.copy(
            primary = accent,
            primaryContainer = Color(0xFF234567),
            onPrimary = Color(0xFFFEDCBA),
        )
        val remapped = DynamicColorResolver.remapDynamicAmoled(dynamic)
        assertEquals(accent, remapped.primary)
        assertEquals(dynamic.primaryContainer, remapped.primaryContainer)
        assertEquals(dynamic.onPrimary, remapped.onPrimary)
        assertEquals(dynamic.secondary, remapped.secondary)
        assertEquals(dynamic.tertiary, remapped.tertiary)
        assertEquals(dynamic.error, remapped.error)
        assertEquals(dynamic.inversePrimary, remapped.inversePrimary)
        assertEquals(dynamic.primaryFixed, remapped.primaryFixed)
        assertEquals(accent, remapped.surfaceTint)
        assertEquals(Color.Black, remapped.scrim)
        assertNeutralRemap(remapped)
    }

    @Test
    fun acceptedDynamicChromeDoesNotChangeAcademicChartSubtree() {
        val dynamic = AcademicPalette.dark.colorScheme.copy(surface = Color.Black)
        val resolution = DynamicColorResolver.resolve(
            ColorRequest(darkTheme = true, dynamicColor = true),
            DynamicColorInput(supported = true, darkScheme = dynamic),
        )
        assertEquals(ResolvedColorSource.DYNAMIC, resolution.source)
        assertEquals(Color.Black, resolution.colors.colorScheme.surface)
        assertEquals(AcademicPalette.dark.extensions.chartBackground, resolution.chartColors.background)
        assertEquals(AcademicPalette.dark.colorScheme.onSurface, resolution.chartColors.text)
        assertEquals(AcademicPalette.dark.extensions.series, resolution.chartColors.series)
    }

    private fun assertColorSchemesEqual(expected: ColorScheme, actual: ColorScheme) {
        val expectedRoles = colorRoles(expected)
        val actualRoles = colorRoles(actual)
        assertEquals(48, expectedRoles.size)
        assertEquals(expectedRoles, actualRoles)
    }

    private fun colorRoles(scheme: ColorScheme): List<Color> = listOf(
        scheme.primary,
        scheme.onPrimary,
        scheme.primaryContainer,
        scheme.onPrimaryContainer,
        scheme.inversePrimary,
        scheme.secondary,
        scheme.onSecondary,
        scheme.secondaryContainer,
        scheme.onSecondaryContainer,
        scheme.tertiary,
        scheme.onTertiary,
        scheme.tertiaryContainer,
        scheme.onTertiaryContainer,
        scheme.background,
        scheme.onBackground,
        scheme.surface,
        scheme.onSurface,
        scheme.surfaceVariant,
        scheme.onSurfaceVariant,
        scheme.surfaceTint,
        scheme.inverseSurface,
        scheme.inverseOnSurface,
        scheme.error,
        scheme.onError,
        scheme.errorContainer,
        scheme.onErrorContainer,
        scheme.outline,
        scheme.outlineVariant,
        scheme.scrim,
        scheme.surfaceBright,
        scheme.surfaceDim,
        scheme.surfaceContainer,
        scheme.surfaceContainerHigh,
        scheme.surfaceContainerHighest,
        scheme.surfaceContainerLow,
        scheme.surfaceContainerLowest,
        scheme.primaryFixed,
        scheme.primaryFixedDim,
        scheme.onPrimaryFixed,
        scheme.onPrimaryFixedVariant,
        scheme.secondaryFixed,
        scheme.secondaryFixedDim,
        scheme.onSecondaryFixed,
        scheme.onSecondaryFixedVariant,
        scheme.tertiaryFixed,
        scheme.tertiaryFixedDim,
        scheme.onTertiaryFixed,
        scheme.onTertiaryFixedVariant,
    )

    private fun assertNeutralRemap(scheme: ColorScheme) {
        assertEquals(Color.Black, scheme.background)
        assertEquals(Color.Black, scheme.surface)
        assertEquals(Color.Black, scheme.surfaceContainerLowest)
        assertEquals(color(0x0A0D0F), scheme.surfaceContainerLow)
        assertEquals(color(0x101416), scheme.surfaceContainer)
        assertEquals(color(0x101416), scheme.surfaceVariant)
        assertEquals(color(0x181D20), scheme.surfaceContainerHigh)
        assertEquals(color(0x293135), scheme.surfaceContainerHighest)
        assertEquals(color(0xF2F5F6), scheme.onBackground)
        assertEquals(color(0xF2F5F6), scheme.onSurface)
        assertEquals(color(0xC4D0D4), scheme.onSurfaceVariant)
        assertEquals(color(0xF2F5F6), scheme.inverseSurface)
        assertEquals(color(0x101416), scheme.inverseOnSurface)
        assertEquals(color(0xA7B8BE), scheme.outline)
        assertEquals(color(0x65767C), scheme.outlineVariant)
    }

    private fun color(rgb: Int): Color = Color(0xFF000000L or rgb.toLong())
}
