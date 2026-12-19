package id.statforge.designsystem.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color

/** Enumerated opaque pairs from the design language plus explicit Material-role aliases. */
object AcademicContrastPolicy {
    /** The 49 unique foreground/ground rows in design-language Section 4.4. */
    fun baselinePairs(colors: ResolvedColors): List<ContrastPair> {
        val scheme = colors.colorScheme
        val ext = colors.extensions
        val pairs = mutableListOf<ContrastPair>()
        pairs += text("onPrimary/primary", scheme.onPrimary, scheme.primary)
        pairs += text("onPrimaryContainer/primaryContainer", scheme.onPrimaryContainer, scheme.primaryContainer)
        pairs += text("onSecondary/secondary", scheme.onSecondary, scheme.secondary)
        pairs += text(
            "onSecondaryContainer/secondaryContainer",
            scheme.onSecondaryContainer,
            scheme.secondaryContainer,
        )
        pairs += text("onTertiary/tertiary", scheme.onTertiary, scheme.tertiary)
        pairs += text(
            "onTertiaryContainer/tertiaryContainer",
            scheme.onTertiaryContainer,
            scheme.tertiaryContainer,
        )
        pairs += text("onError/error", scheme.onError, scheme.error)
        pairs += text("onErrorContainer/errorContainer", scheme.onErrorContainer, scheme.errorContainer)
        pairs += text("onSuccess/success", ext.onSuccess, ext.success)
        pairs += text("onSuccessContainer/successContainer", ext.onSuccessContainer, ext.successContainer)
        pairs += text("onWarning/warning", ext.onWarning, ext.warning)
        pairs += text("onWarningContainer/warningContainer", ext.onWarningContainer, ext.warningContainer)
        pairs += reading("onBackground/background", scheme.onBackground, scheme.background)
        pairs += reading("onSurface/surface", scheme.onSurface, scheme.surface)
        pairs += text("onSurfaceVariant/surfaceVariant", scheme.onSurfaceVariant, scheme.surfaceVariant)
        pairs += text("inverseOnSurface/inverseSurface", scheme.inverseOnSurface, scheme.inverseSurface)
        pairs += text("onMissingContainer/missingContainer", ext.onMissingContainer, ext.missingContainer)
        pairs += graphic("missing/missingContainer", ext.missing, ext.missingContainer)
        pairs += text("disabledContent/disabledContainer", ext.disabledContent, ext.disabledContainer)
        pairs += graphic("chartAxis/chartBackground", ext.chartAxis, ext.chartBackground)
        pairs += text("primary/surface", scheme.primary, scheme.surface)
        pairs += text("secondary/surface", scheme.secondary, scheme.surface)
        pairs += text("tertiary/surface", scheme.tertiary, scheme.surface)
        pairs += text("error/surface", scheme.error, scheme.surface)
        pairs += text("success/surface", ext.success, scheme.surface)
        pairs += text("warning/surface", ext.warning, scheme.surface)
        pairs += text("onSurfaceVariant/surface", scheme.onSurfaceVariant, scheme.surface)
        pairs += graphic("outline/surface", scheme.outline, scheme.surface)
        pairs += containerPairs(scheme)
        ext.series.forEachIndexed { index, series ->
            pairs += graphic("series${index + 1}/chartBackground", series, ext.chartBackground)
        }
        return pairs
    }

    /** Material roles not listed in the 49-row StatForge baseline, with explicit APP aliases. */
    fun supplementalPairs(colors: ResolvedColors): List<ContrastPair> {
        val scheme = colors.colorScheme
        val pairs = mutableListOf(
            supplementalText("inversePrimary/inverseSurface", scheme.inversePrimary, scheme.inverseSurface),
        )
        pairs += fixedPairs(
            "primary",
            scheme.primaryFixed,
            scheme.primaryFixedDim,
            scheme.onPrimaryFixed,
            scheme.onPrimaryFixedVariant,
        )
        pairs += fixedPairs(
            "secondary",
            scheme.secondaryFixed,
            scheme.secondaryFixedDim,
            scheme.onSecondaryFixed,
            scheme.onSecondaryFixedVariant,
        )
        pairs += fixedPairs(
            "tertiary",
            scheme.tertiaryFixed,
            scheme.tertiaryFixedDim,
            scheme.onTertiaryFixed,
            scheme.onTertiaryFixedVariant,
        )
        listOf("surfaceBright" to scheme.surfaceBright, "surfaceDim" to scheme.surfaceDim)
            .forEach { (name, ground) ->
                pairs += supplementalReading("onSurface/$name", scheme.onSurface, ground)
                pairs += supplementalText("onSurfaceVariant/$name", scheme.onSurfaceVariant, ground)
                pairs += supplementalGraphic("outline/$name", scheme.outline, ground)
            }
        return pairs
    }

    /** Actual opaque boundaries used by basic components on standard/Academic grounds. */
    fun componentBoundaryPairs(colors: ResolvedColors): List<ContrastPair> {
        val scheme = colors.colorScheme
        val ext = colors.extensions
        return listOf(
            graphic("outline/primaryContainer", scheme.outline, scheme.primaryContainer),
            graphic("outline/errorContainer", scheme.outline, scheme.errorContainer),
            graphic("outline/warningContainer", scheme.outline, ext.warningContainer),
            graphic("outline/successContainer", scheme.outline, ext.successContainer),
            graphic("outline/missingContainer", scheme.outline, ext.missingContainer),
        )
    }

    /** The inner/outer pair and the best ring on each of the 24 specified adjacent grounds. */
    fun focusPairs(colors: ResolvedColors): List<ContrastPair> {
        val ext = colors.extensions
        val pairs = mutableListOf(
            ContrastPair(
                name = "focusInner/focusOuter",
                foreground = ext.focusInner,
                background = ext.focusOuter,
                minimum = ColorContrast.GRAPHICAL,
                family = ContrastFamily.FOCUS,
            ),
        )
        focusGrounds(colors).forEach { (name, ground) ->
            pairs += bestFocusPair(name, ext.focusInner, ext.focusOuter, ground)
        }
        return pairs
    }

    /** Focus checks for the two supplemental Material surface aliases. */
    fun supplementalFocusPairs(colors: ResolvedColors): List<ContrastPair> {
        val scheme = colors.colorScheme
        val ext = colors.extensions
        return listOf("surfaceBright" to scheme.surfaceBright, "surfaceDim" to scheme.surfaceDim)
            .map { (name, ground) -> bestFocusPair(name, ext.focusInner, ext.focusOuter, ground) }
    }

    fun focusGrounds(colors: ResolvedColors): List<Pair<String, Color>> {
        val scheme = colors.colorScheme
        val ext = colors.extensions
        return listOf(
            "background" to scheme.background,
            "surface" to scheme.surface,
            "surfaceVariant" to scheme.surfaceVariant,
            "surfaceContainerLowest" to scheme.surfaceContainerLowest,
            "surfaceContainerLow" to scheme.surfaceContainerLow,
            "surfaceContainer" to scheme.surfaceContainer,
            "surfaceContainerHigh" to scheme.surfaceContainerHigh,
            "surfaceContainerHighest" to scheme.surfaceContainerHighest,
            "inverseSurface" to scheme.inverseSurface,
            "primary" to scheme.primary,
            "primaryContainer" to scheme.primaryContainer,
            "secondary" to scheme.secondary,
            "secondaryContainer" to scheme.secondaryContainer,
            "tertiary" to scheme.tertiary,
            "tertiaryContainer" to scheme.tertiaryContainer,
            "error" to scheme.error,
            "errorContainer" to scheme.errorContainer,
            "success" to ext.success,
            "successContainer" to ext.successContainer,
            "warning" to ext.warning,
            "warningContainer" to ext.warningContainer,
            "missingContainer" to ext.missingContainer,
            "disabledContainer" to ext.disabledContainer,
            "chartBackground" to ext.chartBackground,
        )
    }

    fun focusGroundReports(colors: ResolvedColors): List<FocusGroundReport> =
        focusGrounds(colors).map { (name, ground) ->
            val ext = colors.extensions
            FocusGroundReport(
                ground = name,
                innerRatio = ColorContrast.ratio(ext.focusInner, ground),
                outerRatio = ColorContrast.ratio(ext.focusOuter, ground),
            )
        }

    /** Similar-luminance series pairs are diagnostics, never a passing contrast matrix. */
    fun seriesDiagnostics(colors: ResolvedColors): List<SeriesContrastDiagnostic> {
        val series = colors.extensions.series
        return series.indices.flatMap { first ->
            (first + 1 until series.size).map { second ->
                SeriesContrastDiagnostic(
                    firstSeries = first + 1,
                    secondSeries = second + 1,
                    ratio = ColorContrast.ratio(series[first], series[second]),
                )
            }
        }
    }

    fun allRequiredPairs(colors: ResolvedColors): List<ContrastPair> =
        baselinePairs(colors) + supplementalPairs(colors) + componentBoundaryPairs(colors) +
            focusPairs(colors) + supplementalFocusPairs(colors)

    fun failures(colors: ResolvedColors): List<ContrastPair> =
        allRequiredPairs(colors).filterNot { it.passes }

    private fun containerPairs(scheme: ColorScheme): List<ContrastPair> {
        val containers = listOf(
            "surfaceContainerLowest" to scheme.surfaceContainerLowest,
            "surfaceContainerLow" to scheme.surfaceContainerLow,
            "surfaceContainer" to scheme.surfaceContainer,
            "surfaceContainerHigh" to scheme.surfaceContainerHigh,
            "surfaceContainerHighest" to scheme.surfaceContainerHighest,
        )
        return containers.flatMap { (name, ground) ->
            listOf(
                reading("onSurface/$name", scheme.onSurface, ground),
                text("onSurfaceVariant/$name", scheme.onSurfaceVariant, ground),
                graphic("outline/$name", scheme.outline, ground),
            )
        }
    }

    private fun fixedPairs(
        name: String,
        fixed: Color,
        fixedDim: Color,
        onFixed: Color,
        onFixedVariant: Color,
    ): List<ContrastPair> {
        val role = name.replaceFirstChar { it.uppercase() }
        return listOf(
            supplementalText("on${role}Fixed/${name}Fixed", onFixed, fixed),
            supplementalText("on${role}Fixed/${name}FixedDim", onFixed, fixedDim),
            supplementalText("on${role}FixedVariant/${name}Fixed", onFixedVariant, fixed),
            supplementalText("on${role}FixedVariant/${name}FixedDim", onFixedVariant, fixedDim),
        )
    }

    private fun bestFocusPair(name: String, inner: Color, outer: Color, ground: Color): ContrastPair {
        val innerRatio = ColorContrast.ratio(inner, ground)
        val outerRatio = ColorContrast.ratio(outer, ground)
        return ContrastPair(
            name = "bestFocusRing/$name",
            foreground = if (innerRatio >= outerRatio) inner else outer,
            background = ground,
            minimum = ColorContrast.GRAPHICAL,
            family = ContrastFamily.FOCUS,
        )
    }

    private fun text(name: String, foreground: Color, background: Color) =
        ContrastPair(name, foreground, background, ColorContrast.NORMAL_TEXT, ContrastFamily.BASELINE)

    private fun reading(name: String, foreground: Color, background: Color) =
        ContrastPair(name, foreground, background, ColorContrast.PRIMARY_READING, ContrastFamily.BASELINE)

    private fun graphic(name: String, foreground: Color, background: Color) =
        ContrastPair(name, foreground, background, ColorContrast.GRAPHICAL, ContrastFamily.BASELINE)

    private fun supplementalText(name: String, foreground: Color, background: Color) =
        ContrastPair(
            name,
            foreground,
            background,
            ColorContrast.NORMAL_TEXT,
            ContrastFamily.SUPPLEMENTAL_MATERIAL,
        )

    private fun supplementalReading(name: String, foreground: Color, background: Color) =
        ContrastPair(
            name,
            foreground,
            background,
            ColorContrast.PRIMARY_READING,
            ContrastFamily.SUPPLEMENTAL_MATERIAL,
        )

    private fun supplementalGraphic(name: String, foreground: Color, background: Color) =
        ContrastPair(
            name,
            foreground,
            background,
            ColorContrast.GRAPHICAL,
            ContrastFamily.SUPPLEMENTAL_MATERIAL,
        )
}

/** Preserves both focus-ring ratios on one ground so neither candidate is hidden by selection. */
data class FocusGroundReport(
    val ground: String,
    val innerRatio: Double,
    val outerRatio: Double,
) {
    val bestRatio: Double get() = maxOf(innerRatio, outerRatio)
}

/** Similar-series ratios are diagnostics, never proof that color alone encodes statistical meaning. */
data class SeriesContrastDiagnostic(
    val firstSeries: Int,
    val secondSeries: Int,
    val ratio: Double,
)
