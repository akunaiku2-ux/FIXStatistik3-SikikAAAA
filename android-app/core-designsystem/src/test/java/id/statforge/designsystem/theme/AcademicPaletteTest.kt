package id.statforge.designsystem.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import kotlin.math.round
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AcademicPaletteTest {
    private val modes = listOf(
        "Light" to AcademicPalette.light,
        "Dark" to AcademicPalette.dark,
        "AMOLED" to AcademicPalette.amoled,
    )

    @Test
    fun all57SpecifiedRolesMatchEveryAcademicColumn() {
        val expected = listOf(LIGHT_ROLES, DARK_ROLES, AMOLED_ROLES)
        modes.zip(expected).forEach { (mode, expectedRoles) ->
            val actual = roleValues(mode.second)
            assertEquals("${mode.first} expected role count", 57, expectedRoles.size)
            assertEquals("${mode.first} actual role count", 57, actual.size)
            assertEquals("${mode.first} role set", expectedRoles.keys, actual.keys)
            expectedRoles.forEach { (role, hex) ->
                assertEquals("${mode.first}.$role", color(hex), actual.getValue(role))
            }
        }
    }

    @Test
    fun all49BaselineRatiosMatchSpecificationBeforeThresholdComparison() {
        assertEquals(49, BASELINE_RATIOS.size)
        modes.forEachIndexed { modeIndex, (modeName, colors) ->
            val pairs = AcademicContrastPolicy.baselinePairs(colors)
            assertEquals("${modeName} baseline size", 49, pairs.size)
            assertEquals(BASELINE_RATIOS.keys, pairs.map { it.name }.toSet())
            pairs.forEach { pair ->
                val expected = BASELINE_RATIOS.getValue(pair.name).toList()[modeIndex]
                val rounded = round(pair.ratio * 1_000.0) / 1_000.0
                assertEquals("${modeName}.${pair.name}", expected, rounded, 0.00001)
                assertTrue("${modeName}.${pair.name} must pass unrounded", pair.passes)
            }
        }
    }

    @Test
    fun everyStaticAndSupplementalRequirementPasses() {
        modes.forEach { (name, colors) ->
            val failures = AcademicContrastPolicy.failures(colors)
            assertTrue(
                "$name failures: " + failures.joinToString { "${it.name}=${it.ratio}" },
                failures.isEmpty(),
            )
        }
    }

    @Test
    fun focusUsesTwoRingsOnAll24SpecifiedGrounds() {
        val expected = listOf(
            FocusExpectation(7.951, 5.945, "surfaceContainerHighest"),
            FocusExpectation(7.819, 5.354, "secondaryContainer"),
            FocusExpectation(7.819, 5.354, "secondaryContainer"),
        )
        modes.zip(expected).forEach { (mode, expectation) ->
            val colors = mode.second
            val grounds = AcademicContrastPolicy.focusGrounds(colors)
            assertEquals("${mode.first} ground count", 24, grounds.size)
            assertEquals("${mode.first} unique ground names", 24, grounds.map { it.first }.toSet().size)
            val reports = AcademicContrastPolicy.focusGroundReports(colors)
            val worst = reports.reduce { current, candidate ->
                if (candidate.bestRatio < current.bestRatio) candidate else current
            }
            assertEquals("${mode.first} worst ground", expectation.ground, worst.ground)
            assertEquals("${mode.first} worst ratio", expectation.worst, worst.bestRatio, 0.0005)
            val pairs = AcademicContrastPolicy.focusPairs(colors)
            assertEquals(25, pairs.size)
            assertEquals(expectation.ring, pairs.first().ratio, 0.0005)
            assertTrue("${mode.first} focus failures", pairs.all { it.passes })
        }
    }

    @Test
    fun fixedRolesAreConstantAndSupplementalAliasesAreExplicit() {
        val fixed: (ColorScheme) -> List<Color> = { scheme ->
            listOf(
                scheme.primaryFixed, scheme.primaryFixedDim,
                scheme.onPrimaryFixed, scheme.onPrimaryFixedVariant,
                scheme.secondaryFixed, scheme.secondaryFixedDim,
                scheme.onSecondaryFixed, scheme.onSecondaryFixedVariant,
                scheme.tertiaryFixed, scheme.tertiaryFixedDim,
                scheme.onTertiaryFixed, scheme.onTertiaryFixedVariant,
            )
        }
        val light = fixed(AcademicPalette.light.colorScheme)
        assertEquals(light, fixed(AcademicPalette.dark.colorScheme))
        assertEquals(light, fixed(AcademicPalette.amoled.colorScheme))
        assertEquals(color("#7CD5E5"), AcademicPalette.light.colorScheme.inversePrimary)
        assertEquals(color("#00596B"), AcademicPalette.dark.colorScheme.inversePrimary)
        assertEquals(color("#00596B"), AcademicPalette.amoled.colorScheme.inversePrimary)
        assertEquals(color("#FFFFFF"), AcademicPalette.light.colorScheme.surfaceBright)
        assertEquals(color("#D8E0E4"), AcademicPalette.light.colorScheme.surfaceDim)
        assertEquals(color("#343E42"), AcademicPalette.dark.colorScheme.surfaceBright)
        assertEquals(color("#0A0D0F"), AcademicPalette.dark.colorScheme.surfaceDim)
        assertEquals(Color.Black, AcademicPalette.amoled.colorScheme.surfaceDim)
    }

    @Test
    fun seriesDiagnosticsAreExposedButNotAThresholdMatrix() {
        modes.forEach { (name, colors) ->
            val diagnostics = AcademicContrastPolicy.seriesDiagnostics(colors)
            assertEquals("${name} diagnostic count", 15, diagnostics.size)
            assertEquals(15, diagnostics.map { it.firstSeries to it.secondSeries }.toSet().size)
            assertTrue(diagnostics.all { it.ratio >= 1.0 })
        }
        val light = AcademicContrastPolicy.seriesDiagnostics(AcademicPalette.light)
        assertEquals(1.084, light.first { it.firstSeries == 1 && it.secondSeries == 2 }.ratio, 0.0005)
    }

    private fun roleValues(colors: ResolvedColors): Map<String, Color> {
        val scheme = colors.colorScheme
        val ext = colors.extensions
        return linkedMapOf(
            "primary" to scheme.primary,
            "onPrimary" to scheme.onPrimary,
            "primaryContainer" to scheme.primaryContainer,
            "onPrimaryContainer" to scheme.onPrimaryContainer,
            "secondary" to scheme.secondary,
            "onSecondary" to scheme.onSecondary,
            "secondaryContainer" to scheme.secondaryContainer,
            "onSecondaryContainer" to scheme.onSecondaryContainer,
            "tertiary" to scheme.tertiary,
            "onTertiary" to scheme.onTertiary,
            "tertiaryContainer" to scheme.tertiaryContainer,
            "onTertiaryContainer" to scheme.onTertiaryContainer,
            "error" to scheme.error,
            "onError" to scheme.onError,
            "errorContainer" to scheme.errorContainer,
            "onErrorContainer" to scheme.onErrorContainer,
            "success" to ext.success,
            "onSuccess" to ext.onSuccess,
            "successContainer" to ext.successContainer,
            "onSuccessContainer" to ext.onSuccessContainer,
            "warning" to ext.warning,
            "onWarning" to ext.onWarning,
            "warningContainer" to ext.warningContainer,
            "onWarningContainer" to ext.onWarningContainer,
            "background" to scheme.background,
            "onBackground" to scheme.onBackground,
            "surface" to scheme.surface,
            "onSurface" to scheme.onSurface,
            "surfaceVariant" to scheme.surfaceVariant,
            "onSurfaceVariant" to scheme.onSurfaceVariant,
            "surfaceContainerLowest" to scheme.surfaceContainerLowest,
            "surfaceContainerLow" to scheme.surfaceContainerLow,
            "surfaceContainer" to scheme.surfaceContainer,
            "surfaceContainerHigh" to scheme.surfaceContainerHigh,
            "surfaceContainerHighest" to scheme.surfaceContainerHighest,
            "inverseSurface" to scheme.inverseSurface,
            "inverseOnSurface" to scheme.inverseOnSurface,
            "outline" to scheme.outline,
            "outlineVariant" to scheme.outlineVariant,
            "surfaceTint" to scheme.surfaceTint,
            "shadow" to ext.shadow,
            "scrim" to scheme.scrim,
            "missing" to ext.missing,
            "missingContainer" to ext.missingContainer,
            "onMissingContainer" to ext.onMissingContainer,
            "disabledContent" to ext.disabledContent,
            "disabledContainer" to ext.disabledContainer,
            "chartBackground" to ext.chartBackground,
            "chartAxis" to ext.chartAxis,
            "focusInner" to ext.focusInner,
            "focusOuter" to ext.focusOuter,
            "series1" to ext.series[0],
            "series2" to ext.series[1],
            "series3" to ext.series[2],
            "series4" to ext.series[3],
            "series5" to ext.series[4],
            "series6" to ext.series[5],
        )
    }

    private fun color(hex: String): Color {
        val rgb = hex.removePrefix("#").toLong(16)
        return Color(0xFF000000L or rgb)
    }

    private data class FocusExpectation(
        val ring: Double,
        val worst: Double,
        val ground: String,
    )

    private companion object {
        val LIGHT_ROLES = roles(
            "primary" to "#00596B", "onPrimary" to "#FFFFFF",
            "primaryContainer" to "#C7E8EE", "onPrimaryContainer" to "#00333D",
            "secondary" to "#4B5563", "onSecondary" to "#FFFFFF",
            "secondaryContainer" to "#E2E4E9", "onSecondaryContainer" to "#2E3238",
            "tertiary" to "#7A5300", "onTertiary" to "#FFFFFF",
            "tertiaryContainer" to "#FFE0A3", "onTertiaryContainer" to "#3E2A00",
            "error" to "#A32A32", "onError" to "#FFFFFF",
            "errorContainer" to "#FFDAD6", "onErrorContainer" to "#410007",
            "success" to "#256B45", "onSuccess" to "#FFFFFF",
            "successContainer" to "#D5F0DF", "onSuccessContainer" to "#123B26",
            "warning" to "#7A5300", "onWarning" to "#FFFFFF",
            "warningContainer" to "#FFE0A3", "onWarningContainer" to "#3E2A00",
            "background" to "#F6F8F9", "onBackground" to "#191C1E",
            "surface" to "#F6F8F9", "onSurface" to "#191C1E",
            "surfaceVariant" to "#DDE3E6", "onSurfaceVariant" to "#3F4A4E",
            "surfaceContainerLowest" to "#FFFFFF", "surfaceContainerLow" to "#F0F3F5",
            "surfaceContainer" to "#E9EEF0", "surfaceContainerHigh" to "#E2E8EB",
            "surfaceContainerHighest" to "#D8E0E4", "inverseSurface" to "#2E3133",
            "inverseOnSurface" to "#F0F1F2", "outline" to "#5F6E73",
            "outlineVariant" to "#8A999F", "surfaceTint" to "#00596B",
            "shadow" to "#000000", "scrim" to "#000000", "missing" to "#5F6E73",
            "missingContainer" to "#E2E8EB", "onMissingContainer" to "#3F4A4E",
            "disabledContent" to "#4F5D63", "disabledContainer" to "#E2E8EB",
            "chartBackground" to "#F6F8F9", "chartAxis" to "#5F6E73",
            "focusInner" to "#FFFFFF", "focusOuter" to "#00596B",
            "series1" to "#00596B", "series2" to "#4B4E9B", "series3" to "#7A5300",
            "series4" to "#8A3B67", "series5" to "#2F6B3A", "series6" to "#55616D",
        )

        val DARK_ROLES = roles(
            "primary" to "#7CD5E5", "onPrimary" to "#00363F",
            "primaryContainer" to "#00505F", "onPrimaryContainer" to "#C7E8EE",
            "secondary" to "#C5CBD4", "onSecondary" to "#2B3138",
            "secondaryContainer" to "#424A53", "onSecondaryContainer" to "#E1E6EE",
            "tertiary" to "#F2C66D", "onTertiary" to "#3E2A00",
            "tertiaryContainer" to "#5C4308", "onTertiaryContainer" to "#FFE0A3",
            "error" to "#FFB4AB", "onError" to "#690005",
            "errorContainer" to "#8C1D25", "onErrorContainer" to "#FFDAD6",
            "success" to "#9BD6A5", "onSuccess" to "#123B26",
            "successContainer" to "#214F32", "onSuccessContainer" to "#D5F0DF",
            "warning" to "#F2C66D", "onWarning" to "#3E2A00",
            "warningContainer" to "#5C4308", "onWarningContainer" to "#FFE0A3",
            "background" to "#101416", "onBackground" to "#E2E8EA",
            "surface" to "#101416", "onSurface" to "#E2E8EA",
            "surfaceVariant" to "#3D484C", "onSurfaceVariant" to "#C4D0D4",
            "surfaceContainerLowest" to "#0A0D0F", "surfaceContainerLow" to "#181D20",
            "surfaceContainer" to "#1E2427", "surfaceContainerHigh" to "#293135",
            "surfaceContainerHighest" to "#343E42", "inverseSurface" to "#E2E8EA",
            "inverseOnSurface" to "#2E3133", "outline" to "#93A4AA",
            "outlineVariant" to "#65767C", "surfaceTint" to "#7CD5E5",
            "shadow" to "#000000", "scrim" to "#000000", "missing" to "#C4D0D4",
            "missingContainer" to "#293135", "onMissingContainer" to "#E2E8EA",
            "disabledContent" to "#9AA8AE", "disabledContainer" to "#293135",
            "chartBackground" to "#101416", "chartAxis" to "#93A4AA",
            "focusInner" to "#00363F", "focusOuter" to "#7CD5E5",
            "series1" to "#7CD5E5", "series2" to "#C3C5FF", "series3" to "#F2C66D",
            "series4" to "#FFB1D4", "series5" to "#9BD6A5", "series6" to "#BECBD6",
        )

        val AMOLED_ROLES = roles(
            "primary" to "#7CD5E5", "onPrimary" to "#00363F",
            "primaryContainer" to "#00505F", "onPrimaryContainer" to "#C7E8EE",
            "secondary" to "#C5CBD4", "onSecondary" to "#2B3138",
            "secondaryContainer" to "#424A53", "onSecondaryContainer" to "#E1E6EE",
            "tertiary" to "#F2C66D", "onTertiary" to "#3E2A00",
            "tertiaryContainer" to "#5C4308", "onTertiaryContainer" to "#FFE0A3",
            "error" to "#FFB4AB", "onError" to "#690005",
            "errorContainer" to "#8C1D25", "onErrorContainer" to "#FFDAD6",
            "success" to "#9BD6A5", "onSuccess" to "#123B26",
            "successContainer" to "#214F32", "onSuccessContainer" to "#D5F0DF",
            "warning" to "#F2C66D", "onWarning" to "#3E2A00",
            "warningContainer" to "#5C4308", "onWarningContainer" to "#FFE0A3",
            "background" to "#000000", "onBackground" to "#F2F5F6",
            "surface" to "#000000", "onSurface" to "#F2F5F6",
            "surfaceVariant" to "#101416", "onSurfaceVariant" to "#C4D0D4",
            "surfaceContainerLowest" to "#000000", "surfaceContainerLow" to "#0A0D0F",
            "surfaceContainer" to "#101416", "surfaceContainerHigh" to "#181D20",
            "surfaceContainerHighest" to "#293135", "inverseSurface" to "#F2F5F6",
            "inverseOnSurface" to "#101416", "outline" to "#A7B8BE",
            "outlineVariant" to "#65767C", "surfaceTint" to "#7CD5E5",
            "shadow" to "#000000", "scrim" to "#000000", "missing" to "#C4D0D4",
            "missingContainer" to "#181D20", "onMissingContainer" to "#F2F5F6",
            "disabledContent" to "#9AA8AE", "disabledContainer" to "#181D20",
            "chartBackground" to "#000000", "chartAxis" to "#A7B8BE",
            "focusInner" to "#00363F", "focusOuter" to "#7CD5E5",
            "series1" to "#7CD5E5", "series2" to "#C3C5FF", "series3" to "#F2C66D",
            "series4" to "#FFB1D4", "series5" to "#9BD6A5", "series6" to "#BECBD6",
        )

        val BASELINE_RATIOS = mapOf(
            "onPrimary/primary" to triple(7.951, 7.819, 7.819),
            "onPrimaryContainer/primaryContainer" to triple(10.517, 7.007, 7.007),
            "onSecondary/secondary" to triple(7.557, 8.046, 8.046),
            "onSecondaryContainer/secondaryContainer" to triple(10.130, 7.172, 7.172),
            "onTertiary/tertiary" to triple(6.852, 8.512, 8.512),
            "onTertiaryContainer/tertiaryContainer" to triple(10.705, 7.271, 7.271),
            "onError/error" to triple(7.156, 7.717, 7.717),
            "onErrorContainer/errorContainer" to triple(13.236, 7.012, 7.012),
            "onSuccess/success" to triple(6.427, 7.477, 7.477),
            "onSuccessContainer/successContainer" to triple(10.337, 7.787, 7.787),
            "onWarning/warning" to triple(6.852, 8.512, 8.512),
            "onWarningContainer/warningContainer" to triple(10.705, 7.271, 7.271),
            "onBackground/background" to triple(16.077, 14.964, 19.167),
            "onSurface/surface" to triple(16.077, 14.964, 19.167),
            "onSurfaceVariant/surfaceVariant" to triple(7.043, 5.974, 11.750),
            "inverseOnSurface/inverseSurface" to triple(11.582, 10.581, 16.907),
            "onMissingContainer/missingContainer" to triple(7.378, 10.703, 15.514),
            "missing/missingContainer" to triple(4.282, 8.404, 10.782),
            "disabledContent/disabledContainer" to triple(5.515, 5.417, 6.950),
            "chartAxis/chartBackground" to triple(4.972, 7.172, 10.243),
            "primary/surface" to triple(7.464, 11.031, 12.506),
            "secondary/surface" to triple(7.094, 11.350, 12.867),
            "tertiary/surface" to triple(6.432, 11.532, 13.074),
            "error/surface" to triple(6.718, 10.910, 12.369),
            "success/surface" to triple(6.033, 11.075, 12.556),
            "warning/surface" to triple(6.432, 11.532, 13.074),
            "onSurfaceVariant/surface" to triple(8.568, 11.750, 13.320),
            "outline/surface" to triple(4.972, 7.172, 10.243),
            "onSurface/surfaceContainerLowest" to triple(17.126, 15.746, 19.167),
            "onSurfaceVariant/surfaceContainerLowest" to triple(9.127, 12.364, 13.320),
            "outline/surfaceContainerLowest" to triple(5.297, 7.547, 10.243),
            "onSurface/surfaceContainerLow" to triple(15.368, 13.732, 17.791),
            "onSurfaceVariant/surfaceContainerLow" to triple(8.190, 10.782, 12.364),
            "outline/surfaceContainerLow" to triple(4.753, 6.582, 9.507),
            "onSurface/surfaceContainer" to triple(14.641, 12.690, 16.907),
            "onSurfaceVariant/surfaceContainer" to triple(7.803, 9.964, 11.750),
            "outline/surfaceContainer" to triple(4.528, 6.082, 9.035),
            "onSurface/surfaceContainerHigh" to triple(13.845, 10.703, 15.514),
            "onSurfaceVariant/surfaceContainerHigh" to triple(7.378, 8.404, 10.782),
            "outline/surfaceContainerHigh" to triple(4.282, 5.130, 8.291),
            "onSurface/surfaceContainerHighest" to triple(12.806, 8.865, 12.093),
            "onSurfaceVariant/surfaceContainerHighest" to triple(6.825, 6.960, 8.404),
            "outline/surfaceContainerHighest" to triple(3.961, 4.249, 6.462),
            "series1/chartBackground" to triple(7.464, 11.031, 12.506),
            "series2/chartBackground" to triple(6.887, 11.247, 12.751),
            "series3/chartBackground" to triple(6.432, 11.532, 13.074),
            "series4/chartBackground" to triple(6.793, 11.019, 12.492),
            "series5/chartBackground" to triple(6.001, 11.075, 12.556),
            "series6/chartBackground" to triple(5.943, 11.205, 12.703),
        )

        fun roles(vararg roles: Pair<String, String>): Map<String, String> = linkedMapOf(*roles)
        fun triple(light: Double, dark: Double, amoled: Double) = Triple(light, dark, amoled)
    }
}
