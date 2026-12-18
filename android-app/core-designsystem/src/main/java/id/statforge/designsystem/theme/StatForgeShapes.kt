package id.statforge.designsystem.theme

import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Shapes
import androidx.compose.ui.unit.dp

/** Single shape owner, including the limited connected-control geometry. */
class StatForgeShapes(
    val square: CornerBasedShape = RoundedCornerShape(SquareCorner),
    val small: CornerBasedShape = RoundedCornerShape(SmallCorner),
    val medium: CornerBasedShape = RoundedCornerShape(MediumCorner),
    val large: CornerBasedShape = RoundedCornerShape(LargeCorner),
    val sheet: CornerBasedShape = RoundedCornerShape(
        topStart = SheetCorner,
        topEnd = SheetCorner,
        bottomEnd = SquareCorner,
        bottomStart = SquareCorner,
    ),
    val pill: CornerBasedShape = RoundedCornerShape(PillCorner),
) {
    /** All Material slots alias reviewed StatForge shapes; no implicit Material scale leaks in. */
    val material: Shapes = Shapes(
        extraSmall = small,
        small = small,
        medium = medium,
        large = large,
        extraLarge = sheet,
        largeIncreased = large,
        extraLargeIncreased = sheet,
        extraExtraLarge = sheet,
    )

    fun connected(index: Int, count: Int, pillPreferred: Boolean = false): CornerBasedShape {
        require(count > 0) { "count must be positive" }
        require(index in 0 until count) { "index must be in 0 until count" }
        val outer = if (pillPreferred) PillCorner else MediumCorner
        val inner = SmallCorner
        val startOuter = index == 0
        val endOuter = index == count - 1
        return RoundedCornerShape(
            topStart = if (startOuter) outer else inner,
            topEnd = if (endOuter) outer else inner,
            bottomEnd = if (endOuter) outer else inner,
            bottomStart = if (startOuter) outer else inner,
        )
    }

    companion object {
        val SquareCorner: CornerSize = CornerSize(0.dp)
        val SmallCorner: CornerSize = CornerSize(8.dp)
        val MediumCorner: CornerSize = CornerSize(12.dp)
        val LargeCorner: CornerSize = CornerSize(16.dp)
        val SheetCorner: CornerSize = CornerSize(28.dp)
        val PillCorner: CornerSize = CornerSize(50)

        // Default arguments read these corners, so every corner must initialize first.
        val Default = StatForgeShapes()
    }
}
