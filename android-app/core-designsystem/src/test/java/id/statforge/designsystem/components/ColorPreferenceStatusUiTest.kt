package id.statforge.designsystem.components

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.AcademicPalette
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.DynamicColorResolver
import id.statforge.designsystem.theme.ResolvedColorSource
import id.statforge.designsystem.theme.StatForgeTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ColorPreferenceStatusUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun acceptedDynamicStatusDoesNotInventAHighContrastClaim() {
        val request = ColorRequest(dynamicColor = true)
        val input = DynamicColorInput(
            supported = true,
            lightScheme = AcademicPalette.light.colorScheme,
        )
        val resolution = DynamicColorResolver.resolve(request, input)
        assertEquals(request, resolution.request)
        assertEquals(ResolvedColorSource.DYNAMIC, resolution.source)

        composeRule.setContent {
            StatForgeTheme(request = request, dynamicInput = input) {
                StatForgeColorPreferenceStatus(resolution = resolution)
            }
        }

        composeRule.onNodeWithText("Color preference honored").assertIsDisplayed()
        composeRule.onNodeWithText(
            "The resolver accepted dynamic colors after its required contrast checks. " +
                "Academic chart roles remain unchanged.",
        ).assertIsDisplayed()
        composeRule.onNodeWithText("Academic color fallback active").assertDoesNotExist()
        composeRule.onNodeWithText(
            "High-contrast preference honored by the resolved scheme.",
        ).assertDoesNotExist()
    }

    @Test
    fun verifiedHighContrastSchemeExposesBothAcceptedStatuses() {
        val request = ColorRequest(dynamicColor = true, highContrast = true)
        val input = DynamicColorInput(
            supported = true,
            lightScheme = AcademicPalette.light.colorScheme,
            isHighContrast = true,
        )
        val resolution = DynamicColorResolver.resolve(request, input)
        assertTrue(resolution.preferenceHonored)
        assertTrue(resolution.highContrastHonored)

        composeRule.setContent {
            StatForgeTheme(request = request, dynamicInput = input) {
                StatForgeColorPreferenceStatus(resolution = resolution)
            }
        }

        composeRule.onNodeWithText("Color preference honored").assertIsDisplayed()
        composeRule.onNodeWithText(
            "High-contrast preference honored by the resolved scheme.",
        ).assertIsDisplayed()
        composeRule.onNodeWithText("Academic color fallback active").assertDoesNotExist()
    }

    @Test
    fun academicAndUnavailableDynamicMessagesCoverRemainingResolverBranches() {
        val academic = DynamicColorResolver.resolve(ColorRequest())
        val unsupported = DynamicColorResolver.resolve(ColorRequest(dynamicColor = true))
        val unavailable = DynamicColorResolver.resolve(
            ColorRequest(dynamicColor = true),
            DynamicColorInput(supported = true),
        )

        assertEquals(
            R.string.statforge_color_status_academic_message,
            colorPreferenceStatusMessage(academic),
        )
        assertEquals(
            R.string.statforge_color_status_unsupported_message,
            colorPreferenceStatusMessage(unsupported),
        )
        assertEquals(
            R.string.statforge_color_status_unavailable_message,
            colorPreferenceStatusMessage(unavailable),
        )
    }

    @Test
    fun platformLookupCannotSilentlyHonorAnUnverifiedHighContrastRequest() {
        composeRule.setContent {
            StatForgeTheme(
                dynamicColor = true,
                highContrast = true,
                reducedMotion = true,
            ) {
                StatForgeColorPreferenceStatus()
            }
        }

        composeRule.onNodeWithText("Academic color fallback active").assertIsDisplayed()
        composeRule.onNodeWithText(
            "An actual high-contrast scheme could not be verified. " +
                "The complete Academic palette is active.",
        ).assertIsDisplayed()
        composeRule.onNodeWithText(
            "High-contrast preference not honored; no enhanced-contrast claim is made.",
        ).assertIsDisplayed()
        composeRule.onNodeWithText("Color preference honored").assertDoesNotExist()
    }

    @Test
    fun rejectedContrastExplainsWholeAcademicFallback() {
        val request = ColorRequest(dynamicColor = true)
        val dynamic = AcademicPalette.light.colorScheme.copy(
            outline = Color.Black,
            errorContainer = Color.Black,
            onErrorContainer = Color.White,
        )
        val resolution = DynamicColorResolver.resolve(
            request,
            DynamicColorInput(supported = true, lightScheme = dynamic),
        )
        assertEquals(listOf("outline/errorContainer"), resolution.rejectedPairs.map { it.name })

        composeRule.setContent {
            StatForgeTheme(
                request = request,
                dynamicInput = DynamicColorInput(supported = true, lightScheme = dynamic),
            ) {
                StatForgeColorPreferenceStatus(resolution = resolution)
            }
        }

        composeRule.onNodeWithText("Academic color fallback active").assertIsDisplayed()
        composeRule.onNodeWithText(
            "At least one required color pair failed its contrast check. " +
                "The complete Academic palette is active.",
        ).assertIsDisplayed()
        composeRule.onNodeWithText("Color preference honored").assertDoesNotExist()
    }

    @Test
    @Config(sdk = [35], qualifiers = "in")
    fun indonesianHighContrastFallbackIsLocalizedAndHonest() {
        val request = ColorRequest(highContrast = true)
        val resolution = DynamicColorResolver.resolve(request)

        composeRule.setContent {
            StatForgeTheme(request = request, dynamicInput = DynamicColorInput()) {
                StatForgeColorPreferenceStatus(resolution = resolution)
            }
        }

        composeRule.onNodeWithText("Fallback warna Akademik aktif").assertIsDisplayed()
        composeRule.onNodeWithText(
            "Skema kontras tinggi aktual tidak dapat diverifikasi. " +
                "Seluruh palet Akademik digunakan.",
        ).assertIsDisplayed()
        composeRule.onNodeWithText(
            "Preferensi kontras tinggi tidak dipenuhi; " +
                "tidak ada klaim kontras yang ditingkatkan.",
        ).assertIsDisplayed()
    }
}
