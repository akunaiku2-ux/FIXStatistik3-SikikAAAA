package id.statforge.designsystem.theme

import androidx.compose.material3.Text
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AndroidFontFeatureProbeUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun probeMeasuresTheResolvedNumericStyleWithoutClaimingDeviceFontProof() {
        lateinit var probe: FontFeatureProbe
        composeRule.setContent {
            probe = rememberAndroidFontFeatureProbe()
            Text(ProbeLabel)
        }
        composeRule.onNodeWithText(ProbeLabel).assertIsDisplayed()

        val report = probe.verify(StatForgeTypography.Default.numeric)
        assertEquals(FontFamily.Default, report.family)
        assertEquals(StatForgeTypography.TABULAR_NUMBERS, report.featureSettings)
        assertEquals(10, report.advances.size)
        // Robolectric may stub text advances to zero. This host smoke test checks the
        // measurement path and finite values only; equal positive advances and glyph
        // coverage still require FontFeatureReport.passes on an Android runtime.
        assertTrue("Non-finite host advance in $report", report.advances.all { it.isFinite() })
        assertFalse(
            "Robolectric must not certify an Android runtime: $report",
            report.measuredOnAndroidRuntime,
        )
        assertFalse("Robolectric must not pass the runtime font gate: $report", report.passes)

        assertThrows(IllegalArgumentException::class.java) {
            probe.verify(StatForgeTypography.Default.body)
        }
    }

    private companion object {
        const val ProbeLabel = "Resolved font probe"
    }
}
