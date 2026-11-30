package com.bauply.musicplayer.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import com.bauply.musicplayer.data.ThemeMode

@Immutable
data class BauplyPalette(
    val bg: Color,
    val surface: Color,
    val surface2: Color,
    val text: Color,
    val muted: Color,
    val accent: Color,
    val line: Color,
    val waveTrack: Color,
    val playBg: Color,
    val playFg: Color,
    val rowSelected: Color,
)

val LightBauply = BauplyPalette(
    bg = Color(0xFFE5E4E2),
    surface = Color(0xFFF5F4F2),
    surface2 = Color(0xFFFFFFFF),
    text = Color(0xFF121212),
    muted = Color(0xFF787878),
    accent = Color(0xFFE8A75D),
    line = Color(0xFFD2D0CC),
    waveTrack = Color(0xFFBAB8B4),
    playBg = Color(0xFF121212),
    playFg = Color(0xFFFFFFFF),
    rowSelected = Color(0xFFF2E6D1),
)

val DarkBauply = BauplyPalette(
    bg = Color(0xFF161514),
    surface = Color(0xFF242220),
    surface2 = Color(0xFF302D2A),
    text = Color(0xFFF2F0EC),
    muted = Color(0xFF9A9690),
    accent = Color(0xFFE8A75D),
    line = Color(0xFF3A3734),
    waveTrack = Color(0xFF58544E),
    playBg = Color(0xFFF2F0EC),
    playFg = Color(0xFF121212),
    rowSelected = Color(0xFF3A2E20),
)

val LocalBauplyPalette = staticCompositionLocalOf { LightBauply }

fun paletteFor(mode: ThemeMode): BauplyPalette =
    when (mode) {
        ThemeMode.Dark -> DarkBauply
        ThemeMode.Light -> LightBauply
    }

@Composable
fun BauplyTheme(
    mode: ThemeMode,
    content: @Composable () -> Unit,
) {
    val palette = paletteFor(mode)
    val colorScheme = if (mode == ThemeMode.Dark) {
        darkColorScheme(
            primary = palette.accent,
            background = palette.bg,
            surface = palette.surface,
            onPrimary = Color(0xFF121212),
            onBackground = palette.text,
            onSurface = palette.text,
        )
    } else {
        lightColorScheme(
            primary = palette.accent,
            background = palette.bg,
            surface = palette.surface,
            onPrimary = Color(0xFF121212),
            onBackground = palette.text,
            onSurface = palette.text,
        )
    }

    CompositionLocalProvider(LocalBauplyPalette provides palette) {
        MaterialTheme(colorScheme = colorScheme, content = content)
    }
}

@Composable
fun bauplyColors(): BauplyPalette = LocalBauplyPalette.current
