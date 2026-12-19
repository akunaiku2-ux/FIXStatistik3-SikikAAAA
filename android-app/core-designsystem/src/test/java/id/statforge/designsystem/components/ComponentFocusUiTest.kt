package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeUiTestConfig
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.LayoutDirection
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

@OptIn(ExperimentalComposeUiApi::class, ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ComponentFocusUiTest {
    @get:Rule
    val composeRule = createComposeRule(
        ComposeUiTestConfig(inputMode = InputMode.Keyboard),
    )

    @Test
    fun tabCyclesThroughBasicActionsWithoutDuplicateFocusStops() {
        composeRule.setContent {
            ComponentFocusTheme {
                Column {
                    StatForgeButton(label = FirstLabel, onClick = {})
                    StatForgeFilterChip(
                        label = SecondLabel,
                        selected = false,
                        onClick = {},
                    )
                }
            }
        }

        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        composeRule.onNodeWithText(FirstLabel).assertIsFocused()
        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        composeRule.onNodeWithText(SecondLabel).assertIsFocused()
        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        composeRule.onNodeWithText(FirstLabel).assertIsFocused()
        composeRule.onNodeWithText(SecondLabel).assertIsNotFocused()
    }

    @Test
    fun enterAndSpaceActivateTheFocusedButton() {
        var activations = 0
        composeRule.setContent {
            ComponentFocusTheme {
                StatForgeButton(
                    label = FirstLabel,
                    onClick = { activations++ },
                )
            }
        }

        val button = composeRule.onNodeWithText(FirstLabel)
        button.requestFocus()
        composeRule.waitForIdle()
        button.assertIsFocused()
        button.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()
        assertEquals(1, activations)
        button.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()
        assertEquals(2, activations)
    }

    @Test
    fun disabledButtonIsSkippedByTab() {
        composeRule.setContent {
            ComponentFocusTheme {
                Column {
                    StatForgeButton(
                        label = FirstLabel,
                        onClick = {},
                        enabled = false,
                    )
                    StatForgeButton(label = SecondLabel, onClick = {})
                }
            }
        }

        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()

        val disabled = composeRule.onNodeWithText(FirstLabel)
        val focused = disabled.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        assertEquals(false, focused)
        composeRule.onNodeWithText(SecondLabel).assertIsFocused()
    }

    @Test
    fun splitButtonKeepsIndependentKeyboardActions() {
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentFocusTheme {
                StatForgeSplitButton(
                    leadingLabel = FirstLabel,
                    onLeadingClick = { events += FirstLabel },
                    trailingLabel = SecondLabel,
                    onTrailingClick = { events += SecondLabel },
                )
            }
        }

        val leading = composeRule.onNodeWithText(FirstLabel)
        leading.requestFocus()
        composeRule.waitForIdle()
        leading.assertIsFocused()
        leading.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()
        val trailing = composeRule.onNodeWithText(SecondLabel)
        trailing.requestFocus()
        composeRule.waitForIdle()
        trailing.assertIsFocused()
        trailing.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        assertEquals(listOf(FirstLabel, SecondLabel), events)
    }

    @Test
    fun navigationAndProfileActionsKeepKeyboardCallbacks() {
        val events = mutableListOf<String>()
        val destinations = listOf(
            StatForgeDestination("first", "First destination"),
            StatForgeDestination("second", "Second destination"),
        )
        val profiles = listOf(
            StatForgeProfileOption("first", "First profile"),
            StatForgeProfileOption("second", "Second profile"),
        )
        composeRule.setContent {
            ComponentFocusTheme {
                Box(Modifier.width(480.dp)) {
                    Column {
                        StatForgeHorizontalNavigation(
                            selectedId = "first",
                            onNavigate = { events += "navigation:$it" },
                            destinations = destinations,
                            overflowLabel = "More destinations",
                        )
                        StatForgeProfileGroup(
                            selectedId = "first",
                            onSelected = { events += "profile:$it" },
                            options = profiles,
                            overflowLabel = "More profiles",
                        )
                    }
                }
            }
        }

        val destination = composeRule.onNodeWithTag("destination-item-second")
        destination.requestFocus()
        composeRule.waitForIdle()
        destination.assertIsFocused()
        destination.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()
        val profile = composeRule.onNodeWithTag("profile-item-second")
        profile.requestFocus()
        composeRule.waitForIdle()
        profile.assertIsFocused()
        profile.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        assertEquals(listOf("navigation:second", "profile:second"), events)
    }

    @Test
    fun horizontalNavigationDirectionKeysMoveFocusWithoutActivation() {
        val navigations = mutableListOf<String>()
        val destinations = listOf(
            StatForgeDestination("first", "First destination"),
            StatForgeDestination("second", "Second destination"),
        )
        composeRule.setContent {
            ComponentFocusTheme {
                Box(Modifier.width(480.dp)) {
                    StatForgeHorizontalNavigation(
                        selectedId = "first",
                        onNavigate = { navigations += it },
                        destinations = destinations,
                        overflowLabel = "More destinations",
                    )
                }
            }
        }

        val first = composeRule.onNodeWithTag("destination-item-first")
        val second = composeRule.onNodeWithTag("destination-item-second")
        first.requestFocus()
        composeRule.waitForIdle()
        first.assertIsFocused()
        first.performKeyInput { pressKey(Key.DirectionRight) }
        composeRule.waitForIdle()
        second.assertIsFocused()
        second.performKeyInput { pressKey(Key.DirectionLeft) }
        composeRule.waitForIdle()
        first.assertIsFocused()

        assertDirectionBoundaryContainment(
            first = first,
            second = second,
            start = first,
            key = Key.DirectionLeft,
            label = "horizontal-left-boundary",
        )
        assertDirectionBoundaryContainment(
            first = first,
            second = second,
            start = second,
            key = Key.DirectionRight,
            label = "horizontal-right-boundary",
        )
        assertEquals(0, navigations.size)
    }

    @Test
    fun verticalNavigationDirectionKeysMoveFocusWithoutActivation() {
        val navigations = mutableListOf<String>()
        val destinations = listOf(
            StatForgeDestination("first", "First destination"),
            StatForgeDestination("second", "Second destination"),
        )
        composeRule.setContent {
            ComponentFocusTheme {
                Box(Modifier.width(280.dp).height(180.dp)) {
                    StatForgeVerticalNavigation(
                        selectedId = "first",
                        onNavigate = { navigations += it },
                        destinations = destinations,
                        overflowLabel = "More destinations",
                    )
                }
            }
        }

        val first = composeRule.onNodeWithTag("destination-item-first")
        val second = composeRule.onNodeWithTag("destination-item-second")
        first.requestFocus()
        composeRule.waitForIdle()
        first.assertIsFocused()
        first.performKeyInput { pressKey(Key.DirectionDown) }
        composeRule.waitForIdle()
        second.assertIsFocused()
        second.performKeyInput { pressKey(Key.DirectionUp) }
        composeRule.waitForIdle()
        first.assertIsFocused()

        assertDirectionBoundaryContainment(
            first = first,
            second = second,
            start = first,
            key = Key.DirectionUp,
            label = "vertical-up-boundary",
        )
        assertDirectionBoundaryContainment(
            first = first,
            second = second,
            start = second,
            key = Key.DirectionDown,
            label = "vertical-down-boundary",
        )
        assertEquals(0, navigations.size)
    }

    @Test
    fun profileGroupDirectionKeysMoveFocusWithoutSelection() {
        val selections = mutableListOf<String>()
        val profiles = listOf(
            StatForgeProfileOption("first", "First profile"),
            StatForgeProfileOption("second", "Second profile"),
        )
        composeRule.setContent {
            ComponentFocusTheme {
                Box(Modifier.width(480.dp)) {
                    StatForgeProfileGroup(
                        selectedId = "first",
                        onSelected = { selections += it },
                        options = profiles,
                        overflowLabel = "More profiles",
                    )
                }
            }
        }

        val first = composeRule.onNodeWithTag("profile-item-first")
        val second = composeRule.onNodeWithTag("profile-item-second")
        first.requestFocus()
        composeRule.waitForIdle()
        first.assertIsFocused()
        first.performKeyInput { pressKey(Key.DirectionRight) }
        composeRule.waitForIdle()
        second.assertIsFocused()
        second.performKeyInput { pressKey(Key.DirectionLeft) }
        composeRule.waitForIdle()
        first.assertIsFocused()

        assertDirectionBoundaryContainment(
            first = first,
            second = second,
            start = first,
            key = Key.DirectionLeft,
            label = "profile-left-boundary",
        )
        assertDirectionBoundaryContainment(
            first = first,
            second = second,
            start = second,
            key = Key.DirectionRight,
            label = "profile-right-boundary",
        )
        assertEquals(0, selections.size)
    }

    @Test
    fun tabOrderFollowsTaskOrderInRtl() {
        val activations = mutableListOf<String>()
        composeRule.setContent {
            ComponentFocusTheme {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    Row(Modifier.width(480.dp)) {
                        StatForgeButton(
                            label = FirstLabel,
                            onClick = { activations += FirstLabel },
                        )
                        StatForgeFilterChip(
                            label = SecondLabel,
                            selected = false,
                            onClick = { activations += SecondLabel },
                        )
                    }
                }
            }
        }

        val first = composeRule.onNodeWithText(FirstLabel)
        val second = composeRule.onNodeWithText(SecondLabel)
        assertRtlGeometry(first, second, "rtl-tab-geometry")
        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        first.assertIsFocused()
        second.assertIsNotFocused()
        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        second.assertIsFocused()
        first.assertIsNotFocused()
        composeRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        first.assertIsFocused()
        second.assertIsNotFocused()
        assertEquals(0, activations.size)
    }

    @Test
    fun horizontalNavigationRtlDirectionKeysFollowVisualOrderWithoutActivation() {
        val navigations = mutableListOf<String>()
        val destinations = listOf(
            StatForgeDestination("first", "First destination"),
            StatForgeDestination("second", "Second destination"),
        )
        composeRule.setContent {
            ComponentFocusTheme {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    Box(Modifier.width(480.dp)) {
                        StatForgeHorizontalNavigation(
                            selectedId = "first",
                            onNavigate = { navigations += it },
                            destinations = destinations,
                            overflowLabel = "More destinations",
                        )
                    }
                }
            }
        }

        val first = composeRule.onNodeWithTag("destination-item-first")
        val second = composeRule.onNodeWithTag("destination-item-second")
        assertRtlInteriorDirectionKeys(first, second, "rtl-horizontal-interior")
        assertEquals(0, navigations.size)
    }

    @Test
    fun profileGroupRtlDirectionKeysFollowVisualOrderWithoutSelection() {
        val selections = mutableListOf<String>()
        val profiles = listOf(
            StatForgeProfileOption("first", "First profile"),
            StatForgeProfileOption("second", "Second profile"),
        )
        composeRule.setContent {
            ComponentFocusTheme {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    Box(Modifier.width(480.dp)) {
                        StatForgeProfileGroup(
                            selectedId = "first",
                            onSelected = { selections += it },
                            options = profiles,
                            overflowLabel = "More profiles",
                        )
                    }
                }
            }
        }

        val first = composeRule.onNodeWithTag("profile-item-first")
        val second = composeRule.onNodeWithTag("profile-item-second")
        assertRtlInteriorDirectionKeys(first, second, "rtl-profile-interior")
        assertEquals(0, selections.size)
    }

    private fun assertDirectionBoundaryContainment(
        first: SemanticsNodeInteraction,
        second: SemanticsNodeInteraction,
        start: SemanticsNodeInteraction,
        key: Key,
        label: String,
    ) {
        start.requestFocus()
        composeRule.waitForIdle()
        start.assertIsFocused()
        start.performKeyInput { pressKey(key) }
        composeRule.waitForIdle()

        val firstFocused = first.isFocused()
        val secondFocused = second.isFocused()
        val focusedCount = listOf(firstFocused, secondFocused).count { it }
        val diagnostic =
            "$label firstFocused=$firstFocused secondFocused=$secondFocused " +
                "focusedCount=$focusedCount"
        println("STATFORGE_FOCUS_DIAGNOSTIC $diagnostic")
        assertEquals(diagnostic, 1, focusedCount)
    }

    private fun SemanticsNodeInteraction.isFocused(): Boolean =
        fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false } == true

    private fun assertRtlGeometry(
        first: SemanticsNodeInteraction,
        second: SemanticsNodeInteraction,
        label: String,
    ): String {
        val firstNode = first.fetchSemanticsNode()
        val secondNode = second.fetchSemanticsNode()
        val firstBounds = firstNode.touchBoundsInRoot
        val secondBounds = secondNode.touchBoundsInRoot
        val firstCenterX = (firstBounds.left + firstBounds.right) / 2f
        val secondCenterX = (secondBounds.left + secondBounds.right) / 2f
        val diagnostic =
            "$label layoutDirection=${firstNode.layoutInfo.layoutDirection} " +
                "firstBounds=$firstBounds secondBounds=$secondBounds " +
                "firstCenterX=$firstCenterX secondCenterX=$secondCenterX"
        println("STATFORGE_FOCUS_DIAGNOSTIC $diagnostic")
        assertEquals(diagnostic, LayoutDirection.Rtl, firstNode.layoutInfo.layoutDirection)
        assertEquals(diagnostic, LayoutDirection.Rtl, secondNode.layoutInfo.layoutDirection)
        assertTrue(diagnostic, firstBounds.width > 0f && secondBounds.width > 0f)
        assertTrue(diagnostic, firstCenterX > secondCenterX)
        return diagnostic
    }

    private fun assertRtlInteriorDirectionKeys(
        first: SemanticsNodeInteraction,
        second: SemanticsNodeInteraction,
        label: String,
    ) {
        val diagnostic = assertRtlGeometry(first, second, label)
        first.requestFocus()
        composeRule.waitForIdle()
        assertEquals(diagnostic, true, first.isFocused())
        first.performKeyInput { pressKey(Key.DirectionLeft) }
        composeRule.waitForIdle()
        assertEquals("$diagnostic afterLeft", true, second.isFocused())
        assertEquals("$diagnostic afterLeft", false, first.isFocused())
        second.performKeyInput { pressKey(Key.DirectionRight) }
        composeRule.waitForIdle()

        val finalDiagnostic =
            "$diagnostic finalFirstFocused=${first.isFocused()} " +
                "finalSecondFocused=${second.isFocused()}"
        println("STATFORGE_FOCUS_DIAGNOSTIC $finalDiagnostic")
        assertEquals(finalDiagnostic, true, first.isFocused())
        assertEquals(finalDiagnostic, false, second.isFocused())
    }

    private companion object {
        const val FirstLabel = "First action"
        const val SecondLabel = "Second action"
    }
}

@Composable
private fun ComponentFocusTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
