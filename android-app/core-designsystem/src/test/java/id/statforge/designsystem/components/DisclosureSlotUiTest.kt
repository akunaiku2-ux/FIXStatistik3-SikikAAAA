package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertDoesNotExist
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import id.statforge.designsystem.theme.ColorRequest
import id.statforge.designsystem.theme.DynamicColorInput
import id.statforge.designsystem.theme.StatForgeTheme
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class DisclosureSlotUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun collapsedSlotHasZeroBoundsAndHiddenSemanticsWithoutDisposingContent() {
        val expanded = mutableStateOf(false)
        val rememberedTokens = mutableListOf<Any>()
        var disposalCount = 0

        composeRule.setContent {
            TestTheme {
                Box(Modifier.testTag(HostTag)) {
                    StatForgeDisclosureSlot(expanded = expanded.value) {
                        val token = remember { Any() }
                        SideEffect { rememberedTokens += token }
                        DisposableEffect(Unit) {
                            onDispose { disposalCount++ }
                        }
                        androidx.compose.material3.Text(EvidenceText)
                    }
                }
            }
        }

        composeRule.onNodeWithTag(HostTag)
            .assertHeightIsEqualTo(0.dp)
            .assertIsNotDisplayed()
        composeRule.onNodeWithText(EvidenceText).assertDoesNotExist()
        val initialCompositionCount = rememberedTokens.size
        assertTrue(initialCompositionCount > 0)

        expanded.value = true
        composeRule.waitForIdle()
        composeRule.onNodeWithText(EvidenceText).assertIsDisplayed()
        composeRule.onNodeWithTag(HostTag).assertHeightIsAtLeast(1.dp)
        val expandedCompositionCount = rememberedTokens.size
        assertTrue(expandedCompositionCount > initialCompositionCount)
        assertSame(rememberedTokens.first(), rememberedTokens.last())

        expanded.value = false
        composeRule.waitForIdle()
        composeRule.onNodeWithTag(HostTag)
            .assertHeightIsEqualTo(0.dp)
            .assertIsNotDisplayed()
        composeRule.onNodeWithText(EvidenceText).assertDoesNotExist()
        assertTrue(rememberedTokens.size > expandedCompositionCount)
        assertSame(rememberedTokens.first(), rememberedTokens.last())
        assertTrue("Collapsed content must not be disposed", disposalCount == 0)
    }

    private companion object {
        const val HostTag = "disclosure-host"
        const val EvidenceText = "Evidence details"
    }
}

@Composable
private fun TestTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
