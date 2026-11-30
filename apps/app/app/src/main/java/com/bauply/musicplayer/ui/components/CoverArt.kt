package com.bauply.musicplayer.ui.components

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.MusicNote
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.bauply.musicplayer.ui.bauplyColors

@Composable
fun CoverArt(
    coverBytes: ByteArray?,
    size: Dp,
    corner: Dp = 16.dp,
    contentDescription: String? = null,
) {
    CoverArt(
        coverBytes = coverBytes,
        modifier = Modifier.size(size),
        corner = corner,
        contentDescription = contentDescription,
        placeholderIconSize = size * 0.4f,
    )
}

@Composable
fun CoverArt(
    coverBytes: ByteArray?,
    modifier: Modifier = Modifier,
    corner: Dp = 0.dp,
    contentDescription: String? = null,
    placeholderIconSize: Dp = 72.dp,
) {
    val colors = bauplyColors()
    val bitmap = remember(coverBytes) {
        coverBytes?.let { bytes ->
            runCatching {
                BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()
            }.getOrNull()
        }
    }

    Box(
        modifier = modifier
            .clip(RoundedCornerShape(corner))
            .background(colors.surface),
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = contentDescription,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Icon(
                imageVector = Icons.Filled.MusicNote,
                contentDescription = contentDescription,
                tint = colors.muted,
                modifier = Modifier.size(placeholderIconSize),
            )
        }
    }
}
