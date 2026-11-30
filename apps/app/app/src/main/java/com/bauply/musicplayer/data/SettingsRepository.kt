package com.bauply.musicplayer.data

import android.content.Context
import android.net.Uri
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.core.stringSetPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

private val Context.dataStore: DataStore<Preferences> by preferencesDataStore(name = "bauply_settings")

/** Preferencias de la app móvil (tema, volumen, carpeta SAF, favoritos). */
data class AppSettings(
    val theme: ThemeMode = ThemeMode.Light,
    val volume: Float = 0.8f,
    val repeat: Boolean = false,
    val shuffle: Boolean = false,
    val lastTrackId: String? = null,
    val treeUri: String? = null,
    val favoriteIds: Set<String> = emptySet(),
)

/** Lee y escribe [AppSettings] en el DataStore `bauply_settings`. */
class SettingsRepository(private val context: Context) {
    private object Keys {
        val theme = stringPreferencesKey("theme")
        val volume = floatPreferencesKey("volume")
        val repeat = booleanPreferencesKey("repeat")
        val shuffle = booleanPreferencesKey("shuffle")
        val lastTrackId = stringPreferencesKey("last_track_id")
        val treeUri = stringPreferencesKey("tree_uri")
        val favoriteIds = stringSetPreferencesKey("favorite_ids")
    }

    /** Preferencias actuales; vuelve a emitir tras cada [update]. */
    val settings: Flow<AppSettings> = context.dataStore.data.map { prefs ->
        prefs.toAppSettings()
    }

    /** Aplica [transform] sobre lo guardado y persiste el resultado. */
    suspend fun update(transform: (AppSettings) -> AppSettings) {
        context.dataStore.edit { prefs ->
            val next = transform(prefs.toAppSettings())
            prefs[Keys.theme] = when (next.theme) {
                ThemeMode.Dark -> "dark"
                ThemeMode.Light -> "light"
            }
            prefs[Keys.volume] = next.volume.coerceIn(0f, 1f)
            prefs[Keys.repeat] = next.repeat
            prefs[Keys.shuffle] = next.shuffle
            if (next.lastTrackId != null) {
                prefs[Keys.lastTrackId] = next.lastTrackId
            } else {
                prefs.remove(Keys.lastTrackId)
            }
            if (next.treeUri != null) {
                prefs[Keys.treeUri] = next.treeUri
            } else {
                prefs.remove(Keys.treeUri)
            }
            prefs[Keys.favoriteIds] = next.favoriteIds
        }
    }

    /** Guarda la URI de la carpeta SAF, o la borra si [uri] es null. */
    suspend fun setTreeUri(uri: Uri?) {
        update { it.copy(treeUri = uri?.toString()) }
    }

    private fun Preferences.toAppSettings(): AppSettings =
        AppSettings(
            theme = when (this[Keys.theme]) {
                "dark" -> ThemeMode.Dark
                else -> ThemeMode.Light
            },
            volume = this[Keys.volume] ?: 0.8f,
            repeat = this[Keys.repeat] ?: false,
            shuffle = this[Keys.shuffle] ?: false,
            lastTrackId = this[Keys.lastTrackId],
            treeUri = this[Keys.treeUri],
            favoriteIds = this[Keys.favoriteIds] ?: emptySet(),
        )
}
