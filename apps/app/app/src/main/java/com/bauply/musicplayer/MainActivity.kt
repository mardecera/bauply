package com.bauply.musicplayer

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.DocumentsContract
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContract
import androidx.activity.viewModels
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.bauply.musicplayer.data.Screen
import com.bauply.musicplayer.ui.BauplyTheme
import com.bauply.musicplayer.ui.LibraryScreen
import com.bauply.musicplayer.ui.PlayerScreen
import com.bauply.musicplayer.ui.SettingsScreen
import com.bauply.musicplayer.ui.bauplyColors
import com.bauply.musicplayer.viewmodel.PlayerViewModel

class MainActivity : ComponentActivity() {
    private val viewModel: PlayerViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            BauplyRoot(viewModel = viewModel)
        }
    }
}

@Composable
private fun BauplyRoot(viewModel: PlayerViewModel) {
    val state by viewModel.ui.collectAsStateWithLifecycle()

    val folderLauncher = rememberLauncherForActivityResult(
        contract = OpenMusicTreeContract(),
    ) { uri ->
        if (uri != null) {
            viewModel.onFolderPicked(uri)
        }
    }

    BauplyTheme(mode = state.settings.theme) {
        if (!state.ready) {
            val colors = bauplyColors()
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(colors.bg),
                contentAlignment = Alignment.Center,
            ) {
                CircularProgressIndicator(color = colors.accent)
            }
            return@BauplyTheme
        }

        when (state.screen) {
            Screen.Library -> LibraryScreen(
                state = state,
                onOpenFolder = {
                    folderLauncher.launch(null)
                },
                onPlayIndex = viewModel::playIndex,
                onOpenSettings = { viewModel.setScreen(Screen.Settings) },
                onOpenPlayer = { viewModel.setScreen(Screen.Player) },
            )
            Screen.Player -> PlayerScreen(
                state = state,
                onBack = { viewModel.setScreen(Screen.Library) },
                onToggleFavorite = viewModel::toggleFavorite,
                onTogglePlay = viewModel::togglePlay,
                onPrev = viewModel::playPrevious,
                onNext = viewModel::playNext,
                onSeek = viewModel::seekTo,
                onToggleShuffle = viewModel::toggleShuffle,
                onToggleRepeat = viewModel::toggleRepeat,
            )
            Screen.Settings -> SettingsScreen(
                state = state,
                onBack = { viewModel.setScreen(Screen.Library) },
                onTheme = viewModel::setTheme,
            )
        }
    }
}

/**
 * SAF folder picker ([Intent.ACTION_OPEN_DOCUMENT_TREE]).
 * Persistable access is taken later via [android.content.ContentResolver.takePersistableUriPermission]
 * with only [Intent.FLAG_GRANT_READ_URI_PERMISSION].
 */
private class OpenMusicTreeContract : ActivityResultContract<Uri?, Uri?>() {
    override fun createIntent(context: Context, input: Uri?): Intent {
        return Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            // Request a grant that takePersistableUriPermission can keep across restarts.
            addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION,
            )
            if (input != null) {
                putExtra(DocumentsContract.EXTRA_INITIAL_URI, input)
            }
        }
    }

    override fun parseResult(resultCode: Int, intent: Intent?): Uri? {
        if (resultCode != android.app.Activity.RESULT_OK || intent == null) return null
        return intent.data
    }
}
