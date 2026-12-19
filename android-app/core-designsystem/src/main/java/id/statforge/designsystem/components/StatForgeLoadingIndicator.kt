package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import id.statforge.core.designsystem.R
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeReducedMotion
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography
import androidx.compose.foundation.layout.padding

/**
 * The only file that opts in to Material's expressive LoadingIndicator.
 * Null means genuinely indeterminate; a determinate value must already be normalized by the gateway.
 */
@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun StatForgeLoadingIndicator(
    progress: NormalizedProgress?,
    modifier: Modifier = Modifier,
    label: String? = null,
    indeterminateLabel: String? = null,
    reducedMotion: Boolean? = null,
) {
    val reduced = reducedMotion ?: LocalStatForgeReducedMotion.current
    val colors = LocalStatForgeColors.current.colorScheme
    val typography = LocalStatForgeTypography.current
    val resolvedIndeterminateLabel = indeterminateLabel
        ?: stringResource(R.string.statforge_loading_indeterminate)
    val visibleLabel = label ?: if (progress == null) {
        resolvedIndeterminateLabel
    } else {
        stringResource(
            R.string.statforge_progress_percent,
            (progress.value * 100).toInt(),
        )
    }
    Column(modifier.padding(top = LocalStatForgeSpacing.current.xs)) {
        Text(visibleLabel, style = typography.bodyCompact, softWrap = true)
        if (reduced) {
            if (progress != null) {
                LinearProgressIndicator(
                    progress = { progress.value },
                    modifier = Modifier
                        .fillMaxWidth()
                        .semantics { contentDescription = visibleLabel },
                    color = colors.primary,
                    trackColor = colors.surfaceContainerHighest,
                )
            }
            // Unknown duration remains explicit text; no decorative infinite animation is started.
        } else if (progress != null) {
            LoadingIndicator(
                progress = { progress.value },
                modifier = Modifier.semantics { contentDescription = visibleLabel },
                color = colors.primary,
            )
        } else {
            LoadingIndicator(
                modifier = Modifier.semantics { contentDescription = visibleLabel },
                color = colors.primary,
            )
        }
    }
}
