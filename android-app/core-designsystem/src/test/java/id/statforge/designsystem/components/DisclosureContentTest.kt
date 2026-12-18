package id.statforge.designsystem.components

import androidx.compose.runtime.Applier
import androidx.compose.runtime.Composition
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.runtime.withRunningRecomposer
import androidx.compose.ui.Modifier
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test

class DisclosureContentTest {
    @Test
    fun visibilityChangesPreserveRememberedSlotStateUntilDisposal() = runBlocking {
        withRunningRecomposer { recomposer ->
            val expanded = mutableStateOf(true)
            val composition = Composition(NoOpApplier, recomposer)
            val tokens = mutableListOf<Any>()
            val modifiers = mutableListOf<Modifier>()
            var disposalCount = 0

            composition.setContent {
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
            recomposer.awaitIdle()
            assertEquals(1, tokens.size)
            assertEquals(0, disposalCount)

            expanded.value = false
            Snapshot.sendApplyNotifications()
            recomposer.awaitIdle()
            assertEquals(2, tokens.size)
            assertSame(tokens[0], tokens[1])
            assertNotSame(modifiers[0], modifiers[1])
            assertEquals(0, disposalCount)

            expanded.value = true
            Snapshot.sendApplyNotifications()
            recomposer.awaitIdle()
            assertEquals(3, tokens.size)
            assertSame(tokens[0], tokens[2])
            assertEquals(0, disposalCount)

            composition.dispose()
            assertEquals(1, disposalCount)
        }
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
