package com.bauply.musicplayer.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bauply.musicplayer.data.ThemeMode
import com.bauply.musicplayer.viewmodel.PlayerUiState

@Composable
fun SettingsScreen(
    state: PlayerUiState,
    onBack: () -> Unit,
    onTheme: (ThemeMode) -> Unit,
) {
    val colors = bauplyColors()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg)
            .statusBarsPadding()
            .navigationBarsPadding()
            .padding(horizontal = 20.dp),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 8.dp, bottom = 24.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Box(
                modifier = Modifier
                    .size(42.dp)
                    .clip(CircleShape)
                    .border(1.dp, colors.line, CircleShape)
                    .background(colors.surface)
                    .clickable(onClick = onBack),
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Volver", tint = colors.text)
            }
            Text(
                text = "Configuración",
                color = colors.text,
                fontSize = 18.sp,
                fontWeight = FontWeight.ExtraBold,
            )
            Box(modifier = Modifier.size(42.dp))
        }

        Text(
            text = "APARIENCIA",
            color = colors.muted,
            fontSize = 12.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 0.6.sp,
            modifier = Modifier.padding(bottom = 10.dp),
        )
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ThemeChip(
                label = "Claro",
                active = state.settings.theme == ThemeMode.Light,
                onClick = { onTheme(ThemeMode.Light) },
            )
            ThemeChip(
                label = "Oscuro",
                active = state.settings.theme == ThemeMode.Dark,
                onClick = { onTheme(ThemeMode.Dark) },
            )
        }

        Text(
            text = "AUDIO",
            color = colors.muted,
            fontSize = 12.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 0.6.sp,
            modifier = Modifier.padding(top = 28.dp, bottom = 10.dp),
        )
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .border(1.dp, colors.line, RoundedCornerShape(16.dp))
                .background(colors.surface)
                .padding(16.dp),
        ) {
            Text(
                text = "Volumen actual",
                color = colors.text,
                fontWeight = FontWeight.SemiBold,
            )
            Text(
                text = "${(state.settings.volume * 100).toInt()}% (ajústalo en el reproductor)",
                color = colors.muted,
                modifier = Modifier.padding(top = 4.dp),
            )
        }

        Text(
            text = "METADATA",
            color = colors.muted,
            fontSize = 12.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 0.6.sp,
            modifier = Modifier.padding(top = 28.dp, bottom = 10.dp),
        )
        Text(
            text = "En móvil no se editan tags. Solo lectura de título, artista y portada embebida.",
            color = colors.muted,
            fontSize = 14.sp,
            lineHeight = 20.sp,
        )
    }
}

@Composable
private fun ThemeChip(
    label: String,
    active: Boolean,
    onClick: () -> Unit,
) {
    val colors = bauplyColors()
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .border(
                width = 1.dp,
                color = if (active) colors.accent else colors.line,
                shape = RoundedCornerShape(999.dp),
            )
            .background(if (active) colors.accent else colors.surface)
            .clickable(onClick = onClick)
            .padding(horizontal = 18.dp, vertical = 10.dp),
    ) {
        Text(
            text = label,
            color = if (active) androidx.compose.ui.graphics.Color(0xFF121212) else colors.text,
            fontWeight = FontWeight.Bold,
        )
    }
}
