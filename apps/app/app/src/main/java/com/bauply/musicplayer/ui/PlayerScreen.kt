package com.bauply.musicplayer.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.FavoriteBorder
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Repeat
import androidx.compose.material.icons.filled.Shuffle
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.SkipPrevious
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bauply.musicplayer.ui.components.CoverArt
import com.bauply.musicplayer.ui.components.WaveformProgress
import com.bauply.musicplayer.viewmodel.PlayerUiState

/** Breakpoint alineado con desktop: &lt; 500 → bleed; ≥ 500 → cuadrado centrado. */
private val CoverBreakpoint = 500.dp
private val CoverPad = 24.dp
private val CoverRadiusWide = 20.dp

@Composable
fun PlayerScreen(
    state: PlayerUiState,
    onBack: () -> Unit,
    onToggleFavorite: () -> Unit,
    onTogglePlay: () -> Unit,
    onPrev: () -> Unit,
    onNext: () -> Unit,
    onSeek: (Long) -> Unit,
    onToggleShuffle: () -> Unit,
    onToggleRepeat: () -> Unit,
) {
    val colors = bauplyColors()
    val track = state.currentIndex?.let { state.tracks.getOrNull(it) }

    if (track == null) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(colors.bg)
                .statusBarsPadding()
                .padding(20.dp),
        ) {
            Text("No hay pista seleccionada.", color = colors.text)
            Text(
                text = "Ir a biblioteca",
                color = colors.accent,
                fontWeight = FontWeight.Bold,
                modifier = Modifier
                    .padding(top = 16.dp)
                    .clickable(onClick = onBack),
            )
        }
        return
    }

    val favorite = track.id in state.settings.favoriteIds
    val duration = state.durationMs.takeIf { it > 0 } ?: track.durationMs
    val position = if (state.scrubbing) state.scrubPositionMs else state.positionMs
    val progress = if (duration > 0) (position.toFloat() / duration.toFloat()) else 0f

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg),
    ) {
        BoxWithConstraints(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth(),
        ) {
            val narrow = maxWidth < CoverBreakpoint
            if (narrow) {
                CoverArt(
                    coverBytes = track.coverBytes,
                    modifier = Modifier.fillMaxSize(),
                    corner = 0.dp,
                    contentDescription = track.title,
                    placeholderIconSize = 72.dp,
                )
                CoverFadeOverlay(bg = colors.bg)
            } else {
                val side = (maxWidth - CoverPad * 2)
                    .coerceAtMost(maxHeight - CoverPad * 2)
                    .coerceAtLeast(64.dp)
                Box(
                    modifier = Modifier.fillMaxSize(),
                    contentAlignment = Alignment.Center,
                ) {
                    CoverArt(
                        coverBytes = track.coverBytes,
                        size = side,
                        corner = CoverRadiusWide,
                        contentDescription = track.title,
                    )
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .statusBarsPadding()
                    .padding(horizontal = 16.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                RoundIconButton(onClick = onBack) {
                    Icon(
                        Icons.AutoMirrored.Filled.ArrowBack,
                        contentDescription = "Volver",
                        tint = colors.text,
                    )
                }
                RoundIconButton(onClick = onToggleFavorite) {
                    Icon(
                        imageVector = if (favorite) Icons.Filled.Favorite else Icons.Filled.FavoriteBorder,
                        contentDescription = if (favorite) "Quitar de favoritos" else "Añadir a favoritos",
                        tint = if (favorite) colors.accent else colors.text,
                    )
                }
            }
        }

        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .fillMaxHeight()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Text(
                text = track.title,
                color = colors.text,
                fontSize = 22.sp,
                fontWeight = FontWeight.ExtraBold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = track.artist.ifBlank { "Artista desconocido" },
                color = colors.muted,
                fontSize = 15.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(top = 6.dp),
            )

            WaveformProgress(
                seed = track.id,
                progress = progress,
                onSeekRatio = { ratio ->
                    if (duration > 0) onSeek((ratio * duration).toLong())
                },
                modifier = Modifier.padding(top = 20.dp),
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 8.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(formatDuration(position), color = colors.muted, fontSize = 12.sp)
                Text(formatDuration(duration), color = colors.muted, fontSize = 12.sp)
            }

            Row(
                modifier = Modifier.padding(top = 24.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                Icon(
                    Icons.Filled.Shuffle,
                    contentDescription = "Aleatorio",
                    tint = if (state.settings.shuffle) colors.accent else colors.muted,
                    modifier = Modifier
                        .size(36.dp)
                        .clickable(onClick = onToggleShuffle)
                        .padding(6.dp),
                )
                Box(
                    modifier = Modifier
                        .size(48.dp)
                        .clip(CircleShape)
                        .border(1.dp, colors.line, CircleShape)
                        .clickable(onClick = onPrev),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Filled.SkipPrevious, contentDescription = "Anterior", tint = colors.text)
                }
                Box(
                    modifier = Modifier
                        .size(68.dp)
                        .clip(CircleShape)
                        .background(colors.playBg)
                        .clickable(onClick = onTogglePlay),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = if (state.playing) Icons.Filled.Pause else Icons.Filled.PlayArrow,
                        contentDescription = if (state.playing) "Pausa" else "Play",
                        tint = colors.playFg,
                        modifier = Modifier.size(32.dp),
                    )
                }
                Box(
                    modifier = Modifier
                        .size(48.dp)
                        .clip(CircleShape)
                        .border(1.dp, colors.line, CircleShape)
                        .clickable(onClick = onNext),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Filled.SkipNext, contentDescription = "Siguiente", tint = colors.text)
                }
                Icon(
                    Icons.Filled.Repeat,
                    contentDescription = "Repetir",
                    tint = if (state.settings.repeat) colors.accent else colors.muted,
                    modifier = Modifier
                        .size(36.dp)
                        .clickable(onClick = onToggleRepeat)
                        .padding(6.dp),
                )
            }

            Spacer(modifier = Modifier.size(8.dp))
        }
    }
}

@Composable
private fun CoverFadeOverlay(bg: Color) {
    val transparent = bg.copy(alpha = 0f)
    val mid = bg.copy(alpha = 0.55f)
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    colorStops = arrayOf(
                        0.0f to transparent,
                        0.42f to transparent,
                        0.72f to mid,
                        1.0f to bg,
                    ),
                ),
            ),
    )
}

@Composable
private fun RoundIconButton(
    onClick: () -> Unit,
    content: @Composable () -> Unit,
) {
    val colors = bauplyColors()
    Box(
        modifier = Modifier
            .size(40.dp)
            .clip(CircleShape)
            .background(colors.surface2.copy(alpha = 0.92f))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
        content = { content() },
    )
}
