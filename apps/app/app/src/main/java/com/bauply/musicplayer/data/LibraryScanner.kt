package com.bauply.musicplayer.data

import android.content.ContentResolver
import android.content.Context
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.provider.DocumentsContract
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Escaneo recursivo de audio en un árbol de Storage Access Framework. */
object LibraryScanner {
    private val audioExtensions = setOf(
        "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus", "wma",
    )

    private const val MAX_COVER_BYTES = 512 * 1024

    /**
     * Recorre [treeUri] y devuelve pistas ordenadas por título.
     *
     * Lee título, artista, duración y portada embebida (como máximo 512 KiB).
     */
    suspend fun scanTree(context: Context, treeUri: Uri): List<Track> =
        withContext(Dispatchers.IO) {
            val resolver = context.contentResolver
            val audioDocs = mutableListOf<Pair<Uri, String>>()
            walkTree(resolver, treeUri, audioDocs)
            audioDocs
                .mapNotNull { (uri, displayName) -> buildTrack(context, uri, displayName) }
                .sortedBy { it.title.lowercase() }
        }

    /**
     * BFS over the SAF tree via [DocumentsContract] (avoids DocumentFile recursion
     * and Binder blow-ups on large Music folders).
     */
    private fun walkTree(
        resolver: ContentResolver,
        treeUri: Uri,
        out: MutableList<Pair<Uri, String>>,
    ) {
        val treeDocId = try {
            DocumentsContract.getTreeDocumentId(treeUri)
        } catch (_: Exception) {
            return
        }
        val queue = ArrayDeque<String>()
        queue.add(treeDocId)

        while (queue.isNotEmpty()) {
            val parentDocId = queue.removeFirst()
            val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentDocId)
            val projection = arrayOf(
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_MIME_TYPE,
            )
            try {
                resolver.query(childrenUri, projection, null, null, null)?.use { cursor ->
                    val idIdx = cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
                    val nameIdx = cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
                    val mimeIdx = cursor.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_MIME_TYPE)
                    while (cursor.moveToNext()) {
                        val docId = cursor.getString(idIdx) ?: continue
                        val name = cursor.getString(nameIdx).orEmpty()
                        val mime = cursor.getString(mimeIdx).orEmpty()
                        if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                            queue.add(docId)
                        } else if (isAudio(name, mime)) {
                            val docUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, docId)
                            out.add(docUri to name)
                        }
                    }
                }
            } catch (_: SecurityException) {
                // Missing grant for this subtree — skip.
            } catch (_: Exception) {
                // Provider quirks — skip this folder, keep scanning the rest.
            }
        }
    }

    private fun isAudio(name: String, mime: String): Boolean {
        val ext = name.substringAfterLast('.', missingDelimiterValue = "").lowercase()
        if (ext in audioExtensions) return true
        return mime.startsWith("audio/")
    }

    private fun buildTrack(context: Context, uri: Uri, fileName: String): Track? {
        if (fileName.isBlank()) return null
        val baseTitle = fileName.substringBeforeLast('.')
        var title = baseTitle
        var artist = "Artista desconocido"
        var durationMs = 0L
        var cover: ByteArray? = null

        val retriever = MediaMetadataRetriever()
        try {
            retriever.setDataSource(context, uri)
            retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_TITLE)
                ?.takeIf { it.isNotBlank() }
                ?.let { title = it }
            retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ARTIST)
                ?.takeIf { it.isNotBlank() }
                ?.let { artist = it }
            durationMs = retriever
                .extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)
                ?.toLongOrNull()
                ?: 0L
            val picture = retriever.embeddedPicture
            if (picture != null && picture.size in 1..MAX_COVER_BYTES) {
                cover = picture
            }
        } catch (_: Exception) {
            // Fallback to filename-only track.
        } catch (_: OutOfMemoryError) {
            cover = null
        } finally {
            try {
                retriever.release()
            } catch (_: Exception) {
            }
        }

        return Track(
            id = uri.toString(),
            uri = uri,
            title = title,
            artist = artist,
            durationMs = durationMs,
            coverBytes = cover,
        )
    }
}
