package id.statforge.designsystem.theme

import androidx.compose.animation.core.SnapSpec
import androidx.compose.foundation.shape.RoundedCornerShape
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
        assertEquals(RoundedCornerShape(0.dp), shapes.square)
        assertEquals(RoundedCornerShape(8.dp), shapes.small)
        assertEquals(RoundedCornerShape(12.dp), shapes.medium)
        assertEquals(RoundedCornerShape(16.dp), shapes.large)
        assertEquals(StatForgeShapes.PillCorner, (shapes.pill as RoundedCornerShape).topStart)
        assertEquals(shapes.small, shapes.material.extraSmall)
        assertEquals(shapes.small, shapes.material.small)
        assertEquals(shapes.medium, shapes.material.medium)
        assertEquals(shapes.large, shapes.material.large)
        assertEquals(shapes.sheet, shapes.material.extraLarge)
        assertEquals(shapes.large, shapes.material.largeIncreased)
        assertEquals(shapes.sheet, shapes.material.extraLargeIncreased)
        assertEquals(shapes.sheet, shapes.material.extraExtraLarge)
    }

    @Test
    fun connectedShapesKeepStableOuterAndInnerCorners() {
        val shapes = StatForgeShapes.Default
        val single = shapes.connected(index = 0, count = 1) as RoundedCornerShape
        assertEquals(StatForgeShapes.MediumCorner, single.topStart)
        assertEquals(StatForgeShapes.MediumCorner, single.topEnd)
        val first = shapes.connected(index = 0, count = 3) as RoundedCornerShape
        assertEquals(StatForgeShapes.MediumCorner, first.topStart)
        assertEquals(StatForgeShapes.SmallCorner, first.topEnd)
        val middle = shapes.connected(index = 1, count = 3) as RoundedCornerShape
        assertEquals(StatForgeShapes.SmallCorner, middle.topStart)
        assertEquals(StatForgeShapes.SmallCorner, middle.topEnd)
        val last = shapes.connected(index = 2, count = 3, pillPreferred = true) as RoundedCornerShape
        assertEquals(StatForgeShapes.SmallCorner, last.topStart)
        assertEquals(StatForgeShapes.PillCorner, last.topEnd)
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
}
