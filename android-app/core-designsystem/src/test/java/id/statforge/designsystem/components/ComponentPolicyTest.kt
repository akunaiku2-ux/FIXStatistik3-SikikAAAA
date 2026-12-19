package id.statforge.designsystem.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.AcademicContrastPolicy
import id.statforge.designsystem.theme.AcademicPalette
import id.statforge.designsystem.theme.ColorContrast
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.assertThrows
import org.junit.Test

class ComponentPolicyTest {
    private val BorderStroke.color: Color
        get() = (brush as SolidColor).value

    @Test
    fun normalizedProgressAcceptsOnlyRealFiniteFractions() {
        assertEquals(0f, NormalizedProgress.of(0f).value)
        assertEquals(0.42f, NormalizedProgress.of(0.42f).value)
        assertEquals(1f, NormalizedProgress.of(1f).value)
        listOf(Float.NaN, Float.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY, -0.01f, 1.01f)
            .forEach { value ->
                assertThrows(IllegalArgumentException::class.java) { NormalizedProgress.of(value) }
            }
    }

    @Test
    fun busyPolicyBlocksSubmitButKeepsSupportedCancel() {
        val idle = StatForgeActionPolicy(busy = false, cancelSupported = true)
        assertTrue(idle.canSubmit)
        assertTrue(idle.canCancel)
        assertFalse(idle.showsCancel)
        val busy = StatForgeActionPolicy(busy = true, cancelSupported = true)
        assertFalse(busy.canSubmit)
        assertTrue(busy.canCancel)
        assertTrue(busy.showsCancel)
        val busyWithoutCancel = StatForgeActionPolicy(busy = true, cancelSupported = false)
        assertFalse(busyWithoutCancel.canSubmit)
        assertFalse(busyWithoutCancel.canCancel)
        assertFalse(busyWithoutCancel.showsCancel)
    }

    @Test
    fun defaultProfileAndDestinationIdsAreStableAndUnique() {
        assertEquals(
            listOf("spss", "stata", "eviews", "smartpls", "neutral"),
            StatForgeProfileOption.Default.map { it.id },
        )
        assertEquals(
            listOf("data-studio", "analyze-console", "model-canvas", "output-studio"),
            StatForgeDestination.Default.map { it.id },
        )
        validateDestinations(StatForgeDestination.Default, "data-studio")
        assertThrows(IllegalArgumentException::class.java) {
            validateDestinations(StatForgeDestination.Default, "missing")
        }
        assertThrows(IllegalArgumentException::class.java) {
            validateDestinations(
                listOf(StatForgeDestination("same", "One"), StatForgeDestination("same", "Two")),
                "same",
            )
        }
    }

    @Test
    fun everyAsyncStateHasAnExplicitNonColorSymbol() {
        assertEquals(11, StatForgeAsyncStatus.entries.size)
        StatForgeAsyncStatus.entries.forEach { status ->
            assertTrue(status.symbol.isNotBlank())
        }
    }

    @Test
    fun splitButtonUsesExplicitEnabledAndDisabledColorTokens() {
        listOf(AcademicPalette.light, AcademicPalette.dark, AcademicPalette.amoled).forEach { colors ->
            val scheme = colors.colorScheme
            val extensions = colors.extensions
            val leading = splitButtonLeadingColors(colors)
            val trailing = splitButtonTrailingColors(colors)
            assertEquals(scheme.primary, leading.containerColor)
            assertEquals(scheme.onPrimary, leading.contentColor)
            assertEquals(Color.Transparent, trailing.containerColor)
            assertEquals(scheme.primary, trailing.contentColor)
            assertEquals(scheme.outline, splitButtonBorder(colors, enabled = true).color)
            assertEquals(extensions.disabledContent, splitButtonBorder(colors, enabled = false).color)
            listOf(leading, trailing).forEach { button ->
                assertEquals(extensions.disabledContainer, button.disabledContainerColor)
                assertEquals(extensions.disabledContent, button.disabledContentColor)
                assertEquals(1f, button.disabledContainerColor.alpha)
                assertEquals(1f, button.disabledContentColor.alpha)
                assertTrue(
                    ColorContrast.ratio(
                        button.disabledContentColor,
                        button.disabledContainerColor,
                    ) >= ColorContrast.NORMAL_TEXT
                )
            }
        }
    }

    @Test
    fun chipBoundariesUseReadableTokensOnTheirActualGrounds() {
        listOf(AcademicPalette.light, AcademicPalette.dark, AcademicPalette.amoled).forEach { colors ->
            val scheme = colors.colorScheme
            val extensions = colors.extensions
            val filterEnabled = filterChipBorder(colors, enabled = true, selected = false)
            assertEquals(1.dp, filterEnabled.width)
            assertEquals(scheme.outline, filterEnabled.color)
            assertTrue(
                ColorContrast.ratio(filterEnabled.color, scheme.surfaceContainer) >=
                    ColorContrast.GRAPHICAL
            )
            val filterSelected = filterChipBorder(colors, enabled = true, selected = true)
            assertEquals(0.dp, filterSelected.width)
            assertEquals(Color.Transparent, filterSelected.color)
            val filterDisabled = filterChipBorder(colors, enabled = false, selected = false)
            assertEquals(extensions.disabledContent, filterDisabled.color)
            assertTrue(
                ColorContrast.ratio(filterDisabled.color, extensions.disabledContainer) >=
                    ColorContrast.GRAPHICAL
            )
            assertEquals(
                0.dp,
                filterChipBorder(colors, enabled = false, selected = true).width,
            )

            val issueEnabled = assistChipBorder(colors, enabled = true)
            assertEquals(scheme.outline, issueEnabled.color)
            listOf(scheme.errorContainer, extensions.warningContainer).forEach { ground ->
                assertTrue(
                    ColorContrast.ratio(issueEnabled.color, ground) >= ColorContrast.GRAPHICAL
                )
            }
            val issueDisabled = assistChipBorder(colors, enabled = false)
            assertEquals(extensions.disabledContent, issueDisabled.color)
            assertTrue(
                ColorContrast.ratio(issueDisabled.color, extensions.disabledContainer) >=
                    ColorContrast.GRAPHICAL
            )
        }
    }

    @Test
    fun panelBoundariesUseReadableOutlineOnEveryActualGround() {
        listOf(AcademicPalette.light, AcademicPalette.dark, AcademicPalette.amoled).forEach { colors ->
            val border = statForgePanelBorder(colors)
            assertEquals(1.dp, border.width)
            assertEquals(colors.colorScheme.outline, border.color)
            val grounds = buildList {
                add(colors.colorScheme.surfaceContainerLow)
                StatForgeAsyncStatus.entries.forEach { status ->
                    add(statusColors(status, colors).first)
                }
            }.distinct()
            grounds.forEach { ground ->
                assertTrue(
                    "Panel outline/ground must pass 3:1, actual=" +
                        ColorContrast.ratio(border.color, ground),
                    ColorContrast.ratio(border.color, ground) >= ColorContrast.GRAPHICAL,
                )
            }
            val requiredPairs = AcademicContrastPolicy.componentBoundaryPairs(colors)
                .associateBy { it.name }
            listOf(
                "outline/primaryContainer",
                "outline/errorContainer",
                "outline/warningContainer",
                "outline/successContainer",
                "outline/missingContainer",
            ).forEach { name ->
                assertTrue("Missing required boundary pair $name", requiredPairs.containsKey(name))
                assertTrue("Boundary pair $name must pass", requiredPairs.getValue(name).passes)
            }
        }
    }

    @Test
    fun everyAsyncStateUsesAnEnumeratedReadableForegroundAndGround() {
        listOf(AcademicPalette.light, AcademicPalette.dark, AcademicPalette.amoled).forEach { colors ->
            assertTrue(AcademicContrastPolicy.failures(colors).isEmpty())
            StatForgeAsyncStatus.entries.forEach { status ->
                val (ground, foreground) = statusColors(status, colors)
                val ratio = ColorContrast.ratio(foreground, ground)
                assertTrue(
                    "${status.name} foreground/ground must pass 4.5:1, actual=$ratio",
                    ratio >= ColorContrast.NORMAL_TEXT,
                )
            }
        }
    }
}
