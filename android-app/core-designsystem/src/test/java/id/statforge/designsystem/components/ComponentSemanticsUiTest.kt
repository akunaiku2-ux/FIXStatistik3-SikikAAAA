package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.LocalStatForgeChartColors
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeTypography
import id.statforge.designsystem.theme.StatForgeTheme
import id.statforge.designsystem.theme.StatForgeTypography
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ComponentSemanticsUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun asyncPanelHasPoliteLiveRegionAndActionableRetry() {
        var retries = 0
        composeRule.setContent {
            ComponentSemanticsTheme {
                StatForgeAsyncStatePanel(
                    status = StatForgeAsyncStatus.ERROR,
                    title = ErrorTitle,
                    message = ErrorMessage,
                    actionLabel = RetryLabel,
                    onAction = { retries++ },
                    modifier = Modifier.testTag(AsyncPanelTag),
                )
            }
        }

        val panel = composeRule.onNodeWithTag(AsyncPanelTag).fetchSemanticsNode()
        assertFalse(panel.config.contains(SemanticsProperties.LiveRegion))
        val title = composeRule.onNodeWithText("! $ErrorTitle").fetchSemanticsNode()
        assertEquals(LiveRegionMode.Polite, title.liveRegionFromAncestor())
        val retry = composeRule.onNodeWithText(RetryLabel)
        retry.assertIsDisplayed()
        assertFalse(retry.fetchSemanticsNode().hasLiveRegionAncestor())
        assertTouchTarget(retry)
        retry.performClick()
        composeRule.waitForIdle()
        assertEquals(1, retries)
    }

    @Test
    fun asyncSuccessHasNonColorConfirmationAndUsableNextAction() {
        var opened = 0
        composeRule.setContent {
            ComponentSemanticsTheme {
                StatForgeAsyncStatePanel(
                    status = StatForgeAsyncStatus.SUCCESS,
                    title = "Analysis complete",
                    message = "Review the result and method reference",
                    actionLabel = "Open result",
                    onAction = { opened++ },
                )
            }
        }

        composeRule.onNodeWithText("OK Analysis complete").assertIsDisplayed()
        composeRule.onNodeWithText("Review the result and method reference").assertIsDisplayed()
        val action = composeRule.onNodeWithText("Open result")
        action.assertIsDisplayed()
        assertTouchTarget(action)
        action.performClick()
        composeRule.waitForIdle()
        assertEquals(1, opened)
    }

    @Test
    fun asyncProgressStaysOutsidePoliteStatusAnnouncement() {
        composeRule.setContent {
            ComponentSemanticsTheme {
                StatForgeAsyncStatePanel(
                    status = StatForgeAsyncStatus.REFRESHING,
                    title = LoadingTitle,
                    message = LoadingMessage,
                    progress = NormalizedProgress.of(0.42f),
                    reducedMotion = true,
                )
            }
        }

        val title = composeRule.onNodeWithText("↻ $LoadingTitle").fetchSemanticsNode()
        assertEquals(LiveRegionMode.Polite, title.liveRegionFromAncestor())
        val progress = composeRule.onNodeWithContentDescription(ProgressLabel).fetchSemanticsNode()
        assertFalse(progress.hasLiveRegionAncestor())
    }

    @Test
    fun everyAsyncStatusKeepsExplicitCopyAndScopesProgressToLoading() {
        val status = mutableStateOf(StatForgeAsyncStatus.INITIAL_LOADING)
        composeRule.setContent {
            ComponentSemanticsTheme {
                StatForgeAsyncStatePanel(
                    status = status.value,
                    title = AsyncTitle,
                    message = AsyncMessage,
                    progress = NormalizedProgress.of(0.42f),
                    reducedMotion = true,
                )
            }
        }

        StatForgeAsyncStatus.entries.forEach { expected ->
            status.value = expected
            composeRule.waitForIdle()

            composeRule.onNodeWithText("${expected.symbol} $AsyncTitle").assertIsDisplayed()
            composeRule.onNodeWithText(AsyncMessage).assertIsDisplayed()
            val progressCount = composeRule.onAllNodesWithContentDescription(ProgressLabel)
                .fetchSemanticsNodes()
                .size
            val expectedProgressCount = if (
                expected == StatForgeAsyncStatus.INITIAL_LOADING ||
                expected == StatForgeAsyncStatus.REFRESHING
            ) {
                1
            } else {
                0
            }
            assertEquals(
                "Unexpected progress semantics for ${expected.name}",
                expectedProgressCount,
                progressCount,
            )
        }
    }

    @Test
    fun loadingIndicatorExposesProgressAndReducedMotionText() {
        composeRule.setContent {
            ComponentSemanticsTheme {
                Column {
                    StatForgeLoadingIndicator(
                        progress = NormalizedProgress.of(0.42f),
                        label = ProgressLabel,
                        reducedMotion = true,
                    )
                    StatForgeLoadingIndicator(
                        progress = null,
                        indeterminateLabel = IndeterminateLabel,
                        reducedMotion = true,
                    )
                }
            }
        }

        composeRule.onNodeWithText(ProgressLabel).assertIsDisplayed()
        val progress = composeRule.onNodeWithContentDescription(ProgressLabel)
            .fetchSemanticsNode()
            .config[SemanticsProperties.ProgressBarRangeInfo]
        assertEquals(0.42f, progress.current, 0f)
        assertEquals(0f, progress.range.start, 0f)
        assertEquals(1f, progress.range.endInclusive, 0f)
        composeRule.onNodeWithText(IndeterminateLabel).assertIsDisplayed()
    }

    @Test
    fun expressiveDeterminateLoadingIndicatorRendersWithMotionEnabled() {
        composeRule.setContent {
            ComponentSemanticsTheme {
                StatForgeLoadingIndicator(
                    progress = NormalizedProgress.of(0.5f),
                    label = FullMotionLabel,
                    reducedMotion = false,
                )
            }
        }

        composeRule.onNodeWithText(FullMotionLabel).assertIsDisplayed()
        composeRule.onNodeWithContentDescription(FullMotionLabel).assertIsDisplayed()
    }

    @Test
    fun initialLoadingCanExposeARealCancelAction() {
        var cancellations = 0
        composeRule.setContent {
            ComponentSemanticsTheme {
                StatForgeAsyncStatePanel(
                    status = StatForgeAsyncStatus.INITIAL_LOADING,
                    title = LoadingTitle,
                    message = LoadingMessage,
                    actionLabel = CancelLabel,
                    onAction = { cancellations++ },
                    reducedMotion = true,
                )
            }
        }

        composeRule.onNodeWithText("… $LoadingTitle").assertIsDisplayed()
        composeRule.onNodeWithText(LoadingMessage).assertIsDisplayed()
        val cancel = composeRule.onNodeWithText(CancelLabel)
        cancel.assertIsDisplayed()
        assertTouchTarget(cancel)
        cancel.performClick()
        composeRule.waitForIdle()
        assertEquals(1, cancellations)
    }

    @Test
    fun themeProvidesSemanticAndMaterialTokenOwnersTogether() {
        val typography = StatForgeTypography()
        var semanticTypography: StatForgeTypography? = null
        var materialTypography: androidx.compose.material3.Typography? = null
        var semanticColors: Any? = null
        var chartColors: Any? = null
        composeRule.setContent {
            StatForgeTheme(
                request = ColorRequest(),
                dynamicInput = DynamicColorInput(),
                typography = typography,
            ) {
                val resolvedSemanticTypography = LocalStatForgeTypography.current
                val resolvedMaterialTypography = MaterialTheme.typography
                val resolvedColors = LocalStatForgeColors.current
                val resolvedChartColors = LocalStatForgeChartColors.current
                SideEffect {
                    semanticTypography = resolvedSemanticTypography
                    materialTypography = resolvedMaterialTypography
                    semanticColors = resolvedColors
                    chartColors = resolvedChartColors
                }
                Text("Theme probe")
            }
        }

        composeRule.onNodeWithText("Theme probe").assertIsDisplayed()
        assertSame(typography, semanticTypography)
        assertEquals(typography.material, materialTypography)
        assertTrue(semanticColors != null)
        assertTrue(chartColors != null)
    }

    private fun SemanticsNode.liveRegionFromAncestor(): LiveRegionMode? {
        var ancestor: SemanticsNode? = this
        while (ancestor != null) {
            val node = ancestor
            if (node.config.contains(SemanticsProperties.LiveRegion)) {
                return node.config[SemanticsProperties.LiveRegion]
            }
            ancestor = node.parent
        }
        return null
    }

    private fun SemanticsNode.hasLiveRegionAncestor(): Boolean = liveRegionFromAncestor() != null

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
        const val AsyncPanelTag = "async-panel"
        const val AsyncTitle = "Current async status"
        const val AsyncMessage = "Explicit status message"
        const val ErrorTitle = "Analysis failed"
        const val ErrorMessage = "Check the input and retry"
        const val RetryLabel = "Retry"
        const val ProgressLabel = "Progress 42%"
        const val IndeterminateLabel = "Loading; duration unknown"
        const val FullMotionLabel = "Progress 50%"
        const val LoadingTitle = "Loading analysis"
        const val LoadingMessage = "Waiting for the engine"
        const val CancelLabel = "Cancel loading"
    }
}

@Composable
private fun ComponentSemanticsTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
