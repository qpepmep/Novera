package com.qpepmep.tishora.data

import android.content.Context
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.provider.OpenableColumns
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.util.UUID

/** Импорт локальных аудиофайлов через Storage Access Framework в приватную папку приложения. */
object LocalLibrary {
    data class Outcome(val added: List<Track>, val failures: List<String>)

    private val AUDIO_EXTENSIONS = setOf("mp3", "wav", "flac", "ogg", "oga", "opus", "m4a", "aac", "mp4", "webm", "mkv")

    suspend fun import(context: Context, repo: TishoraRepository, uris: List<Uri>): Outcome = withContext(Dispatchers.IO) {
        val added = ArrayList<Track>()
        val failures = ArrayList<String>()
        val audioDir = repo.localAudioDir
        val coversDir = File(context.filesDir, "local_covers").also { it.mkdirs() }
        for (uri in uris) {
            val displayName = displayName(context, uri) ?: "audio"
            try {
                val ext = extensionOf(displayName)
                val id = UUID.randomUUID().toString().replace("-", "").take(16)
                val target = File(audioDir, "local_$id.$ext")
                var copied = false
                context.contentResolver.openInputStream(uri)?.use { input ->
                    target.outputStream().use { output -> input.copyTo(output, 128 * 1024) }
                    copied = true
                }
                if (!copied || target.length() <= 0L) {
                    target.delete()
                    failures.add("$displayName — не удалось прочитать файл")
                    continue
                }
                val track = readTrack(target, displayName, coversDir, id)
                if (track == null) {
                    target.delete()
                    failures.add("$displayName — не удалось открыть как аудио")
                    continue
                }
                added.add(track)
            } catch (e: Exception) {
                failures.add("$displayName — ${e.message ?: "ошибка чтения"}")
            }
        }
        if (added.isNotEmpty()) {
            repo.update { store -> store.copy(local = added + store.local.filter { t -> added.none { it.id == t.id } }) }
        }
        Outcome(added, failures)
    }

    private fun displayName(context: Context, uri: Uri): String? {
        try {
            context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) return cursor.getString(idx)
                }
            }
        } catch (_: Exception) {
        }
        return uri.lastPathSegment?.substringAfterLast('/')
    }

    private fun extensionOf(name: String): String {
        val raw = name.substringAfterLast('.', "").lowercase()
        return if (raw in AUDIO_EXTENSIONS) raw else "audio"
    }

    private fun readTrack(file: File, displayName: String, coversDir: File, id: String): Track? {
        val retriever = MediaMetadataRetriever()
        try {
            retriever.setDataSource(file.absolutePath)
            val hasAudio = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_HAS_AUDIO)
            val durationMs = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L
            if (hasAudio == "no" && durationMs <= 0L) return null
            val fallbackTitle = displayName.substringBeforeLast('.').ifBlank { "Аудиофайл" }
            val title = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_TITLE)?.trim().orEmpty().ifEmpty { fallbackTitle }
            val artist = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ARTIST)?.trim().orEmpty()
                .ifEmpty { retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ALBUMARTIST)?.trim().orEmpty() }
                .ifEmpty { "Локальный файл" }
            val album = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ALBUM)?.trim().orEmpty()
            val year = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_YEAR)?.trim()?.take(4)?.toLongOrNull()
            val genre = try {
                retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_GENRE)?.trim()?.takeIf { it.isNotEmpty() }
            } catch (_: Exception) {
                null
            }
            var cover = ""
            try {
                val picture = retriever.embeddedPicture
                if (picture != null && picture.isNotEmpty()) {
                    val coverFile = File(coversDir, "local_$id.jpg")
                    coverFile.writeBytes(picture)
                    cover = Uri.fromFile(coverFile).toString()
                }
            } catch (_: Exception) {
            }
            val duration = if (durationMs > 0) durationMs / 1000.0 else 0.0
            return Track(
                id = "local:$id",
                provider = "local",
                providerId = id,
                title = title,
                artist = artist,
                album = album,
                cover = cover,
                duration = duration,
                path = file.absolutePath,
                year = year,
                genre = genre,
                playable = true,
            )
        } catch (_: Exception) {
            return null
        } finally {
            try {
                retriever.release()
            } catch (_: Exception) {
            }
        }
    }

    fun deleteFiles(context: Context, track: Track) {
        try {
            track.path?.let { File(it).delete() }
            track.cover?.takeIf { it.startsWith("file://") }?.let { Uri.parse(it).path }?.let { File(it).delete() }
        } catch (_: Exception) {
        }
    }
}
