package id.statforge.designsystem.theme

import androidx.compose.animation.core.SnapSpec
import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class StatForgeTokensTest {
    @Test
    fun spacingAndReadableMeasuresMatchSpecification() {
        val actual = listOf(
            StatForgeSpacing.xs, StatForgeSpacing.sm, StatForgeSpacing.md,
            StatForgeSpacing.lg, StatForgeSpacing.xl, StatForgeSpacing.xxl,
            StatForgeSpacing.xxxl, StatForgeSpacing.huge, StatForgeSpacing.touchMin,
            StatForgeSpacing.contentReadingMax, StatForgeSpacing.contentFormMax,
            StatForgeSpacing.contentOutputMax, StatForgeSpacing.contentDataMax,
            StatForgeSpacing.sheetMax, StatForgeSpacing.gutterCompact,
            StatForgeSpacing.gutterMedium, StatForgeSpacing.gutterExpanded,
        )
        val expected = listOf(4, 8, 12, 16, 24, 32, 48, 64, 48, 600, 560, 840, 1200, 640, 16, 24, 32)
            .map { it.dp }
        assertEquals(expected, actual)
    }

    @Test
    fun shapeScaleAndEveryMaterialSlotUseReviewedAliases() {
        val shapes = StatForgeShapes.Default
        assertUniformShape(CornerSize(0.dp), shapes.square)
        assertUniformShape(CornerSize(8.dp), shapes.small)
        assertUniformShape(CornerSize(12.dp), shapes.medium)
        assertUniformShape(CornerSize(16.dp), shapes.large)
        assertCorner(StatForgeShapes.PillCorner, (shapes.pill as RoundedCornerShape).topStart)
        assertSame(shapes.small, shapes.material.extraSmall)
        assertSame(shapes.small, shapes.material.small)
        assertSame(shapes.medium, shapes.material.medium)
        assertSame(shapes.large, shapes.material.large)
        assertSame(shapes.sheet, shapes.material.extraLarge)
        assertSame(shapes.large, shapes.material.largeIncreased)
        assertSame(shapes.sheet, shapes.material.extraLargeIncreased)
        assertSame(shapes.sheet, shapes.material.extraExtraLarge)
    }

    @Test
    fun connectedShapesKeepStableOuterAndInnerCorners() {
        val shapes = StatForgeShapes.Default
        val single = shapes.connected(index = 0, count = 1) as RoundedCornerShape
        assertCorner(StatForgeShapes.MediumCorner, single.topStart)
        assertCorner(StatForgeShapes.MediumCorner, single.topEnd)
        val first = shapes.connected(index = 0, count = 3) as RoundedCornerShape
        assertCorner(StatForgeShapes.MediumCorner, first.topStart)
        assertCorner(StatForgeShapes.SmallCorner, first.topEnd)
        val middle = shapes.connected(index = 1, count = 3) as RoundedCornerShape
        assertCorner(StatForgeShapes.SmallCorner, middle.topStart)
        assertCorner(StatForgeShapes.SmallCorner, middle.topEnd)
        val last = shapes.connected(index = 2, count = 3, pillPreferred = true) as RoundedCornerShape
        assertCorner(StatForgeShapes.SmallCorner, last.topStart)
        assertCorner(StatForgeShapes.PillCorner, last.topEnd)
    }

    @Test(expected = IllegalArgumentException::class)
    fun connectedShapeRejectsInvalidStableIndex() {
        StatForgeShapes.Default.connected(index = 2, count = 2)
    }

    @Test
    fun elevationLevelsMapToNamedContainerRoles() {
        val colors = AcademicPalette.dark
        val levels = StatForgeElevationLevel.entries
        assertEquals(listOf(0.dp, 1.dp, 3.dp, 6.dp, 12.dp), levels.map { it.elevation })
        assertEquals(colors.colorScheme.surface, StatForgeElevationLevel.Level0.containerColor(colors))
        assertEquals(colors.colorScheme.surfaceContainerLow, StatForgeElevationLevel.Level1.containerColor(colors))
        assertEquals(colors.colorScheme.surfaceContainer, StatForgeElevationLevel.Level2.containerColor(colors))
        assertEquals(colors.colorScheme.surfaceContainerHigh, StatForgeElevationLevel.Level3.containerColor(colors))
        assertEquals(colors.colorScheme.surfaceContainerHighest, StatForgeElevationLevel.Level4.containerColor(colors))
    }

    @Test
    fun reducedMotionIsResolvedPerCallAndUsesSnap() {
        assertTrue(StatForgeMotionPreference.SYSTEM.isReduced(systemReduced = true))
        assertFalse(StatForgeMotionPreference.SYSTEM.isReduced(systemReduced = false))
        assertTrue(StatForgeMotionPreference.REDUCED.isReduced(systemReduced = false))
        assertFalse(StatForgeMotionPreference.FULL.isReduced(systemReduced = true))
        val motion = StatForgeMotion.Default
        assertTrue(motion.defaultSpatial<Float>(reduced = true) is SnapSpec<*>)
        assertTrue(motion.defaultEffects<Float>(reduced = true) is SnapSpec<*>)
        assertSame(
            motion.expressive.defaultSpatialSpec<Float>(),
            motion.defaultSpatial<Float>(reduced = false),
        )
        assertSame(
            motion.standard.defaultEffectsSpec<Float>(),
            motion.utilitarianEffects<Float>(reduced = false),
        )
        assertTrue(motion.material(reduced = true).defaultSpatialSpec<Float>() is SnapSpec<*>)
        assertTrue(motion.material(reduced = true).slowEffectsSpec<Float>() is SnapSpec<*>)
        assertSame(motion.expressive, motion.material(reduced = false))
    }

    private val density = Density(density = 1f, fontScale = 1f)
    private val shapeSize = Size(width = 200f, height = 100f)

    private fun assertUniformShape(expected: CornerSize, actual: CornerBasedShape) {
        assertCorner(expected, actual.topStart, "topStart")
        assertCorner(expected, actual.topEnd, "topEnd")
        assertCorner(expected, actual.bottomEnd, "bottomEnd")
        assertCorner(expected, actual.bottomStart, "bottomStart")
    }

    private fun assertCorner(
        expected: CornerSize,
        actual: CornerSize,
        cornerName: String = "corner",
    ) {
        val expectedPx = expected.toPx(shapeSize, density)
        val actualPx = actual.toPx(shapeSize, density)
        assertEquals("$cornerName geometry differs", expectedPx, actualPx, 0f)
    }
}
