package com.bauply.musicplayer.data

import android.net.Uri

data class Track(
    val id: String,
    val uri: Uri,
    val title: String,
    val artist: String,
    val durationMs: Long,
    val coverBytes: ByteArray? = null,
) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Track) return false
        return id == other.id
    }

    override fun hashCode(): Int = id.hashCode()
}

enum class Screen {
    Library,
    Player,
    Settings,
}

enum class ThemeMode {
    Light,
    Dark,
}
