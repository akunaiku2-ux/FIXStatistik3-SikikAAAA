package id.statforge.designsystem.theme

import androidx.compose.material3.ColorScheme

/** A complete Material scheme and its matching StatForge extension roles. */
data class ResolvedColors(
    val colorScheme: ColorScheme,
    val extensions: StatForgeColorTokens,
)
