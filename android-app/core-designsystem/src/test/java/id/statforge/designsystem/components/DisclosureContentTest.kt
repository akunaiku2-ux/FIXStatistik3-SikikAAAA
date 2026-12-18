package id.statforge.designsystem.components

import androidx.compose.runtime.Applier
import androidx.compose.runtime.Composition
import androidx.compose.runtime.ControlledComposition
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.Recomposer
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import kotlin.coroutines.EmptyCoroutineContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class DisclosureContentTest {
    @Test
    fun visibilityChangesPreserveRememberedSlotStateUntilDisposal() {
        val recomposer = Recomposer(EmptyCoroutineContext)
        val composition = Composition(NoOpApplier, recomposer) as ControlledComposition
        val expanded = mutableStateOf(true)
        val tokens = mutableListOf<Any>()
        val modifiers = mutableListOf<Modifier>()
        var disposalCount = 0

        try {
            composition.composeContent {
                StatForgeDisclosureContent(expanded = expanded.value) { visibilityModifier ->
                    val token = remember { Any() }
                    SideEffect {
                        tokens += token
                        modifiers += visibilityModifier
                    }
                    DisposableEffect(Unit) {
                        onDispose { disposalCount++ }
                    }
                }
            }
            composition.applyChanges()
            composition.changesApplied()
            assertEquals(1, tokens.size)
            assertEquals(0, disposalCount)

            expanded.value = false
            recompose(composition, expanded)
            assertEquals(2, tokens.size)
            assertSame(tokens[0], tokens[1])
            assertNotSame(modifiers[0], modifiers[1])
            assertEquals(0, disposalCount)

            expanded.value = true
            recompose(composition, expanded)
            assertEquals(3, tokens.size)
            assertSame(tokens[0], tokens[2])
            assertEquals(0, disposalCount)

            composition.dispose()
            assertEquals(1, disposalCount)
        } finally {
            if (!composition.isDisposed) composition.dispose()
            recomposer.close()
        }
    }

    private fun recompose(
        composition: ControlledComposition,
        expanded: MutableState<Boolean>,
    ) {
        Snapshot.sendApplyNotifications()
        composition.recordModificationsOf(setOf(expanded))
        assertTrue("The visibility change must invalidate the slot", composition.recompose())
        composition.applyChanges()
        composition.changesApplied()
    }
}

private object NoOpApplier : Applier<Unit> {
    override val current: Unit = Unit

    override fun down(node: Unit): Unit = rejectNode()
    override fun up(): Unit = rejectNode()
    override fun insertTopDown(index: Int, instance: Unit): Unit = rejectNode()
    override fun insertBottomUp(index: Int, instance: Unit): Unit = rejectNode()
    override fun remove(index: Int, count: Int): Unit = rejectNode()
    override fun move(from: Int, to: Int, count: Int): Unit = rejectNode()
    override fun clear() = Unit

    private fun rejectNode(): Nothing =
        error("The disclosure runtime-policy test must not emit UI nodes")
}
