package id.statforge.designsystem.theme

import androidx.compose.material3.Text
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class StatForgeChartThemeUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun dynamicChromeKeepsTheComposedChartSubtreeOnAcademicRoles() {
        val request = ColorRequest(darkTheme = true, dynamicColor = true)
        val dynamic = AcademicPalette.dark.colorScheme.copy(surface = Color.Black)
        val input = DynamicColorInput(supported = true, darkScheme = dynamic)
        val resolution = DynamicColorResolver.resolve(request, input)
        assertEquals(ResolvedColorSource.DYNAMIC, resolution.source)
        assertEquals(Color.Black, resolution.colors.colorScheme.surface)
        val observed = mutableListOf<Pair<ChartColorTokens, Color>>()

        composeRule.setContent {
            StatForgeTheme(request = request, dynamicInput = input) {
                StatForgeChartTheme {
                    val chartColors = LocalStatForgeChartColors.current
                    val chromeSurface = LocalStatForgeColors.current.colorScheme.surface
                    SideEffect { observed += chartColors to chromeSurface }
                    Text(ChartLabel)
                }
            }
        }

        composeRule.onNodeWithText(ChartLabel).assertIsDisplayed()
        val (chartColors, chromeSurface) = observed.last()
        assertEquals(Color.Black, chromeSurface)
        assertEquals(AcademicPalette.dark.extensions.chartBackground, chartColors.background)
        assertEquals(AcademicPalette.dark.colorScheme.onSurface, chartColors.text)
        assertEquals(AcademicPalette.dark.extensions.chartAxis, chartColors.axis)
        assertEquals(AcademicPalette.dark.extensions.series, chartColors.series)
    }

    private companion object {
        const val ChartLabel = "Chart subtree"
    }
}
