package id.statforge.designsystem.components

import android.view.KeyEvent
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
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeUiTestConfig
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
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
    val composeRule = createComposeRule(
        ComposeUiTestConfig(inputMode = InputMode.Keyboard),
    )

    private lateinit var inputModeManager: InputModeManager
    private lateinit var parentView: View
    private lateinit var popupInputModeManager: InputModeManager
    private lateinit var popupView: View

    @Test
    fun rawDropdownMenuUsesConfiguredKeyboardMode() {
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
        val ownerDiagnostic =
            "parentMode=${inputModeManager.inputMode} " +
                "popupMode=${popupInputModeManager.inputMode} " +
                "sameView=${parentView === popupView} " +
                "sameManager=${inputModeManager === popupInputModeManager}"
        assertEquals(ownerDiagnostic, InputMode.Keyboard, popupInputModeManager.inputMode)

        item.requestFocus()
        composeRule.waitForIdle()
        val focused = item.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        assertEquals(ownerDiagnostic, true, focused)
        item.assertIsFocused()
        item.performKeyInput { pressKey(Key.Spacebar) }
        composeRule.waitForIdle()

        assertEquals(1, activations)
        assertEquals(0, composeRule.onAllNodesWithTag(RawItemTag).fetchSemanticsNodes().size)
    }

    @Test
    fun verticalOverflowReportsFocusEntryBeforeExplicitItemRequest() {
        val navigations = mutableListOf<String>()
        composeRule.setContent {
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

        val overflow = composeRule.onNodeWithTag("vertical-navigation-overflow")
        overflow.assertIsDisplayed()
        overflow.requestFocus()
        composeRule.waitForIdle()
        overflow.assertIsFocused()
        val triggerFocusedBeforeOpen = overflow.isFocusedForDiagnostic()
        overflow.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()

        val item = composeRule.onNodeWithTag("destination-menu-output-studio")
        item.performScrollTo()
        composeRule.waitForIdle()
        item.assertIsDisplayed()
        val triggerFocusedAfterOpen = overflow.isFocusedForDiagnostic()
        val itemFocusedAfterOpen = item.isFocusedForDiagnostic()
        val menuNodes = destinationMenuNodeCount()
        val diagnostic =
            "vertical-focus-entry triggerFocusedBeforeOpen=$triggerFocusedBeforeOpen " +
                "triggerFocusedAfterOpen=$triggerFocusedAfterOpen " +
                "itemFocusedAfterOpen=$itemFocusedAfterOpen menuNodes=$menuNodes " +
                "navigations=$navigations"
        println("STATFORGE_FOCUS_DIAGNOSTIC $diagnostic")
        assertEquals(diagnostic, true, triggerFocusedBeforeOpen)
        assertEquals(diagnostic, 2, menuNodes)
        assertEquals(diagnostic, 0, navigations.size)
    }

    @Test
    fun rawDropdownMenuEscapeUsesWindowOwnerAndReportsFocus() {
        val expanded = mutableStateOf(false)
        var activations = 0
        var dismissRequests = 0
        val focusEvents = mutableListOf<String>()
        composeRule.setContent {
            parentView = LocalView.current
            StatForgeTheme(
                request = ColorRequest(),
                dynamicInput = DynamicColorInput(),
            ) {
                Box(Modifier.width(280.dp).height(180.dp)) {
                    Button(
                        onClick = { expanded.value = true },
                        modifier = Modifier
                            .testTag(RawOverflowTag)
                            .onFocusChanged { focused -> focusEvents += "trigger:$focused" },
                    ) {
                        Text("Open raw menu")
                    }
                    DropdownMenu(
                        expanded = expanded.value,
                        onDismissRequest = {
                            dismissRequests++
                            expanded.value = false
                        },
                    ) {
                        popupView = LocalView.current
                        DropdownMenuItem(
                            modifier = Modifier
                                .testTag(RawItemTag)
                                .onFocusChanged { focused -> focusEvents += "item:$focused" },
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

        val overflow = composeRule.onNodeWithTag(RawOverflowTag)
        overflow.requestFocus()
        composeRule.waitForIdle()
        overflow.assertIsFocused()
        overflow.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()

        val item = composeRule.onNodeWithTag(RawItemTag)
        item.performScrollTo()
        composeRule.waitForIdle()
        item.assertIsDisplayed()
        item.requestFocus()
        composeRule.waitForIdle()
        item.assertIsFocused()
        val triggerFocusedWhileOpen = overflow.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        var ownerDiagnostic = ""
        composeRule.runOnIdle {
            val hierarchy = generateSequence(popupView) { view -> view.parent as? View }.toList()
            val windowView = hierarchy.last()
            val keyState = windowView.keyDispatcherState
            val downEvent = KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ESCAPE)
            val upEvent = KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ESCAPE)
            val downResult = windowView.dispatchKeyEvent(downEvent)
            val tracking = keyState?.isTracking(upEvent)
            val upResult = windowView.dispatchKeyEvent(upEvent)
            ownerDiagnostic =
                "hierarchy=${hierarchy.joinToString(">") { it.javaClass.name }} " +
                    "keyStateNull=${keyState == null} downResult=$downResult " +
                    "tracking=$tracking upResult=$upResult upCanceled=${upEvent.isCanceled}"
        }
        composeRule.waitForIdle()

        val menuNodes = composeRule.onAllNodesWithTag(RawItemTag).fetchSemanticsNodes().size
        val triggerFocused = overflow.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        val diagnostic =
            "dismissRequests=$dismissRequests activations=$activations " +
                "menuNodes=$menuNodes triggerFocusedWhileOpen=$triggerFocusedWhileOpen " +
                "triggerFocused=$triggerFocused focusEvents=$focusEvents $ownerDiagnostic"
        println("STATFORGE_FOCUS_DIAGNOSTIC $diagnostic")
        assertEquals(diagnostic, 1, dismissRequests)
        assertEquals(diagnostic, 0, activations)
        assertEquals(diagnostic, 0, menuNodes)
        assertEquals(diagnostic, true, triggerFocused)
        overflow.assertIsFocused()
    }

    @Test
    fun verticalOverflowSupportsKeyboardOpenActivationAndDisposal() {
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
            assertEquals(InputMode.Keyboard, inputModeManager.inputMode)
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
            inputModeManager = LocalInputModeManager.current
            StatForgeTheme(
                request = ColorRequest(),
                dynamicInput = DynamicColorInput(),
            ) {
                Box(Modifier.width(240.dp)) {
                    StatForgeProfileGroup(
                        selectedId = "spss",
                        onSelected = { selections += it },
                        overflowLabel = "More profiles",
                    )
                }
            }
        }

        composeRule.runOnIdle {
            assertEquals(InputMode.Keyboard, inputModeManager.inputMode)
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
        item.requestFocus()
        composeRule.waitForIdle()
        item.assertIsFocused()
        item.performKeyInput { pressKey(Key.Enter) }
        composeRule.waitForIdle()

        assertEquals(listOf("neutral"), selections)
        assertEquals(0, profileMenuNodeCount())
    }

    @Test
    fun verticalOverflowEscapeDismissesWithoutNavigation() {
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
        item.requestFocus()
        composeRule.waitForIdle()
        item.assertIsFocused()
        val menuNodesWhileOpen = destinationMenuNodeCount()
        val triggerFocusedWhileOpen = overflow.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        val dispatchDiagnostic = item.dispatchEscapeThroughWindowAncestor()
        composeRule.waitForIdle()

        val menuNodes = destinationMenuNodeCount()
        val triggerFocused = overflow.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        val diagnostic =
            "navigations=$navigations menuNodesWhileOpen=$menuNodesWhileOpen " +
                "menuNodes=$menuNodes triggerFocusedWhileOpen=$triggerFocusedWhileOpen " +
                "triggerFocused=$triggerFocused $dispatchDiagnostic"
        println("STATFORGE_FOCUS_DIAGNOSTIC $diagnostic")
        assertEquals(diagnostic, 0, navigations.size)
        assertEquals(diagnostic, 0, menuNodes)
        assertEquals(diagnostic, true, triggerFocused)
        overflow.assertIsFocused()
    }

    @Test
    fun profileOverflowEscapeDismissesWithoutSelection() {
        val selections = mutableListOf<String>()
        composeRule.setContent {
            inputModeManager = LocalInputModeManager.current
            StatForgeTheme(
                request = ColorRequest(),
                dynamicInput = DynamicColorInput(),
            ) {
                Box(Modifier.width(240.dp)) {
                    StatForgeProfileGroup(
                        selectedId = "spss",
                        onSelected = { selections += it },
                        overflowLabel = "More profiles",
                    )
                }
            }
        }

        composeRule.runOnIdle {
            assertEquals(InputMode.Keyboard, inputModeManager.inputMode)
        }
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
        item.requestFocus()
        composeRule.waitForIdle()
        item.assertIsFocused()
        val menuNodesWhileOpen = profileMenuNodeCount()
        val triggerFocusedWhileOpen = overflow.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        val dispatchDiagnostic = item.dispatchEscapeThroughWindowAncestor()
        composeRule.waitForIdle()

        val menuNodes = profileMenuNodeCount()
        val triggerFocused = overflow.fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false }
        val diagnostic =
            "selections=$selections menuNodesWhileOpen=$menuNodesWhileOpen " +
                "menuNodes=$menuNodes triggerFocusedWhileOpen=$triggerFocusedWhileOpen " +
                "triggerFocused=$triggerFocused $dispatchDiagnostic"
        println("STATFORGE_FOCUS_DIAGNOSTIC $diagnostic")
        assertEquals(diagnostic, 0, selections.size)
        assertEquals(diagnostic, 0, menuNodes)
        assertEquals(diagnostic, true, triggerFocused)
        overflow.assertIsFocused()
    }

    private fun SemanticsNodeInteraction.isFocusedForDiagnostic(): Boolean =
        fetchSemanticsNode().config
            .getOrElseNullable(SemanticsProperties.Focused) { false } == true

    private fun SemanticsNodeInteraction.dispatchEscapeThroughWindowAncestor(): String {
        val root = checkNotNull(fetchSemanticsNode().root)
        val view = (root as ViewRootForTest).view
        return view.dispatchKeyThroughWindowAncestor(KeyEvent.KEYCODE_ESCAPE)
    }

    private fun View.dispatchKeyThroughWindowAncestor(keyCode: Int): String {
        val hierarchy = generateSequence(this) { view -> view.parent as? View }.toList()
        val target = hierarchy.last()
        val keyState = target.keyDispatcherState
        val downEvent = KeyEvent(KeyEvent.ACTION_DOWN, keyCode)
        val upEvent = KeyEvent(KeyEvent.ACTION_UP, keyCode)
        val downResult = target.dispatchKeyEvent(downEvent)
        val tracking = keyState?.isTracking(upEvent)
        val upResult = target.dispatchKeyEvent(upEvent)
        return "target=${target.javaClass.name} hierarchy=${hierarchyDiagnostic()} " +
            "keyStateNull=${keyState == null} downResult=$downResult " +
            "tracking=$tracking upResult=$upResult upCanceled=${upEvent.isCanceled}"
    }

    private fun View.hierarchyDiagnostic(): String =
        generateSequence(this) { view -> view.parent as? View }
            .joinToString(">") { view -> view.javaClass.name }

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
        const val RawOverflowTag = "raw-popup-overflow"
        const val RawItemTag = "raw-popup-item"
    }
}
