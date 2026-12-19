package id.statforge.designsystem.theme

import android.content.ContentResolver
import android.os.Looper
import android.provider.Settings
import androidx.compose.material3.Text
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class SystemReducedMotionUiTest {
    @get:Rule
    val composeRule = createComposeRule()

    private lateinit var resolver: ContentResolver

    @Before
    fun setUp() {
        resolver = RuntimeEnvironment.getApplication().contentResolver
        Settings.Global.putFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
    }

    @After
    fun tearDown() {
        Settings.Global.putFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
    }

    @Test
    fun animatorChangesAreRereadByTheRegisteredObserver() {
        val observed = mutableListOf<Boolean>()
        composeRule.setContent {
            val reduced = rememberSystemReducedMotion()
            SideEffect { observed += reduced }
            Text(if (reduced) ReducedLabel else FullLabel)
        }

        composeRule.onNodeWithText(FullLabel).assertIsDisplayed()
        assertEquals(false, observed.last())

        setAnimatorScale(0f)
        composeRule.onNodeWithText(ReducedLabel).assertIsDisplayed()
        assertEquals(true, observed.last())

        setAnimatorScale(1f)
        composeRule.onNodeWithText(FullLabel).assertIsDisplayed()
        assertEquals(true, observed.contains(true))
        assertEquals(false, observed.last())
    }

    private fun setAnimatorScale(scale: Float) {
        Settings.Global.putFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, scale)
        resolver.notifyChange(Settings.Global.getUriFor(Settings.Global.ANIMATOR_DURATION_SCALE), null)
        shadowOf(Looper.getMainLooper()).idle()
        composeRule.waitForIdle()
    }

    private companion object {
        const val FullLabel = "Full motion"
        const val ReducedLabel = "Reduced motion"
    }
}
