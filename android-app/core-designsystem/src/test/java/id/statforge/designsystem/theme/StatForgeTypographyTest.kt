package id.statforge.designsystem.theme

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class StatForgeTypographyTest {
    private val typography = StatForgeTypography.Default

    @Test
    fun semanticScaleMatchesEverySpecifiedStyle() {
        val expected = listOf(
            StyleExpectation(typography.hero, 36, 44, FontWeight.W700, 0.sp, FontFamily.Default, null),
            StyleExpectation(typography.result, 28, 36, FontWeight.W700, 0.sp, FontFamily.Default, null),
            StyleExpectation(typography.section, 22, 28, FontWeight.W600, 0.sp, FontFamily.Default, null),
            StyleExpectation(typography.cardTitle, 16, 24, FontWeight.W600, 0.sp, FontFamily.Default, null),
            StyleExpectation(typography.body, 16, 24, FontWeight.W400, 0.2.sp, FontFamily.Default, null),
            StyleExpectation(typography.bodyCompact, 14, 20, FontWeight.W400, 0.1.sp, FontFamily.Default, null),
            StyleExpectation(typography.metadata, 12, 16, FontWeight.W500, 0.2.sp, FontFamily.Default, null),
            StyleExpectation(typography.label, 14, 20, FontWeight.W600, 0.1.sp, FontFamily.Default, null),
            StyleExpectation(typography.labelSmall, 12, 16, FontWeight.W600, 0.2.sp, FontFamily.Default, null),
            StyleExpectation(typography.kicker, 12, 16, FontWeight.W700, 0.8.sp, FontFamily.Default, null),
            StyleExpectation(typography.numeric, 14, 20, FontWeight.W500, 0.sp, FontFamily.Default, "tnum"),
            StyleExpectation(typography.numericLarge, 24, 32, FontWeight.W700, 0.sp, FontFamily.Default, "tnum"),
            StyleExpectation(typography.code, 14, 20, FontWeight.W400, 0.sp, FontFamily.Monospace, null),
        )
        expected.forEach { item ->
            assertEquals(item.style.fontSize, item.size.sp)
            assertEquals(item.style.lineHeight, item.lineHeight.sp)
            assertEquals(item.style.fontWeight, item.weight)
            assertEquals(item.style.letterSpacing, item.tracking)
            assertEquals(item.style.fontFamily, item.family)
            assertEquals(item.style.fontFeatureSettings, item.features)
        }
    }

    @Test
    fun sharedMaterialRolesDoNotEraseSemanticVariants() {
        assertEquals(typography.hero, typography.material.displaySmall)
        assertEquals(typography.result, typography.material.headlineMedium)
        assertEquals(typography.numericLarge, typography.material.headlineSmall)
        assertEquals(typography.bodyCompact, typography.material.bodyMedium)
        assertEquals(typography.labelSmall, typography.material.labelMedium)
        assertNotEquals(typography.bodyCompact, typography.numeric)
        assertNotEquals(typography.labelSmall, typography.kicker)
        assertEquals(typography.numeric, typography.numeric(large = false))
        assertEquals(typography.numericLarge, typography.numeric(large = true))
    }

    @Test
    fun styleDeclarationAloneNeverPassesFontFeaturePolicy() {
        val report = FontFeatureReport(
            family = FontFamily.Default,
            featureSettings = "tnum",
            advances = List(10) { 12f },
            missingGlyphs = emptyList(),
            measuredOnAndroidRuntime = false,
        )
        assertTrue(report.hasEqualDigitAdvances)
        assertFalse(report.passes)
    }

    @Test
    fun reportPolicyRejectsUnequalAdvancesAndMissingGlyphs() {
        val base = FontFeatureReport(
            family = FontFamily.Default,
            featureSettings = "tnum",
            advances = List(10) { 12f },
            missingGlyphs = emptyList(),
            measuredOnAndroidRuntime = true,
        )
        assertTrue(base.passes)
        assertTrue(base.copy(advances = List(9) { 12f } + listOf(12.005f)).passes)
        assertFalse(base.copy(advances = List(9) { 12f } + listOf(12.02f)).passes)
        assertFalse(base.copy(advances = listOf(12f) + List(9) { 13f }).passes)
        assertFalse(base.copy(missingGlyphs = listOf('β')).passes)
        assertFalse(base.copy(featureSettings = null).passes)
    }

    private data class StyleExpectation(
        val style: TextStyle,
        val size: Int,
        val lineHeight: Int,
        val weight: FontWeight,
        val tracking: androidx.compose.ui.unit.TextUnit,
        val family: FontFamily,
        val features: String?,
    )
}
