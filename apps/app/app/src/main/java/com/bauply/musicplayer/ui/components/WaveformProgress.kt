package com.bauply.musicplayer.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import com.bauply.musicplayer.ui.bauplyColors
import kotlin.math.abs
import kotlin.random.Random

@Composable
fun WaveformProgress(
    seed: String,
    progress: Float,
    onSeekRatio: (Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = bauplyColors()
    val bars = remember(seed) {
        val rng = Random(seed.hashCode().toLong())
        List(48) {
            0.25f + abs(rng.nextFloat()) * 0.75f
        }
    }

    Canvas(
        modifier = modifier
            .fillMaxWidth()
            .height(56.dp)
            .pointerInput(Unit) {
                detectTapGestures { offset ->
                    val ratio = (offset.x / size.width).coerceIn(0f, 1f)
                    onSeekRatio(ratio)
                }
            },
    ) {
        val barCount = bars.size
        val gap = 3.dp.toPx()
        val barWidth = ((size.width - gap * (barCount - 1)) / barCount).coerceAtLeast(2f)
        val progressX = size.width * progress.coerceIn(0f, 1f)

        bars.forEachIndexed { index, amp ->
            val x = index * (barWidth + gap)
            val h = size.height * amp
            val y = (size.height - h) / 2f
            val filled = x + barWidth <= progressX
            drawRoundRect(
                color = if (filled) colors.accent else colors.waveTrack,
                topLeft = Offset(x, y),
                size = Size(barWidth, h),
                cornerRadius = CornerRadius(barWidth / 2f, barWidth / 2f),
            )
        }
    }
}
