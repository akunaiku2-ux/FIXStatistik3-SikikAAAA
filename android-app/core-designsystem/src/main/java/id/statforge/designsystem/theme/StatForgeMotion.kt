package id.statforge.designsystem.theme

import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.material3.MotionScheme

enum class StatForgeMotionPreference {
    SYSTEM,
    REDUCED,
    FULL,
}

fun StatForgeMotionPreference.isReduced(systemReduced: Boolean): Boolean = when (this) {
    StatForgeMotionPreference.SYSTEM -> systemReduced
    StatForgeMotionPreference.REDUCED -> true
    StatForgeMotionPreference.FULL -> false
}

/** Semantic aliases resolve on every call; no reduced-motion value is captured in a forgotten remember. */
class StatForgeMotion(
    val expressive: MotionScheme = MotionScheme.expressive(),
    val standard: MotionScheme = MotionScheme.standard(),
) {
    fun <T> defaultSpatial(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else expressive.defaultSpatialSpec()

    fun <T> fastSpatial(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else expressive.fastSpatialSpec()

    fun <T> slowSpatial(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else expressive.slowSpatialSpec()

    fun <T> defaultEffects(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else expressive.defaultEffectsSpec()

    fun <T> fastEffects(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else expressive.fastEffectsSpec()

    fun <T> slowEffects(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else expressive.slowEffectsSpec()

    fun <T> utilitarianSpatial(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else standard.defaultSpatialSpec()

    fun <T> utilitarianEffects(reduced: Boolean): FiniteAnimationSpec<T> =
        if (reduced) snap() else standard.defaultEffectsSpec()

    companion object {
        val Default = StatForgeMotion()
    }
}
