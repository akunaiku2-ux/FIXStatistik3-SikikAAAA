package id.statforge.designsystem.theme

import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ColorContrastTest {
    @Test
    fun blackAndWhiteHave21ToOneContrast() {
        assertEquals(21.0, ColorContrast.ratio(Color.Black, Color.White), 0.000001)
        assertEquals(1.0, ColorContrast.ratio(Color.Black, Color.Black), 0.000001)
    }

    @Test
    fun thresholdUsesUnroundedRatio() {
        val foreground = Color(0xFF767676)
        val background = Color.White
        val ratio = ColorContrast.ratio(foreground, background)
        assertTrue(ratio > 4.5)
        assertTrue(ratio < 4.55)
        assertTrue(ColorContrast.passes(foreground, background, ratio))
        assertFalse(ColorContrast.passes(foreground, background, ratio + 0.000001))
    }

    @Test(expected = IllegalArgumentException::class)
    fun translucentForegroundIsRejectedInsteadOfBeingMeasuredAsOpaque() {
        ColorContrast.ratio(Color.Black.copy(alpha = 0.5f), Color.White)
    }

    @Test(expected = IllegalArgumentException::class)
    fun translucentGroundIsRejectedInsteadOfBeingMeasuredAsOpaque() {
        ColorContrast.ratio(Color.Black, Color.White.copy(alpha = 0.5f))
    }
}
