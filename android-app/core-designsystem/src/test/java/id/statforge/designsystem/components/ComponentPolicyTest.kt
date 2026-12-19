package id.statforge.designsystem.components

import id.statforge.designsystem.theme.AcademicContrastPolicy
import id.statforge.designsystem.theme.AcademicPalette
import id.statforge.designsystem.theme.ColorContrast
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.assertThrows
import org.junit.Test

class ComponentPolicyTest {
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
