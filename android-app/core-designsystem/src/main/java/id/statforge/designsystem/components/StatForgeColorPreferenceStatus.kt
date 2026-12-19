package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.ColorFallbackReason
import id.statforge.designsystem.theme.ColorResolution
import id.statforge.designsystem.theme.LocalStatForgeColorResolution
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography
import id.statforge.designsystem.theme.ResolvedColorSource

/**
 * Exposes the resolved color preference for a settings or preference-detail surface.
 * The theme root does not insert this UI automatically; the owning shell chooses its placement.
 */
@Composable
fun StatForgeColorPreferenceStatus(
    modifier: Modifier = Modifier,
    resolution: ColorResolution = LocalStatForgeColorResolution.current,
) {
    val typography = LocalStatForgeTypography.current
    val spacing = LocalStatForgeSpacing.current
    Column(modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
        Text(
            text = stringResource(
                if (resolution.isFallback) {
                    R.string.statforge_color_status_fallback_title
                } else {
                    R.string.statforge_color_status_honored_title
                },
            ),
            style = typography.section,
            softWrap = true,
        )
        Text(
            text = stringResource(colorPreferenceStatusMessage(resolution)),
            style = typography.body,
            softWrap = true,
            modifier = Modifier.padding(top = spacing.sm),
        )
        if (resolution.request.highContrast) {
            Text(
                text = stringResource(
                    if (resolution.highContrastHonored) {
                        R.string.statforge_color_status_high_contrast_honored
                    } else {
                        R.string.statforge_color_status_high_contrast_not_honored
                    },
                ),
                style = typography.metadata,
                softWrap = true,
                modifier = Modifier.padding(top = spacing.sm),
            )
        }
    }
}

internal fun colorPreferenceStatusMessage(resolution: ColorResolution): Int {
    if (resolution.isFallback) {
        return when (resolution.fallbackReason) {
            ColorFallbackReason.DYNAMIC_UNSUPPORTED ->
                R.string.statforge_color_status_unsupported_message
            ColorFallbackReason.DYNAMIC_UNAVAILABLE ->
                R.string.statforge_color_status_unavailable_message
            ColorFallbackReason.HIGH_CONTRAST_UNAVAILABLE ->
                R.string.statforge_color_status_high_contrast_unavailable_message
            ColorFallbackReason.CONTRAST_REJECTED ->
                R.string.statforge_color_status_rejected_message
            ColorFallbackReason.NONE -> error("A fallback resolution requires a fallback reason")
        }
    }
    return when (resolution.source) {
        ResolvedColorSource.DYNAMIC -> R.string.statforge_color_status_dynamic_message
        ResolvedColorSource.ACADEMIC -> R.string.statforge_color_status_academic_message
        ResolvedColorSource.ACADEMIC_FALLBACK -> error("Fallback source requires a fallback reason")
    }
}
