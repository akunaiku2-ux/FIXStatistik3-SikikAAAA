package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.isDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.printToString
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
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
class OverflowUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun horizontalNavigationKeepsDestinationReachableAtLargeFontAndNarrowWidth() {
        val navigations = mutableListOf<String>()
        val destinations = listOf(
            StatForgeDestination(
                "data-studio",
                "Data Studio dengan label navigasi panjang untuk pembacaan statistik",
            ),
            StatForgeDestination(
                "analyze-console",
                "Analyze Console dengan label navigasi panjang untuk analisis data",
            ),
            StatForgeDestination(
                "model-canvas",
                "Model Canvas dengan label navigasi panjang untuk pemodelan statistik",
            ),
            StatForgeDestination(
                "output-studio",
                "Output Studio dengan label navigasi panjang untuk hasil analisis",
            ),
        )
        composeRule.setContent {
            OverflowTestTheme {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 2f)) {
                    Box(Modifier.width(280.dp)) {
                        StatForgeHorizontalNavigation(
                            selectedId = "data-studio",
                            onNavigate = { navigations += it },
                            modifier = Modifier.fillMaxWidth(),
                            destinations = destinations,
                            overflowLabel = MoreDestinations,
                        )
                    }
                }
            }
        }

        composeRule.onNodeWithTag(DestinationMenuTag).assertDoesNotExist()
        val overflow = composeRule.onNodeWithText(MoreDestinations)
        val displayed = overflow.isDisplayed()
        val bounds = overflow.getBoundsInRoot()
        val unclippedBounds = overflow.getUnclippedBoundsInRoot()
        val destinationStates = destinations.joinToString { destination ->
            val label = if (destination.id == "data-studio") {
                "Selected · ${destination.label}"
            } else {
                destination.label
            }
            runCatching {
                val node = composeRule.onNodeWithText(label)
                "$label(displayed=${node.isDisplayed()}, bounds=${node.getBoundsInRoot()}, " +
                    "unclipped=${node.getUnclippedBoundsInRoot()})"
            }.getOrElse { "$label(error=${it.message})" }
        }
        val rootBounds = composeRule.onRoot().getBoundsInRoot()
        val semanticsTree = composeRule.onRoot(useUnmergedTree = true).printToString(maxDepth = 30)
        assertTrue(
            "Overflow displayed=$displayed bounds=$bounds unclipped=$unclippedBounds " +
                "root=$rootBounds destinations=$destinationStates tree=$semanticsTree",
            displayed,
        )
        overflow.performClick()
        composeRule.waitForIdle()
        composeRule.onNodeWithTag(DestinationMenuTag).assertIsDisplayed().performClick()
        assertEquals(listOf("output-studio"), navigations)
        composeRule.onNodeWithTag(DestinationMenuTag).assertDoesNotExist()
    }

    @Test
    fun verticalNavigationKeepsDestinationReachableAtConstrainedHeight() {
        val navigations = mutableListOf<String>()
        composeRule.setContent {
            OverflowTestTheme {
                Box(Modifier.width(280.dp).height(180.dp)) {
                    StatForgeVerticalNavigation(
                        selectedId = "data-studio",
                        onNavigate = { navigations += it },
                        overflowLabel = MoreDestinations,
                    )
                }
            }
        }

        composeRule.onNodeWithTag(DestinationMenuTag).assertDoesNotExist()
        composeRule.onNodeWithText(MoreDestinations).assertIsDisplayed().performClick()
        composeRule.waitForIdle()
        composeRule.onNodeWithTag(DestinationMenuTag).assertIsDisplayed().performClick()
        assertEquals(listOf("output-studio"), navigations)
        composeRule.onNodeWithTag(DestinationMenuTag).assertDoesNotExist()
    }

    @Test
    fun profileGroupUsesIntrinsicOverflowAndReturnsStableOptionId() {
        val selections = mutableListOf<String>()
        composeRule.setContent {
            OverflowTestTheme {
                Box(Modifier.width(240.dp)) {
                    StatForgeProfileGroup(
                        selectedId = "spss",
                        onSelected = { selections += it },
                        overflowLabel = MoreProfiles,
                    )
                }
            }
        }

        composeRule.onNodeWithTag(ProfileMenuTag).assertDoesNotExist()
        composeRule.onNodeWithText(MoreProfiles).assertIsDisplayed().performClick()
        composeRule.waitForIdle()
        composeRule.onNodeWithTag(ProfileMenuTag).assertIsDisplayed().performClick()
        assertEquals(listOf("neutral"), selections)
        composeRule.onNodeWithTag(ProfileMenuTag).assertDoesNotExist()
    }

    private companion object {
        const val MoreDestinations = "More destinations"
        const val MoreProfiles = "More profiles"
        const val DestinationMenuTag = "destination-menu-output-studio"
        const val ProfileMenuTag = "profile-menu-neutral"
    }
}

@Composable
private fun OverflowTestTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
