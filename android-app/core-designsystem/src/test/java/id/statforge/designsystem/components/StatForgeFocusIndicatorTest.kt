package id.statforge.designsystem.components

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class StatForgeFocusIndicatorTest {
    @Test
    fun ringSpecUsesTwoDpRingsAndOneDpTransparentGap() {
        assertEquals(2.dp, StatForgeFocusRingSpec.outerRingWidth)
        assertEquals(1.dp, StatForgeFocusRingSpec.ringGapWidth)
        assertEquals(2.dp, StatForgeFocusRingSpec.innerRingWidth)
        assertEquals(1.dp, StatForgeFocusRingSpec.outerRingCenterInset)
        assertEquals(4.dp, StatForgeFocusRingSpec.innerRingCenterInset)
        assertEquals(5.dp, StatForgeFocusRingSpec.totalRingWidth)
    }

    @Test
    fun rectangleInsetUsesTheExactRequestedCenterOffset() {
        val outline = Outline.Rectangle(Rect(10f, 20f, 110f, 68f))

        val inset = outline.insetForStatForgeFocus(4f)

        assertNotNull(inset)
        val rectangle = (inset as Outline.Rectangle).rect
        assertEquals(14f, rectangle.left, 0f)
        assertEquals(24f, rectangle.top, 0f)
        assertEquals(106f, rectangle.right, 0f)
        assertEquals(64f, rectangle.bottom, 0f)
    }

    @Test
    fun negativeInsetIsRejectedInsteadOfExpandingTheRing() {
        val outline = Outline.Rectangle(Rect(0f, 0f, 48f, 48f))

        val exception = assertThrows(IllegalArgumentException::class.java) {
            outline.insetForStatForgeFocus(-1f)
        }

        assertEquals("Focus ring inset must not be negative", exception.message)
    }

    @Test
    fun roundedInsetPreservesConnectedCornerGeometry() {
        val shape = RoundedCornerShape(
            topStart = 12.dp,
            topEnd = 8.dp,
            bottomEnd = 12.dp,
            bottomStart = 8.dp,
        )
        val outline = shape.createOutline(
            size = Size(120f, 48f),
            layoutDirection = LayoutDirection.Ltr,
            density = Density(density = 1f),
        )

        val inset = outline.insetForStatForgeFocus(4f)

        assertNotNull(inset)
        val rounded = inset as Outline.Rounded
        assertEquals(4f, rounded.roundRect.left, 0f)
        assertEquals(4f, rounded.roundRect.top, 0f)
        assertEquals(116f, rounded.roundRect.right, 0f)
        assertEquals(44f, rounded.roundRect.bottom, 0f)
        assertEquals(CornerRadius(8f), rounded.roundRect.topLeftCornerRadius)
        assertEquals(CornerRadius(4f), rounded.roundRect.topRightCornerRadius)
        assertEquals(CornerRadius(8f), rounded.roundRect.bottomRightCornerRadius)
        assertEquals(CornerRadius(4f), rounded.roundRect.bottomLeftCornerRadius)
    }

    @Test
    fun insetReturnsNullWhenTheRingCannotFitInsideBounds() {
        val outline = RoundedCornerShape(0.dp).createOutline(
            size = Size(8f, 8f),
            layoutDirection = LayoutDirection.Ltr,
            density = Density(density = 1f),
        )

        assertNull(outline.insetForStatForgeFocus(4f))
    }

    @Test
    fun genericOutlineIsRejectedInsteadOfUsingMisleadingBounds() {
        val path = Path().apply {
            moveTo(0f, 0f)
            lineTo(20f, 0f)
            lineTo(20f, 20f)
            close()
        }
        val outline = Outline.Generic(path)

        val exception = assertThrows(IllegalArgumentException::class.java) {
            outline.insetForStatForgeFocus(1f)
        }

        assertEquals(
            "StatForge focus indicators require a rectangular or rounded outline",
            exception.message,
        )
    }
}
