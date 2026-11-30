package com.bauply.musicplayer.viewmodel

import android.app.Application
import android.content.Intent
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.bauply.musicplayer.data.AppSettings
import com.bauply.musicplayer.data.LibraryScanner
import com.bauply.musicplayer.data.Screen
import com.bauply.musicplayer.data.SettingsRepository
import com.bauply.musicplayer.data.ThemeMode
import com.bauply.musicplayer.data.Track
import com.bauply.musicplayer.player.BauplyPlayer
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlin.random.Random

/** Estado de UI: biblioteca, pista en curso y ajustes cargados. */
data class PlayerUiState(
    val ready: Boolean = false,
    val screen: Screen = Screen.Library,
    val tracks: List<Track> = emptyList(),
    val currentIndex: Int? = null,
    val statusMessage: String = "Elige una carpeta de música para empezar.",
    val scanning: Boolean = false,
    val settings: AppSettings = AppSettings(),
    val playing: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val scrubbing: Boolean = false,
    val scrubPositionMs: Long = 0L,
)

/** Sesión del reproductor: carpeta SAF, playback Media3 y preferencias. */
class PlayerViewModel(application: Application) : AndroidViewModel(application) {
    private val settingsRepo = SettingsRepository(application)
    private val player = BauplyPlayer(application, viewModelScope)

    private val _ui = MutableStateFlow(PlayerUiState())
    val ui: StateFlow<PlayerUiState> = _ui.asStateFlow()

    private val settingsFlow = settingsRepo.settings
        .stateIn(viewModelScope, SharingStarted.Eagerly, AppSettings())

    init {
        player.onTrackEnded = { onTrackEnded() }

        viewModelScope.launch {
            settingsRepo.settings.collect { settings ->
                _ui.update { it.copy(settings = settings) }
                player.setVolume(settings.volume)
            }
        }

        viewModelScope.launch {
            player.playing.collect { playing ->
                _ui.update { it.copy(playing = playing) }
            }
        }
        viewModelScope.launch {
            player.positionMs.collect { pos ->
                if (!_ui.value.scrubbing) {
                    _ui.update { it.copy(positionMs = pos) }
                }
            }
        }
        viewModelScope.launch {
            player.durationMs.collect { dur ->
                _ui.update { state ->
                    val tracks = state.tracks
                    val idx = state.currentIndex
                    val updated = if (idx != null && tracks.getOrNull(idx)?.durationMs == 0L && dur > 0) {
                        tracks.toMutableList().also {
                            it[idx] = it[idx].copy(durationMs = dur)
                        }
                    } else {
                        tracks
                    }
                    state.copy(durationMs = dur, tracks = updated)
                }
            }
        }

        viewModelScope.launch {
            // Wait for DataStore — settingsFlow starts with empty defaults.
            val settings = settingsRepo.settings.first()
            val tree = settings.treeUri
            if (tree.isNullOrBlank()) {
                _ui.update { it.copy(ready = true) }
                return@launch
            }
            val uri = Uri.parse(tree)
            if (!hasPersistedReadAccess(uri)) {
                settingsRepo.setTreeUri(null)
                _ui.update {
                    it.copy(
                        ready = true,
                        statusMessage = "El permiso de la carpeta expiró. Elige la carpeta de nuevo.",
                    )
                }
                return@launch
            }
            try {
                scanFolder(uri)
            } catch (_: Exception) {
                _ui.update {
                    it.copy(
                        ready = true,
                        statusMessage = "No se pudo reabrir la carpeta. Elige otra.",
                    )
                }
            }
        }
    }

    private fun hasPersistedReadAccess(uri: Uri): Boolean {
        val resolver = getApplication<Application>().contentResolver
        return resolver.persistedUriPermissions.any { permission ->
            permission.isReadPermission && permission.uri == uri
        }
    }

    /** Cambia la pantalla visible (biblioteca, player o ajustes). */
    fun setScreen(screen: Screen) {
        _ui.update { it.copy(screen = screen) }
    }

    /** Persiste el tema claro u oscuro. */
    fun setTheme(mode: ThemeMode) {
        viewModelScope.launch {
            settingsRepo.update { it.copy(theme = mode) }
        }
    }

    /** Alterna repetir la pista actual al terminar. */
    fun toggleRepeat() {
        viewModelScope.launch {
            settingsRepo.update { it.copy(repeat = !it.repeat) }
        }
    }

    /** Alterna el avance aleatorio. */
    fun toggleShuffle() {
        viewModelScope.launch {
            settingsRepo.update { it.copy(shuffle = !it.shuffle) }
        }
    }

    /** Añade o quita la pista actual de los favoritos persistidos. */
    fun toggleFavorite() {
        val trackId = _ui.value.currentIndex
            ?.let { _ui.value.tracks.getOrNull(it)?.id }
            ?: return
        viewModelScope.launch {
            settingsRepo.update { settings ->
                val next = settings.favoriteIds.toMutableSet()
                if (!next.remove(trackId)) {
                    next.add(trackId)
                }
                settings.copy(favoriteIds = next)
            }
        }
    }

    /**
     * Toma el permiso persistible de la carpeta (si el proveedor lo admite) y la escanea.
     * Sin grant persistible, la URI no se guarda para el próximo arranque.
     */
    fun onFolderPicked(uri: Uri) {
        val app = getApplication<Application>()
        // takePersistableUriPermission only accepts READ and/or WRITE flags —
        // FLAG_GRANT_PERSISTABLE_URI_PERMISSION here throws IllegalArgumentException.
        var persisted = false
        try {
            app.contentResolver.takePersistableUriPermission(
                uri,
                Intent.FLAG_GRANT_READ_URI_PERMISSION,
            )
            persisted = true
        } catch (_: SecurityException) {
            // Provider may not support persistable grants; temporary grant still works this session.
        } catch (_: IllegalArgumentException) {
            // Invalid flags / URI shape — keep going with the session grant.
        }
        viewModelScope.launch {
            // Only keep the tree URI across restarts when the persistable grant stuck.
            settingsRepo.setTreeUri(if (persisted) uri else null)
            scanFolder(uri)
        }
    }

    private suspend fun scanFolder(uri: Uri) {
        _ui.update {
            it.copy(scanning = true, statusMessage = "Escaneando carpeta…", ready = true)
        }
        val tracks = try {
            LibraryScanner.scanTree(getApplication(), uri)
        } catch (e: Exception) {
            _ui.update {
                it.copy(
                    scanning = false,
                    statusMessage = "Error al escanear: ${e.message ?: "desconocido"}",
                )
            }
            return
        }
        val settings = settingsFlow.value
        val lastIdx = settings.lastTrackId
            ?.let { id -> tracks.indexOfFirst { it.id == id } }
            ?.takeIf { it >= 0 }
        _ui.update {
            it.copy(
                tracks = tracks,
                scanning = false,
                currentIndex = lastIdx,
                statusMessage = if (tracks.isEmpty()) {
                    "No se encontraron archivos de audio en la carpeta."
                } else {
                    "${tracks.size} pistas en biblioteca."
                },
                screen = if (lastIdx != null) Screen.Player else Screen.Library,
                ready = true,
            )
        }
        if (lastIdx != null) {
            player.prepare(tracks[lastIdx], playWhenReady = false)
        }
    }

    /** Reproduce la pista en [index] y recuerda su id. */
    fun playIndex(index: Int) {
        val tracks = _ui.value.tracks
        val track = tracks.getOrNull(index) ?: return
        _ui.update {
            it.copy(
                currentIndex = index,
                screen = Screen.Player,
                statusMessage = track.title,
                scrubbing = false,
            )
        }
        player.prepare(track, playWhenReady = true)
        viewModelScope.launch {
            settingsRepo.update { it.copy(lastTrackId = track.id) }
        }
    }

    /** Pausa, reanuda, o arranca la primera pista si no hay selección. */
    fun togglePlay() {
        val state = _ui.value
        if (state.tracks.isEmpty()) return
        if (state.currentIndex == null) {
            playIndex(0)
            return
        }
        player.toggle()
    }

    /** Avanza según aleatorio o repeat; al final de la lista, pausa. */
    fun playNext() {
        val state = _ui.value
        val tracks = state.tracks
        if (tracks.isEmpty()) return
        val current = state.currentIndex
        val settings = state.settings
        val next = when {
            settings.shuffle -> nextShuffledIndex(tracks.size, current)
            current == null -> 0
            current + 1 < tracks.size -> current + 1
            settings.repeat -> 0
            else -> {
                player.pause()
                return
            }
        }
        playIndex(next)
    }

    /** Si van más de 3 s, vuelve al inicio; si no, a la pista anterior. */
    fun playPrevious() {
        val state = _ui.value
        val tracks = state.tracks
        if (tracks.isEmpty()) return
        val position = if (state.scrubbing) state.scrubPositionMs else state.positionMs
        if (position > 3_000) {
            player.seekTo(0)
            return
        }
        val current = state.currentIndex ?: 0
        playIndex((current - 1).coerceAtLeast(0))
    }

    /** Salta a [positionMs] dentro de la pista actual. */
    fun seekTo(positionMs: Long) {
        player.seekTo(positionMs)
        _ui.update { it.copy(positionMs = positionMs, scrubbing = false) }
    }

    private fun onTrackEnded() {
        val settings = _ui.value.settings
        val index = _ui.value.currentIndex
        if (settings.repeat && index != null) {
            player.seekTo(0)
            player.play()
            return
        }
        playNext()
    }

    private fun nextShuffledIndex(size: Int, current: Int?): Int {
        if (size <= 1) return 0
        var next = current ?: 0
        var guard = 0
        while (next == current && guard < 20) {
            next = Random.nextInt(size)
            guard++
        }
        return next
    }

    override fun onCleared() {
        player.release()
        super.onCleared()
    }
}
