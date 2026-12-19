package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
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

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], qualifiers = "in")
class ComponentLocalizationUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun indonesianActionAndLoadingDefaultsAreResolved() {
        composeRule.setContent {
            ComponentLocalizationTheme {
                Column {
                    StatForgeSubmitButton(
                        label = "Kirim",
                        onClick = {},
                        busy = true,
                        onCancel = {},
                    )
                    StatForgeLoadingIndicator(
                        progress = NormalizedProgress.of(0.42f),
                        reducedMotion = true,
                    )
                    StatForgeLoadingIndicator(
                        progress = null,
                        reducedMotion = true,
                    )
                }
            }
        }

        composeRule.onNodeWithText("Memproses…").assertIsDisplayed()
        composeRule.onNodeWithText("Batal").assertIsDisplayed()
        composeRule.onNodeWithText("Progres 42%").assertIsDisplayed()
        composeRule.onNodeWithText("Memuat; durasi tidak diketahui").assertIsDisplayed()
    }

    @Test
    fun indonesianResultDefaultsFollowDisclosureState() {
        val expanded = mutableStateOf(false)
        composeRule.setContent {
            ComponentLocalizationTheme {
                StatForgeResultCard(
                    kicker = "Metode",
                    result = "Hasil",
                    interpretation = "Interpretasi",
                    metadata = "Metadata",
                    expanded = expanded.value,
                    onExpandedChange = { expanded.value = it },
                )
            }
        }

        val collapsed = composeRule.onNodeWithText("Tampilkan detail").fetchSemanticsNode()
        assertEquals("Diciutkan", collapsed.config[SemanticsProperties.StateDescription])
        composeRule.onNodeWithText("Tampilkan detail").assertIsDisplayed().performClick()
        composeRule.waitForIdle()
        val expandedNode = composeRule.onNodeWithText("Sembunyikan detail").fetchSemanticsNode()
        assertEquals("Diperluas", expandedNode.config[SemanticsProperties.StateDescription])
        composeRule.onNodeWithText("Sembunyikan detail").assertIsDisplayed()
    }

    @Test
    fun indonesianNavigationDefaultsAreResolved() {
        composeRule.setContent {
            ComponentLocalizationTheme {
                Box(Modifier.width(180.dp)) {
                    StatForgeHorizontalNavigation(
                        selectedId = "data-studio",
                        onNavigate = {},
                    )
                }
            }
        }

        composeRule.onNodeWithText("Dipilih · Studio Data").assertIsDisplayed()
        composeRule.onNodeWithText("Destinasi lainnya").assertIsDisplayed()
    }

    @Test
    fun indonesianProfileDefaultsAreResolved() {
        composeRule.setContent {
            ComponentLocalizationTheme {
                Box(Modifier.width(180.dp)) {
                    StatForgeProfileGroup(
                        selectedId = "spss",
                        onSelected = {},
                    )
                }
            }
        }

        composeRule.onNodeWithText("Dipilih · SPSS").assertIsDisplayed()
        composeRule.onNodeWithText("Profil lainnya").assertIsDisplayed()
    }
}

@Composable
private fun ComponentLocalizationTheme(content: @Composable () -> Unit) {
    StatForgeTheme(
        request = ColorRequest(),
        dynamicInput = DynamicColorInput(),
        content = content,
    )
}
