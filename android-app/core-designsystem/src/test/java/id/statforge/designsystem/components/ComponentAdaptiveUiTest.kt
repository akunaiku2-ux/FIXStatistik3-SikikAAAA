package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.Density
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

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ComponentAdaptiveUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun longActionsRemainReachableAcrossFontScalesAndLayoutDirections() {
        val fontScale = mutableStateOf(0.85f)
        val layoutDirection = mutableStateOf(LayoutDirection.Ltr)
        val events = mutableListOf<String>()
        composeRule.setContent {
            ComponentAdaptiveTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = fontScale.value),
                    LocalLayoutDirection provides layoutDirection.value,
                ) {
                    Box(Modifier.width(280.dp)) {
                        Column(Modifier.verticalScroll(rememberScrollState())) {
                            StatForgeButton(
                                label = PrimaryLabel,
                                onClick = { events += PrimaryLabel },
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
                            StatForgeSplitButton(
                                leadingLabel = LeadingLabel,
                                onLeadingClick = { events += LeadingLabel },
                                trailingLabel = TrailingLabel,
                                onTrailingClick = { events += TrailingLabel },
                            )
                        }
                    }
                }
            }
        }

        val labels = listOf(PrimaryLabel, FilterLabel, IssueLabel, LeadingLabel, TrailingLabel)
        FontScales.forEach { scale ->
            LayoutDirections.forEach { direction ->
                fontScale.value = scale
                layoutDirection.value = direction
                composeRule.waitForIdle()
                events.clear()
                labels.forEach { label ->
                    val node = composeRule.onNodeWithText(label)
                    node.performScrollTo()
                    composeRule.waitForIdle()
                    node.assertIsDisplayed()
                    assertTouchTarget(node)
                    node.performClick()
                    composeRule.waitForIdle()
                }
                assertEquals(
                    "Callbacks differ at fontScale=$scale direction=$direction",
                    labels,
                    events,
                )
            }
        }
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
        val FontScales = listOf(0.85f, 1.0f, 1.3f, 1.5f, 2.0f)
        val LayoutDirections = listOf(LayoutDirection.Ltr, LayoutDirection.Rtl)
        const val PrimaryLabel = "Run analysis with an extended localized label"
        const val FilterLabel = "Filter results with an extended localized label"
        const val IssueLabel = "Review issue with an extended localized label"
        const val LeadingLabel = "Run the selected analysis with context"
        const val TrailingLabel = "Open additional analysis actions"
    }
}

@Composable
private fun ComponentAdaptiveTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
