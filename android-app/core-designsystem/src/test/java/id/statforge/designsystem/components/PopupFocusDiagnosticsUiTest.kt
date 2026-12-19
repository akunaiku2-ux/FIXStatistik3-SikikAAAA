package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.StatForgeTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@OptIn(ExperimentalComposeUiApi::class, ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class PopupFocusDiagnosticsUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    private lateinit var inputModeManager: InputModeManager

    @Test
    fun verticalOverflowFocusRequestFollowsVerifiedKeyboardMode() {
        val navigations = mutableListOf<String>()
        composeRule.setContent {
            inputModeManager = LocalInputModeManager.current
            StatForgeTheme(
                request = ColorRequest(),
                dynamicInput = DynamicColorInput(),
            ) {
                Box(Modifier.width(280.dp).height(180.dp)) {
                    StatForgeVerticalNavigation(
                        selectedId = "data-studio",
                        onNavigate = { navigations += it },
                        overflowLabel = "More destinations",
                    )
                }
            }
        }

        composeRule.runOnIdle {
            val granted = inputModeManager.requestInputMode(InputMode.Keyboard)
            assertTrue(
                "Keyboard request rejected; mode=${inputModeManager.inputMode}",
                granted,
            )
            assertEquals(InputMode.Keyboard, inputModeManager.inputMode)
        }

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

        val config = item.fetchSemanticsNode().config
        assertTrue("RequestFocus action is absent", config.contains(SemanticsActions.RequestFocus))
        val requestAction = config[SemanticsActions.RequestFocus].action
        assertNotNull(requestAction)
        var requestResult: Boolean? = null
        composeRule.runOnIdle {
            requestResult = requestAction!!()
        }
        composeRule.waitForIdle()

        val focused = item.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        assertEquals(
            "RequestFocus result; parentMode=${inputModeManager.inputMode} focused=$focused",
            true,
            requestResult,
        )
        assertEquals(
            "Focused state; parentMode=${inputModeManager.inputMode} requestResult=$requestResult",
            true,
            focused,
        )
        item.assertIsFocused()
        item.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        assertEquals(listOf("output-studio"), navigations)
        assertEquals(0, destinationMenuNodeCount())
    }

    private fun destinationMenuNodeCount(): Int = StatForgeDestination.Default.sumOf { destination ->
        composeRule.onAllNodesWithTag("destination-menu-${destination.id}")
            .fetchSemanticsNodes()
            .size
    }
}
