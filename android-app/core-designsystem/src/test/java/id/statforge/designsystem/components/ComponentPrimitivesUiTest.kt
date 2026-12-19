package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.StatForgeTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ComponentPrimitivesUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun buttonsAndChipsDispatchCallbacksAndMeetTouchMinimum() {
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentTestTheme {
                Column {
                    StatForgeButton(label = PrimaryLabel, onClick = { events += PrimaryLabel })
                    StatForgeButton(
                        label = TextLabel,
                        onClick = { events += TextLabel },
                        tone = StatForgeButtonTone.TEXT,
                    )
                    StatForgeFilterChip(
                        label = FilterLabel,
                        selected = false,
                        onClick = { events += FilterLabel },
                    )
                    StatForgeIssueChip(
                        label = IssueLabel,
                        symbol = "!",
                        onClick = { events += IssueLabel },
                    )
                }
            }
        }

        listOf(PrimaryLabel, TextLabel, FilterLabel, IssueLabel).forEach { label ->
            val node = composeRule.onNodeWithText(label)
            node.assertIsDisplayed()
            assertTouchTarget(node)
            node.performClick()
            composeRule.waitForIdle()
        }
        assertEquals(listOf(PrimaryLabel, TextLabel, FilterLabel, IssueLabel), events)
    }

    @Test
    fun secondaryErrorAndDisabledButtonsKeepActionContracts() {
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentTestTheme {
                Column {
                    StatForgeButton(
                        label = SecondaryLabel,
                        onClick = { events += SecondaryLabel },
                        tone = StatForgeButtonTone.SECONDARY,
                    )
                    StatForgeButton(
                        label = ErrorLabel,
                        onClick = { events += ErrorLabel },
                        tone = StatForgeButtonTone.ERROR,
                    )
                    StatForgeButton(
                        label = DisabledLabel,
                        onClick = { events += DisabledLabel },
                        enabled = false,
                        tone = StatForgeButtonTone.ERROR,
                    )
                }
            }
        }

        listOf(SecondaryLabel, ErrorLabel).forEach { label ->
            val node = composeRule.onNodeWithText(label)
            node.assertIsDisplayed()
            assertTouchTarget(node)
            node.performClick()
            composeRule.waitForIdle()
        }
        composeRule.onNodeWithText(DisabledLabel)
            .assertIsDisplayed()
            .assertIsNotEnabled()
            .performClick()
        composeRule.waitForIdle()

        assertEquals(listOf(SecondaryLabel, ErrorLabel), events)
    }

    @Test
    fun chipsDisabledStateBlocksCallbacks() {
        var calls = 0
        composeRule.setContent {
            ComponentTestTheme {
                Column {
                    StatForgeFilterChip(
                        label = FilterLabel,
                        selected = true,
                        onClick = { calls++ },
                        enabled = false,
                    )
                    StatForgeIssueChip(
                        label = IssueLabel,
                        symbol = "!",
                        onClick = { calls++ },
                        enabled = false,
                    )
                }
            }
        }

        listOf(FilterLabel, IssueLabel).forEach { label ->
            val node = composeRule.onNodeWithText(label)
            node.assertIsDisplayed().assertIsNotEnabled()
            node.performClick()
            composeRule.waitForIdle()
        }
        assertEquals(0, calls)
    }

    @Test
    fun splitButtonDispatchesBothActionsAndMeetTouchMinimum() {
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentTestTheme {
                StatForgeSplitButton(
                    leadingLabel = LeadingLabel,
                    onLeadingClick = { events += LeadingLabel },
                    trailingLabel = TrailingLabel,
                    onTrailingClick = { events += TrailingLabel },
                )
            }
        }

        listOf(LeadingLabel, TrailingLabel).forEach { label ->
            val node = composeRule.onNodeWithText(label)
            node.assertIsDisplayed()
            assertTouchTarget(node)
            node.performClick()
            composeRule.waitForIdle()
        }
        assertEquals(listOf(LeadingLabel, TrailingLabel), events)
    }

    @Test
    fun splitButtonDisabledStateBlocksBothActions() {
        var calls = 0
        composeRule.setContent {
            ComponentTestTheme {
                StatForgeSplitButton(
                    leadingLabel = LeadingLabel,
                    onLeadingClick = { calls++ },
                    trailingLabel = TrailingLabel,
                    onTrailingClick = { calls++ },
                    enabled = false,
                )
            }
        }

        listOf(LeadingLabel, TrailingLabel).forEach { label ->
            val node = composeRule.onNodeWithText(label)
            node.assertIsDisplayed().assertIsNotEnabled()
            node.performClick()
            composeRule.waitForIdle()
        }
        assertEquals(0, calls)
    }

    @Test
    fun submitButtonBlocksBusySubmitButKeepsSupportedCancel() {
        val busy = mutableStateOf(false)
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentTestTheme {
                StatForgeSubmitButton(
                    label = SubmitLabel,
                    onClick = { events += SubmitLabel },
                    busy = busy.value,
                    busyLabel = BusyLabel,
                    cancelLabel = CancelLabel,
                    onCancel = { events += CancelLabel },
                )
            }
        }

        composeRule.onNodeWithText(SubmitLabel).performClick()
        composeRule.waitForIdle()
        assertEquals(listOf(SubmitLabel), events)
        events.clear()

        busy.value = true
        composeRule.waitForIdle()
        composeRule.onNodeWithText(BusyLabel).assertIsDisplayed().assertIsNotEnabled()
        composeRule.onNodeWithText(CancelLabel).assertIsDisplayed().performClick()
        composeRule.waitForIdle()
        assertEquals(listOf(CancelLabel), events)
    }

    @Test
    fun resultCardDisclosureAndCompareCallbacksRemainUsable() {
        val expanded = mutableStateOf(false)
        var compareCount = 0
        composeRule.setContent {
            ComponentTestTheme {
                StatForgeResultCard(
                    kicker = "Method",
                    result = "Result",
                    interpretation = "Interpretation",
                    metadata = "Metadata",
                    expanded = expanded.value,
                    onExpandedChange = { expanded.value = it },
                    compareLabel = CompareLabel,
                    onCompare = { compareCount++ },
                    evidence = { Text(EvidenceLabel) },
                    reference = { Text(ReferenceLabel) },
                )
            }
        }

        composeRule.onNodeWithText(EvidenceLabel).assertDoesNotExist()
        composeRule.onNodeWithText(ReferenceLabel).assertDoesNotExist()
        val collapsed = composeRule.onNodeWithText(ExpandLabel).fetchSemanticsNode()
        assertEquals("Collapsed", collapsed.config[SemanticsProperties.StateDescription])
        assertTrue(collapsed.config.contains(SemanticsActions.Expand))
        assertFalse(collapsed.config.contains(SemanticsActions.Collapse))
        val expandAction = collapsed.config[SemanticsActions.Expand].action
        assertNotNull(expandAction)
        assertTrue(expandAction!!())
        composeRule.waitForIdle()
        assertTrue(expanded.value)
        composeRule.onNodeWithText(EvidenceLabel).assertIsDisplayed()
        composeRule.onNodeWithText(ReferenceLabel).assertIsDisplayed()
        val readingOrder = listOf(
            "Method",
            "Result",
            "Interpretation",
            EvidenceLabel,
            "Metadata",
            ReferenceLabel,
        )
        val verticalPositions = readingOrder.map { label ->
            composeRule.onNodeWithText(label).fetchSemanticsNode().positionInRoot.y
        }
        verticalPositions.zipWithNext().forEachIndexed { index, (upper, lower) ->
            assertTrue(
                "${readingOrder[index]} must be above ${readingOrder[index + 1]}",
                upper < lower,
            )
        }

        val expandedNode = composeRule.onNodeWithText(CollapseLabel).fetchSemanticsNode()
        assertEquals("Expanded", expandedNode.config[SemanticsProperties.StateDescription])
        assertTrue(expandedNode.config.contains(SemanticsActions.Collapse))
        assertFalse(expandedNode.config.contains(SemanticsActions.Expand))
        composeRule.onNodeWithText(CompareLabel).performClick()
        composeRule.waitForIdle()
        assertEquals(1, compareCount)
        val collapseAction = expandedNode.config[SemanticsActions.Collapse].action
        assertNotNull(collapseAction)
        assertTrue(collapseAction!!())
        composeRule.waitForIdle()
        assertFalse(expanded.value)
        composeRule.onNodeWithText(EvidenceLabel).assertDoesNotExist()
    }

    @Test
    fun asyncActionAndStaleContentRemainAvailable() {
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentTestTheme {
                Column {
                    StatForgeAsyncStatePanel(
                        status = StatForgeAsyncStatus.ERROR,
                        title = ErrorTitle,
                        message = ErrorMessage,
                        actionLabel = RetryLabel,
                        onAction = { events += RetryLabel },
                    )
                    StatForgeStaleContent(
                        status = StatForgeAsyncStatus.REFRESH_ERROR,
                        title = StaleTitle,
                        message = StaleMessage,
                        actionLabel = StaleRetryLabel,
                        onAction = { events += StaleRetryLabel },
                        content = { Text(ValidContentLabel) },
                    )
                }
            }
        }

        composeRule.onNodeWithText("$ErrorSymbol $ErrorTitle").assertIsDisplayed()
        composeRule.onNodeWithText(ErrorMessage).assertIsDisplayed()
        composeRule.onNodeWithText(ValidContentLabel).assertIsDisplayed()
        composeRule.onNodeWithText(StaleMessage).assertIsDisplayed()
        composeRule.onNodeWithText(RetryLabel).performClick()
        composeRule.waitForIdle()
        composeRule.onNodeWithText(StaleRetryLabel).performClick()
        composeRule.waitForIdle()
        assertEquals(listOf(RetryLabel, StaleRetryLabel), events)
    }

    private fun assertTouchTarget(node: SemanticsNodeInteraction) {
        val bounds = node.fetchSemanticsNode().touchBoundsInRoot
        val width = with(composeRule.density) { bounds.width.toDp() }
        val height = with(composeRule.density) { bounds.height.toDp() }
        assertTrue(
            "Actionable node must have an effective 48dp touch target, " +
                "bounds=$bounds width=$width height=$height",
            width >= 48.dp && height >= 48.dp,
        )
    }

    private companion object {
        const val PrimaryLabel = "Run analysis"
        const val TextLabel = "Cancel"
        const val SecondaryLabel = "Review method"
        const val ErrorLabel = "Delete analysis"
        const val DisabledLabel = "Unavailable analysis"
        const val FilterLabel = "F"
        const val IssueLabel = "I"
        const val LeadingLabel = "Run"
        const val TrailingLabel = "Options"
        const val SubmitLabel = "Submit"
        const val BusyLabel = "Working"
        const val CancelLabel = "Cancel submission"
        const val CompareLabel = "Compare methods"
        const val ExpandLabel = "Show details"
        const val CollapseLabel = "Hide details"
        const val EvidenceLabel = "Evidence details"
        const val ReferenceLabel = "Reference details"
        const val ErrorTitle = "Analysis failed"
        const val ErrorMessage = "Check the input and retry"
        const val ErrorSymbol = "!"
        const val RetryLabel = "Retry"
        const val StaleRetryLabel = "Retry refresh"
        const val StaleTitle = "Refresh failed"
        const val StaleMessage = "Showing the last valid result"
        const val ValidContentLabel = "Valid result remains visible"
    }
}

@Composable
private fun ComponentTestTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
