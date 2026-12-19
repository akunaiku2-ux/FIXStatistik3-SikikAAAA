package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.StatForgeTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class StatForgeSelectionIndicatorUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun vectorIndicatorKeepsReviewedSizeForBothStates() {
        composeRule.setContent {
            SelectionTestTheme {
                Column {
                    StatForgeSelectionIndicator(
                        selected = true,
                        modifier = Modifier.testTag(SelectedIndicatorTag),
                    )
                    StatForgeSelectionIndicator(
                        selected = false,
                        modifier = Modifier.testTag(UnselectedIndicatorTag),
                    )
                }
            }
        }

        listOf(SelectedIndicatorTag, UnselectedIndicatorTag).forEach { tag ->
            composeRule.onNodeWithTag(tag)
                .assertIsDisplayed()
                .assertWidthIsEqualTo(18.dp)
                .assertHeightIsEqualTo(18.dp)
        }
    }

    @Test
    fun filterChipRetainsSelectedSemanticsWithVectorIndicator() {
        composeRule.setContent {
            SelectionTestTheme {
                Column {
                    StatForgeFilterChip(
                        label = SelectedLabel,
                        selected = true,
                        onClick = {},
                        modifier = Modifier.testTag(SelectedChipTag),
                    )
                    StatForgeFilterChip(
                        label = UnselectedLabel,
                        selected = false,
                        onClick = {},
                        modifier = Modifier.testTag(UnselectedChipTag),
                    )
                }
            }
        }

        composeRule.onNodeWithTag(SelectedChipTag).assertIsSelected()
        composeRule.onNodeWithTag(UnselectedChipTag).assertIsNotSelected()
    }

    private companion object {
        const val SelectedIndicatorTag = "selected-indicator"
        const val UnselectedIndicatorTag = "unselected-indicator"
        const val SelectedChipTag = "selected-chip"
        const val UnselectedChipTag = "unselected-chip"
        const val SelectedLabel = "Selected filter"
        const val UnselectedLabel = "Unselected filter"
    }
}

@Composable
private fun SelectionTestTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
