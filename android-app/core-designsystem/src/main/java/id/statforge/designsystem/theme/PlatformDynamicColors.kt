package id.statforge.designsystem.theme

import android.os.Build
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext

/**
 * Android boundary for API 31+ dynamic lookup. It deliberately does not claim a high-contrast
 * lookup: callers with a verified system high-contrast scheme must inject DynamicColorInput.
 */
@Composable
fun platformDynamicColorInput(request: ColorRequest): DynamicColorInput {
    if (!request.dynamicColor || Build.VERSION.SDK_INT < 31) {
        return DynamicColorInput(supported = false)
    }
    val context = LocalContext.current
    // Resolve during this composition, not in a context-only remember that can retain a wallpaper.
    val light = dynamicLightColorScheme(context)
    val dark = dynamicDarkColorScheme(context)
    return DynamicColorInput(
        supported = true,
        lightScheme = light,
        darkScheme = dark,
        isHighContrast = false,
    )
}
