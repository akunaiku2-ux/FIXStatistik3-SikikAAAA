package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.StatForgeTheme
import org.junit.Assert.assertEquals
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
    val composeRule = createComposeRule()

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
    fun verticalOverflowSupportsKeyboardOpenActivationAndDisposal() {
        val navigations = mutableListOf<String>()
        composeRule.setContent {
            ComponentFocusTheme {
                Box(Modifier.width(280.dp).height(180.dp)) {
                    StatForgeVerticalNavigation(
                        selectedId = "data-studio",
                        onNavigate = { navigations += it },
                        overflowLabel = "More destinations",
                    )
                }
            }
        }

        assertEquals(0, destinationMenuNodeCount())
        val overflow = composeRule.onNodeWithTag("vertical-navigation-overflow")
        overflow.assertIsDisplayed()
        overflow.requestFocus()
        composeRule.waitForIdle()
        overflow.assertIsFocused()
        overflow.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()

        val item = composeRule.onNodeWithTag("destination-menu-output-studio")
        item.performScrollTo()
        composeRule.waitForIdle()
        item.assertIsDisplayed()
        item.performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        item.requestFocus()
        composeRule.waitForIdle()
        item.assertIsFocused()
        item.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        assertEquals(listOf("output-studio"), navigations)
        assertEquals(0, destinationMenuNodeCount())
    }

    @Test
    fun profileOverflowSupportsKeyboardOpenActivationAndDisposal() {
        val selections = mutableListOf<String>()
        composeRule.setContent {
            ComponentFocusTheme {
                Box(Modifier.width(240.dp)) {
                    StatForgeProfileGroup(
                        selectedId = "spss",
                        onSelected = { selections += it },
                        overflowLabel = "More profiles",
                    )
                }
            }
        }

        assertEquals(0, profileMenuNodeCount())
        val overflow = composeRule.onNodeWithTag("profile-overflow")
        overflow.assertIsDisplayed()
        overflow.requestFocus()
        composeRule.waitForIdle()
        overflow.assertIsFocused()
        overflow.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        val item = composeRule.onNodeWithTag("profile-menu-neutral")
        item.performScrollTo()
        composeRule.waitForIdle()
        item.assertIsDisplayed()
        item.performKeyInput { pressKey(Key.Tab) }
        composeRule.waitForIdle()
        item.requestFocus()
        composeRule.waitForIdle()
        item.assertIsFocused()
        item.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()

        assertEquals(listOf("neutral"), selections)
        assertEquals(0, profileMenuNodeCount())
    }

    private fun destinationMenuNodeCount(): Int = StatForgeDestination.Default.sumOf { destination ->
        composeRule.onAllNodesWithTag("destination-menu-${destination.id}")
            .fetchSemanticsNodes()
            .size
    }

    private fun profileMenuNodeCount(): Int = StatForgeProfileOption.Default.sumOf { option ->
        composeRule.onAllNodesWithTag("profile-menu-${option.id}")
            .fetchSemanticsNodes()
            .size
    }

    private companion object {
        const val FirstLabel = "First action"
        const val SecondLabel = "Second action"
    }
}

@Composable
private fun ComponentFocusTheme(content: @Composable () -> Unit) {
    LocalInputModeManager.current.requestInputMode(InputMode.Keyboard)
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
