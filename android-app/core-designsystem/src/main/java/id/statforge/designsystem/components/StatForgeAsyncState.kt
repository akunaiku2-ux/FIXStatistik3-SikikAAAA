package id.statforge.designsystem.components

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import id.statforge.designsystem.theme.LocalStatForgeColors
import id.statforge.designsystem.theme.LocalStatForgeShapes
import id.statforge.designsystem.theme.LocalStatForgeSpacing
import id.statforge.designsystem.theme.LocalStatForgeTypography
import id.statforge.designsystem.theme.ResolvedColors

/** All asynchronous presentations are explicit; no state is inferred from a color or raw exception. */
enum class StatForgeAsyncStatus(val symbol: String) {
    INITIAL_LOADING("…"),
    REFRESHING("↻"),
    SUCCESS("OK"),
    EMPTY("0"),
    NO_MATCH("?"),
    ERROR("!"),
    REFRESH_ERROR("!"),
    OFFLINE_CACHE("↯"),
    CANCELED("×"),
    PARTIAL_SUCCESS("±"),
    ENGINE_UNAVAILABLE("!"),
}

/**
 * Presents an explicit async state without inferring meaning from color alone.
 * Only status copy joins the polite live region, not progress ticks or action labels.
 */
@Composable
fun StatForgeAsyncStatePanel(
    status: StatForgeAsyncStatus,
    title: String,
    message: String,
    modifier: Modifier = Modifier,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
    progress: NormalizedProgress? = null,
    reducedMotion: Boolean? = null,
) {
    require((actionLabel == null) == (onAction == null)) {
        "An async action requires both a localized label and a real callback"
    }
    val colors = LocalStatForgeColors.current
    val typography = LocalStatForgeTypography.current
    val (container, content) = statusColors(status, colors)
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = LocalStatForgeShapes.current.medium,
        color = container,
        contentColor = content,
        border = statForgePanelBorder(colors),
    ) {
        Column(Modifier.padding(LocalStatForgeSpacing.current.lg)) {
            // Announce status copy, not every progress tick or action-label change.
            Column(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
                Text(
                    text = "${status.symbol} $title",
                    style = typography.section,
                    softWrap = true,
                )
                Text(
                    text = message,
                    style = typography.body,
                    softWrap = true,
                    modifier = Modifier.padding(top = LocalStatForgeSpacing.current.sm),
                )
            }
            if (status == StatForgeAsyncStatus.INITIAL_LOADING ||
                status == StatForgeAsyncStatus.REFRESHING
            ) {
                StatForgeLoadingIndicator(
                    progress = progress,
                    reducedMotion = reducedMotion,
                )
            }
            if (actionLabel != null && onAction != null) {
                StatForgeButton(
                    label = actionLabel,
                    onClick = onAction,
                    modifier = Modifier.padding(top = LocalStatForgeSpacing.current.md),
                )
            }
        }
    }
}

/** Keeps valid content mounted and visible while a refresh failure or offline state is announced. */
@Composable
fun StatForgeStaleContent(
    status: StatForgeAsyncStatus,
    title: String,
    message: String,
    content: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    require(status == StatForgeAsyncStatus.REFRESH_ERROR || status == StatForgeAsyncStatus.OFFLINE_CACHE) {
        "Stale content wrapper is only for refresh-error or offline/cache states"
    }
    Column(modifier) {
        content()
        StatForgeAsyncStatePanel(
            status = status,
            title = title,
            message = message,
            actionLabel = actionLabel,
            onAction = onAction,
            modifier = Modifier.padding(top = LocalStatForgeSpacing.current.sm),
        )
    }
}

internal fun statusColors(
    status: StatForgeAsyncStatus,
    colors: ResolvedColors,
): Pair<Color, Color> {
    val scheme = colors.colorScheme
    val ext = colors.extensions
    return when (status) {
        StatForgeAsyncStatus.SUCCESS
        -> ext.successContainer to ext.onSuccessContainer
        StatForgeAsyncStatus.INITIAL_LOADING,
        StatForgeAsyncStatus.REFRESHING
        -> scheme.primaryContainer to scheme.onPrimaryContainer
        StatForgeAsyncStatus.ERROR,
        StatForgeAsyncStatus.REFRESH_ERROR,
        StatForgeAsyncStatus.ENGINE_UNAVAILABLE
        -> scheme.errorContainer to scheme.onErrorContainer
        StatForgeAsyncStatus.PARTIAL_SUCCESS
        -> ext.warningContainer to ext.onWarningContainer
        StatForgeAsyncStatus.EMPTY
        -> scheme.surfaceContainer to scheme.onSurface
        StatForgeAsyncStatus.NO_MATCH,
        StatForgeAsyncStatus.OFFLINE_CACHE,
        StatForgeAsyncStatus.CANCELED
        -> ext.missingContainer to ext.onMissingContainer
    }
}
