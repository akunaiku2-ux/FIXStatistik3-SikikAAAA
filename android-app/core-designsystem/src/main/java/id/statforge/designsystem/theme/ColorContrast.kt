package id.statforge.designsystem.theme

import androidx.compose.ui.graphics.Color
import kotlin.math.pow

/** Opaque sRGB contrast arithmetic; alpha and rendered antialiasing are outside this policy. */
object ColorContrast {
    const val NORMAL_TEXT = 4.5
    const val LARGE_TEXT = 3.0
    const val GRAPHICAL = 3.0
    const val PRIMARY_READING = 7.0

    fun ratio(foreground: Color, background: Color): Double {
        require(foreground.alpha == 1f && background.alpha == 1f) {
            "Contrast policy requires opaque colors; composite alpha over the actual ground first"
        }
        val first = luminance(foreground)
        val second = luminance(background)
        return (maxOf(first, second) + 0.05) / (minOf(first, second) + 0.05)
    }

    fun passes(foreground: Color, background: Color, minimum: Double): Boolean =
        ratio(foreground, background) >= minimum

    fun luminance(color: Color): Double {
        val red = linearize(color.red.toDouble())
        val green = linearize(color.green.toDouble())
        val blue = linearize(color.blue.toDouble())
        return 0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    private fun linearize(channel: Double): Double = if (channel <= 0.04045) {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).pow(2.4)
    }
}
