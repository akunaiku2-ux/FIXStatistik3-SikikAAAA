package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.isDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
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
        val ids = destinations.map { it.id }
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

        assertEquals(0, menuNodeCount(ids, ::destinationMenuTag))
        val visibleIds = displayedIds(ids, ::destinationItemTag)
        val visibleBefore = visibleIds.size
        assertTrue("The fixture must omit at least one destination", visibleBefore < ids.size)
        val overflow = composeRule.onNodeWithTag(HorizontalOverflowTag)
        overflow.assertIsDisplayed()
        composeRule.onNodeWithText(MoreDestinations).assertIsDisplayed()
        assertTouchTarget(composeRule.onNodeWithText(MoreDestinations))
        assertVisibleTouchTargets(ids, ::destinationItemTag)

        verifyVisibleCallbacks(visibleIds, ::destinationItemTag, navigations)
        overflow.performClick()
        composeRule.waitForIdle()
        assertMenuPartition(ids, ::destinationItemTag, ::destinationMenuTag, visibleBefore)
        val omittedIds = menuIds(ids, ::destinationMenuTag)
        assertTrue("The fixture must exercise the output-studio overflow callback", omittedIds.contains("output-studio"))
        assertMenuTouchTargets(omittedIds, ::destinationMenuTag)
        verifyMenuCallbacks(ids, omittedIds, ::destinationMenuTag, overflow, navigations)
    }

    @Test
    fun verticalNavigationKeepsDestinationReachableAtConstrainedHeight() {
        val navigations = mutableListOf<String>()
        val ids = StatForgeDestination.Default.map { it.id }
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

        assertEquals(0, menuNodeCount(ids, ::destinationMenuTag))
        val visibleIds = displayedIds(ids, ::destinationItemTag)
        val visibleBefore = visibleIds.size
        assertTrue("The constrained column must omit a destination", visibleBefore < ids.size)
        val overflow = composeRule.onNodeWithTag(VerticalOverflowTag)
        overflow.assertIsDisplayed()
        assertTouchTarget(composeRule.onNodeWithText(MoreDestinations))
        assertVisibleTouchTargets(ids, ::destinationItemTag)

        verifyVisibleCallbacks(visibleIds, ::destinationItemTag, navigations)
        overflow.performClick()
        composeRule.waitForIdle()
        assertMenuPartition(ids, ::destinationItemTag, ::destinationMenuTag, visibleBefore)
        val omittedIds = menuIds(ids, ::destinationMenuTag)
        assertTrue("The fixture must exercise the output-studio overflow callback", omittedIds.contains("output-studio"))
        assertMenuTouchTargets(omittedIds, ::destinationMenuTag)
        verifyMenuCallbacks(ids, omittedIds, ::destinationMenuTag, overflow, navigations)
    }

    @Test
    fun profileGroupUsesIntrinsicOverflowAndReturnsStableOptionId() {
        val selections = mutableListOf<String>()
        val ids = StatForgeProfileOption.Default.map { it.id }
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

        assertEquals(0, menuNodeCount(ids, ::profileMenuTag))
        val visibleIds = displayedIds(ids, ::profileItemTag)
        val visibleBefore = visibleIds.size
        assertTrue("The narrow profile group must omit an option", visibleBefore < ids.size)
        val overflow = composeRule.onNodeWithTag(ProfileOverflowTag)
        overflow.assertIsDisplayed()
        assertTouchTarget(composeRule.onNodeWithText(MoreProfiles))
        assertVisibleTouchTargets(ids, ::profileItemTag)

        verifyVisibleCallbacks(visibleIds, ::profileItemTag, selections)
        overflow.performClick()
        composeRule.waitForIdle()
        assertMenuPartition(ids, ::profileItemTag, ::profileMenuTag, visibleBefore)
        val omittedIds = menuIds(ids, ::profileMenuTag)
        assertTrue("The fixture must exercise the neutral overflow callback", omittedIds.contains("neutral"))
        assertMenuTouchTargets(omittedIds, ::profileMenuTag)
        verifyMenuCallbacks(ids, omittedIds, ::profileMenuTag, overflow, selections)
    }

    private fun displayedIds(ids: List<String>, tag: (String) -> String): List<String> =
        ids.filter { id -> composeRule.onNodeWithTag(tag(id)).isDisplayed() }

    private fun visibleNodeCount(ids: List<String>, tag: (String) -> String): Int =
        displayedIds(ids, tag).size

    private fun menuNodeCount(ids: List<String>, tag: (String) -> String): Int =
        ids.sumOf { id -> composeRule.onAllNodesWithTag(tag(id)).fetchSemanticsNodes().size }

    private fun menuIds(ids: List<String>, tag: (String) -> String): List<String> =
        ids.filter { id -> menuNodeCount(listOf(id), tag) == 1 }

    private fun verifyVisibleCallbacks(
        ids: List<String>,
        tag: (String) -> String,
        callbacks: MutableList<String>,
    ) {
        assertTrue("The fixture must exercise at least one visible item", ids.isNotEmpty())
        ids.forEach { id ->
            composeRule.onNodeWithTag(tag(id)).assertIsDisplayed().performClick()
            composeRule.waitForIdle()
        }
        assertEquals(ids, callbacks)
        callbacks.clear()
    }

    private fun assertMenuTouchTargets(ids: List<String>, tag: (String) -> String) {
        assertTrue("The fixture must exercise at least one overflow item", ids.isNotEmpty())
        ids.forEach { id ->
            val item = composeRule.onNodeWithTag(tag(id))
            item.performScrollTo()
            composeRule.waitForIdle()
            item.assertIsDisplayed()
            assertTouchTarget(item)
        }
    }

    private fun verifyMenuCallbacks(
        allIds: List<String>,
        menuIds: List<String>,
        tag: (String) -> String,
        overflow: SemanticsNodeInteraction,
        callbacks: MutableList<String>,
    ) {
        menuIds.forEachIndexed { index, id ->
            if (index > 0) {
                overflow.assertIsDisplayed().performClick()
                composeRule.waitForIdle()
            }
            val item = composeRule.onNodeWithTag(tag(id))
            item.performScrollTo()
            composeRule.waitForIdle()
            item.assertIsDisplayed().performClick()
            composeRule.waitForIdle()
            assertEquals(listOf(id), callbacks)
            callbacks.clear()
            assertEquals(0, menuNodeCount(allIds, tag))
        }
    }

    private fun assertVisibleTouchTargets(ids: List<String>, tag: (String) -> String) {
        ids.filter { id -> composeRule.onNodeWithTag(tag(id)).isDisplayed() }
            .forEach { id -> assertTouchTarget(tag(id)) }
    }

    private fun assertMenuPartition(
        ids: List<String>,
        itemTag: (String) -> String,
        menuTag: (String) -> String,
        expectedVisible: Int,
    ) {
        assertEquals(expectedVisible, visibleNodeCount(ids, itemTag))
        ids.forEach { id ->
            val itemDisplayed = composeRule.onNodeWithTag(itemTag(id)).isDisplayed()
            val expectedMenuNodes = if (itemDisplayed) 0 else 1
            assertEquals(
                "Destination/profile $id must occur in exactly one presentation",
                expectedMenuNodes,
                composeRule.onAllNodesWithTag(menuTag(id)).fetchSemanticsNodes().size,
            )
        }
        assertEquals(ids.size - expectedVisible, menuNodeCount(ids, menuTag))
    }

    private fun assertTouchTarget(tag: String) =
        assertTouchTarget(composeRule.onNodeWithTag(tag))

    private fun assertTouchTarget(node: SemanticsNodeInteraction) {
        val bounds = node.fetchSemanticsNode().touchBoundsInRoot
        val width = with(composeRule.density) { bounds.width.toDp() }
        val height = with(composeRule.density) { bounds.height.toDp() }
        assertTrue(
            "Clickable node must have an effective 48dp touch target, " +
                "bounds=$bounds width=$width height=$height",
            width >= 48.dp && height >= 48.dp,
        )
    }

    private companion object {
        const val MoreDestinations = "More destinations"
        const val MoreProfiles = "More profiles"
        const val HorizontalOverflowTag = "horizontal-navigation-overflow"
        const val VerticalOverflowTag = "vertical-navigation-overflow"
        const val ProfileOverflowTag = "profile-overflow"
    }
}

private fun destinationItemTag(id: String) = "destination-item-$id"
private fun destinationMenuTag(id: String) = "destination-menu-$id"
private fun profileItemTag(id: String) = "profile-item-$id"
private fun profileMenuTag(id: String) = "profile-menu-$id"

@Composable
private fun OverflowTestTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
