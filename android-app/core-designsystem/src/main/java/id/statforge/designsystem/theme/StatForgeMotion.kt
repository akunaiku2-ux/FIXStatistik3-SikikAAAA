package id.statforge.designsystem.theme

import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.material3.MotionScheme

/** Selects system-following, forced-reduced, or explicitly requested full-motion behavior. */
enum class StatForgeMotionPreference {
    SYSTEM,
    REDUCED,
    FULL,
}

/** Resolves against the current system value on every call instead of capturing it once. */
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

    /** Supplies the root Material theme as well as the semantic aliases. */
    fun material(reduced: Boolean): MotionScheme = if (reduced) ReducedMotionScheme else expressive

    fun material(preference: StatForgeMotionPreference, systemReduced: Boolean): MotionScheme =
        material(preference.isReduced(systemReduced))

    companion object {
        val Default = StatForgeMotion()
    }
}

private object ReducedMotionScheme : MotionScheme {
    override fun <T> defaultSpatialSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> fastSpatialSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> slowSpatialSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> defaultEffectsSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> fastEffectsSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> slowEffectsSpec(): FiniteAnimationSpec<T> = snap()
}
