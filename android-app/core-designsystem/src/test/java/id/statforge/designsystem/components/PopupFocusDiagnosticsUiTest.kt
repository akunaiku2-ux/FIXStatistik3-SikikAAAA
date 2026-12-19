package id.statforge.designsystem.components

import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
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
    private lateinit var parentView: View
    private lateinit var popupInputModeManager: InputModeManager
    private lateinit var popupView: View

    @Test
    fun rawDropdownMenuWithParentKeyboardModeOnly() {
        probeRawDropdownMenu(requestPopupKeyboard = false)
    }

    @Test
    fun rawDropdownMenuWithPopupKeyboardRequest() {
        probeRawDropdownMenu(requestPopupKeyboard = true)
    }

    private fun probeRawDropdownMenu(requestPopupKeyboard: Boolean) {
        val expanded = mutableStateOf(false)
        var activations = 0
        composeRule.setContent {
            inputModeManager = LocalInputModeManager.current
            parentView = LocalView.current
            StatForgeTheme(
                request = ColorRequest(),
                dynamicInput = DynamicColorInput(),
            ) {
                Box(Modifier.width(280.dp).height(180.dp)) {
                    Button(
                        onClick = { expanded.value = true },
                        modifier = Modifier.testTag(RawOverflowTag),
                    ) {
                        Text("Open raw menu")
                    }
                    DropdownMenu(
                        expanded = expanded.value,
                        onDismissRequest = { expanded.value = false },
                    ) {
                        popupInputModeManager = LocalInputModeManager.current
                        popupView = LocalView.current
                        DropdownMenuItem(
                            modifier = Modifier.testTag(RawItemTag),
                            text = { Text("Raw item") },
                            onClick = {
                                activations++
                                expanded.value = false
                            },
                        )
                    }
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

        val overflow = composeRule.onNodeWithTag(RawOverflowTag)
        overflow.assertIsDisplayed()
        overflow.requestFocus()
        composeRule.waitForIdle()
        overflow.assertIsFocused()
        overflow.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()

        val item = composeRule.onNodeWithTag(RawItemTag)
        item.performScrollTo()
        composeRule.waitForIdle()
        item.assertIsDisplayed()

        val initialPopupMode = popupInputModeManager.inputMode
        val sameView = parentView === popupView
        val sameManager = inputModeManager === popupInputModeManager
        var popupRequestResult: Boolean? = null
        if (requestPopupKeyboard) {
            composeRule.runOnIdle {
                popupRequestResult = popupInputModeManager.requestInputMode(InputMode.Keyboard)
            }
        }
        val resolvedPopupMode = popupInputModeManager.inputMode
        val diagnosticBase =
            "requestPopupKeyboard=$requestPopupKeyboard " +
                "parentMode=${inputModeManager.inputMode} " +
                "initialPopupMode=$initialPopupMode resolvedPopupMode=$resolvedPopupMode " +
                "popupRequestResult=$popupRequestResult sameView=$sameView sameManager=$sameManager"

        val config = item.fetchSemanticsNode().config
        val actionPresent = config.contains(SemanticsActions.RequestFocus)
        assertTrue("$diagnosticBase actionPresent=$actionPresent", actionPresent)
        val requestAction = config[SemanticsActions.RequestFocus].action
        assertNotNull(diagnosticBase, requestAction)
        var requestResult: Boolean? = null
        composeRule.runOnIdle {
            requestResult = requestAction!!()
        }
        composeRule.waitForIdle()

        val focused = item.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        val diagnostic = "$diagnosticBase requestResult=$requestResult focused=$focused"
        assertEquals(diagnostic, true, requestResult)
        assertEquals(diagnostic, true, focused)
        item.assertIsFocused()
        item.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        assertEquals(1, activations)
        assertEquals(0, composeRule.onAllNodesWithTag(RawItemTag).fetchSemanticsNodes().size)
    }

    private companion object {
        const val RawOverflowTag = "raw-popup-overflow"
        const val RawItemTag = "raw-popup-item"
    }
}
