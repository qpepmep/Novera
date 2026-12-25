package com.qpepmep.tishora.playback

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DataSpec
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.datasource.ResolvingDataSource
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import androidx.media3.session.MediaSession
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.TishoraRepository
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.YandexCfg
import com.qpepmep.tishora.data.findTrack
import com.qpepmep.tishora.data.isPlayable
import com.qpepmep.tishora.data.rememberTracks
import com.qpepmep.tishora.net.ApiException
import com.qpepmep.tishora.net.USER_AGENT
import com.qpepmep.tishora.net.VkApi
import com.qpepmep.tishora.net.YandexApi
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import java.io.File
import java.io.IOException
import java.util.concurrent.ConcurrentHashMap

data class PlaybackError(
    val message: String,
    val externalUrl: String? = null,
    val provider: String = "",
    val trackId: String = "",
)

data class PlaybackUiState(
    val currentTrack: Track? = null,
    val isPlaying: Boolean = false,
    val isBuffering: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val bufferedMs: Long = 0L,
    val shuffle: Boolean = false,
    val repeat: String = "off",
    val volume: Float = 0.85f,
    val queue: List<Track> = emptyList(),
    val currentIndex: Int = -1,
    val preview: Boolean = false,
    val error: PlaybackError? = null,
    val sleepTimerEndsAt: Long? = null,
) {
    val hasTrack: Boolean get() = currentTrack != null
    val hasNext: Boolean get() = queue.size > 1 && (currentIndex < queue.lastIndex || repeat != "off")
    val hasPrevious: Boolean get() = queue.size > 1 && (currentIndex > 0 || repeat == "all")
}

/** События плеера для «Моей волны» (обратная связь Rotor). */
sealed class PlaybackSignal {
    data class TrackStarted(val track: Track) : PlaybackSignal()
    data class TrackFinished(val track: Track) : PlaybackSignal()
    data class TrackSkipped(val track: Track, val positionMs: Long) : PlaybackSignal()
}

/**
 * Единый плеер приложения: ExoPlayer + MediaSession.
 * Очередь хранится в самом ExoPlayer, а потоки Яндекса и VK лениво разрешаются
 * через ResolvingDataSource в момент открытия трека — поэтому работают
 * системные кнопки, уведомление и воспроизведение в фоне.
 */
@androidx.annotation.OptIn(UnstableApi::class)
class PlayerManager private constructor(
    private val context: Context,
    private val repo: TishoraRepository,
) : Player.Listener {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private var tickerJob: Job? = null
    private var sleepJob: Job? = null
    private var sleepEndsAt: Long? = null

    /** Какие треки Яндекс отдал только как предпросмотр (id трека → true). */
    private val previewFlags = ConcurrentHashMap<String, Boolean>()
    private val repoRef: TishoraRepository get() = repo

    private val resolveListener: (String, Boolean) -> Unit = { id, preview ->
        if (preview) previewFlags[id] = true else previewFlags.remove(id)
    }

    val player: ExoPlayer
    val session: MediaSession

    private val _state = MutableStateFlow(PlaybackUiState())
    val state: StateFlow<PlaybackUiState> = _state.asStateFlow()

    private val _signals = MutableSharedFlow<PlaybackSignal>(extraBufferCapacity = 32)
    val signals: SharedFlow<PlaybackSignal> = _signals.asSharedFlow()
    private var activeTrackId: String? = null

    init {
        val httpFactory = DefaultHttpDataSource.Factory()
            .setUserAgent(USER_AGENT)
            .setConnectTimeoutMs(15_000)
            .setReadTimeoutMs(30_000)
            .setAllowCrossProtocolRedirects(true)
        val upstream = DefaultDataSource.Factory(context, httpFactory)
        val resolving = ResolvingDataSource.Factory(upstream) { request -> resolveRequest(request) }
        val mediaSourceFactory = DefaultMediaSourceFactory(resolving)
        val audioAttributes = AudioAttributes.Builder()
            .setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
            .build()
        val exo = ExoPlayer.Builder(context)
            .setMediaSourceFactory(mediaSourceFactory)
            .setAudioAttributes(audioAttributes, true)
            .setHandleAudioBecomingNoisy(true)
            .setWakeMode(C.WAKE_MODE_NETWORK)
            .build()
        // Поле player должно быть присвоено до addListener и setMediaItems:
        // ExoPlayer может синхронно вызвать onEvents(), а он обращается к player.
        player = exo
        val saved = repo.store.value.state
        exo.volume = saved.volume.coerceIn(0f, 1f)
        exo.repeatMode = repeatModeOf(saved.repeat)
        exo.shuffleModeEnabled = saved.shuffle
        exo.addListener(this)
        val builder = MediaSession.Builder(context, exo).setId("tishora")
        val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
        if (launchIntent != null) {
            launchIntent.addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            val sessionActivity = PendingIntent.getActivity(
                context,
                0,
                launchIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            builder.setSessionActivity(sessionActivity)
        }
        session = builder.build()
        restoreQueue()
        publish()
        // Тикер запускаем только после инициализации player и session.
        tickerJob = scope.launch {
            while (isActive) {
                refreshPosition()
                delay(if (player.isPlaying) 350L else 1000L)
            }
        }
    }

    // ------------------------------------------------------------------ Разрешение потоков

    private fun resolveRequest(request: DataSpec): DataSpec {
        val uri = request.uri
        if (uri.scheme != "tishora") return request
        val provider = uri.authority.orEmpty()
        val trackId = uri.lastPathSegment.orEmpty()
        val store = repoRef.store.value
        return when (provider) {
            "yandex" -> {
                val trackKey = "yandex:$trackId"
                val cfg = store.providers.yandex.copy()
                try {
                    val (url, preview) = YandexApi.resolveStream(cfg, trackId)
                    persistYandexTokens(cfg)
                    resolveListener(trackKey, preview)
                    request.buildUpon().setUri(Uri.parse(url)).build()
                } catch (e: ApiException) {
                    throw IOException(e.message)
                } catch (e: Exception) {
                    throw IOException("Яндекс: ${e.message ?: "не удалось получить поток"}")
                }
            }
            "vk" -> {
                val trackKey = "vk:$trackId"
                val (owner, audio) = if (trackId.contains('_')) {
                    val parts = trackId.split('_', limit = 2)
                    parts[0].toLongOrNull() to parts[1].toLongOrNull()
                } else {
                    null to null
                }
                val known = store.findTrack(trackKey) ?: Track(
                    id = trackKey,
                    provider = "vk",
                    providerId = trackId,
                    ownerId = owner,
                    audioId = audio,
                )
                try {
                    val url = VkApi.resolveStream(store.providers.vk.copy(), known)
                    request.buildUpon().setUri(Uri.parse(url)).build()
                } catch (e: ApiException) {
                    throw IOException(e.message)
                } catch (e: Exception) {
                    throw IOException("VK: ${e.message ?: "не удалось получить поток"}")
                }
            }
            else -> request
        }
    }

    /** Сохраняет обновлённый access/refresh-токен, если resolveStream обновил сессию Яндекса. */
    private fun persistYandexTokens(cfg: YandexCfg) {
        repoRef.update { s ->
            val cur = s.providers.yandex
            if (cur.token == cfg.token && cur.refreshToken == cfg.refreshToken && cur.expiresAt == cfg.expiresAt) {
                s
            } else {
                s.copy(
                    providers = s.providers.copy(
                        yandex = cur.copy(
                            token = cfg.token,
                            refreshToken = cfg.refreshToken,
                            expiresAt = cfg.expiresAt,
                        ),
                    ),
                )
            }
        }
    }

    private fun playbackUri(track: Track): Uri = when (track.provider) {
        "yandex" -> Uri.Builder().scheme("tishora").authority("yandex").appendPath(track.providerId).build()
        "vk" -> Uri.Builder().scheme("tishora").authority("vk").appendPath(track.providerId).build()
        "local" -> Uri.fromFile(File(track.path.orEmpty()))
        else -> Uri.parse(track.src.orEmpty())
    }

    private fun mediaItem(track: Track): MediaItem {
        val cover = track.cover.takeIf { it.isNotBlank() }
        val metadata = MediaMetadata.Builder()
            .setTitle(track.title)
            .setArtist(track.artist)
            .setAlbumTitle(track.album.takeIf { it.isNotBlank() })
            .setArtworkUri(cover?.let { Uri.parse(it) })
            .build()
        return MediaItem.Builder()
            .setMediaId(track.id)
            .setUri(playbackUri(track))
            .setMediaMetadata(metadata)
            .build()
    }

    // ------------------------------------------------------------------ Восстановление и сохранение очереди

    private fun restoreQueue() {
        val store = repoRef.store.value
        val tracks = store.state.queueIds.mapNotNull { store.findTrack(it) }.filter { it.isPlayable() }
        if (tracks.isEmpty()) return
        val index = store.state.queueIndex.coerceIn(0, tracks.lastIndex)
        player.setMediaItems(tracks.map { mediaItem(it) }, index, 0L)
    }

    private fun persistQueue() {
        val ids = ArrayList<String>(player.mediaItemCount)
        for (i in 0 until player.mediaItemCount) {
            val id = player.getMediaItemAt(i).mediaId
            if (id.isNotEmpty()) ids.add(id)
        }
        val index = player.currentMediaItemIndex.coerceAtLeast(0)
        repoRef.update { store ->
            if (store.state.queueIds == ids && store.state.queueIndex == index) store
            else store.copy(state = store.state.copy(queueIds = ids, queueIndex = index))
        }
    }

    private fun currentTrack(): Track? {
        val id = player.currentMediaItem?.mediaId ?: return null
        return repoRef.store.value.findTrack(id)
    }

    // ------------------------------------------------------------------ Управление воспроизведением

    /** Запускает список треков с указанного (по id) или с первого. Неиграбельные треки пропускаются. */
    fun play(tracks: List<Track>, startTrackId: String? = null, shuffle: Boolean? = null) {
        val playable = tracks.filter { it.isPlayable() }
        if (playable.isEmpty()) return
        val start = playable.indexOfFirst { it.id == startTrackId }.let { if (it < 0) 0 else it }
        repoRef.update { store ->
            store.rememberTracks(playable).copy(
                state = store.state.copy(
                    queueIds = playable.map { it.id },
                    queueIndex = start,
                ),
            )
        }
        player.setShuffleModeEnabled(shuffle ?: repoRef.store.value.state.shuffle)
        player.setMediaItems(playable.map { mediaItem(it) }, start, 0L)
        player.repeatMode = repeatModeOf(repoRef.store.value.state.repeat)
        player.prepare()
        player.playWhenReady = true
        _state.value = _state.value.copy(error = null)
        publish()
    }

    fun playAt(index: Int) {
        if (index !in 0 until player.mediaItemCount) return
        player.seekTo(index, 0L)
        if (player.playbackState == Player.STATE_IDLE) player.prepare()
        player.playWhenReady = true
        publish()
    }

    fun playNext(track: Track) {
        if (!track.isPlayable()) return
        repoRef.update { it.rememberTracks(listOf(track)) }
        val item = mediaItem(track)
        if (player.mediaItemCount == 0) {
            player.setMediaItem(item)
            player.prepare()
            player.playWhenReady = true
        } else {
            val at = (player.currentMediaItemIndex + 1).coerceIn(0, player.mediaItemCount)
            player.addMediaItem(at, item)
        }
        persistQueue()
        publish()
    }

    fun addToQueue(track: Track) {
        if (!track.isPlayable()) return
        repoRef.update { it.rememberTracks(listOf(track)) }
        val item = mediaItem(track)
        if (player.mediaItemCount == 0) {
            player.setMediaItem(item)
            publish()
        } else {
            player.addMediaItem(item)
            persistQueue()
            publish()
        }
    }

    /** Добавляет треки в конец очереди (догрузка «Моей волны»). */
    fun appendToQueue(tracks: List<Track>) {
        val playable = tracks.filter { it.isPlayable() }
        if (playable.isEmpty()) return
        repoRef.update { it.rememberTracks(playable) }
        val items = playable.map { mediaItem(it) }
        if (player.mediaItemCount == 0) {
            player.setMediaItems(items, 0, 0L)
        } else {
            player.addMediaItems(items)
        }
        persistQueue()
        publish()
    }

    fun togglePlayPause() {
        if (player.mediaItemCount == 0) {
            restoreAndPrepare()
            if (player.mediaItemCount == 0) return
        }
        if (player.playWhenReady && player.playbackState != Player.STATE_IDLE && player.playbackState != Player.STATE_ENDED) {
            player.pause()
        } else {
            if (player.playbackState == Player.STATE_IDLE || player.playbackState == Player.STATE_ENDED) player.prepare()
            player.playWhenReady = true
        }
        publish()
    }

    fun play() {
        if (player.mediaItemCount == 0) restoreAndPrepare()
        if (player.mediaItemCount == 0) return
        if (player.playbackState == Player.STATE_IDLE || player.playbackState == Player.STATE_ENDED) player.prepare()
        player.playWhenReady = true
        publish()
    }

    fun pause() {
        player.pause()
        publish()
    }

    private fun restoreAndPrepare() {
        val store = repoRef.store.value
        val tracks = store.state.queueIds.mapNotNull { store.findTrack(it) }.filter { it.isPlayable() }
        if (tracks.isEmpty()) return
        val index = store.state.queueIndex.coerceIn(0, tracks.lastIndex)
        player.setMediaItems(tracks.map { mediaItem(it) }, index, 0L)
        player.prepare()
    }

    fun next() {
        if (player.mediaItemCount == 0) return
        currentTrack()?.let { _signals.tryEmit(PlaybackSignal.TrackSkipped(it, player.currentPosition.coerceAtLeast(0L))) }
        if (player.hasNextMediaItem()) {
            player.seekToNextMediaItem()
        } else if (player.repeatMode == Player.REPEAT_MODE_ALL) {
            player.seekTo(0, 0L)
        } else {
            // В конце очереди без повтора начинаем её заново с первого трека.
            player.seekTo(0, 0L)
        }
        if (player.playbackState == Player.STATE_IDLE || player.playbackState == Player.STATE_ENDED) player.prepare()
        player.playWhenReady = true
        publish()
    }

    fun previous() {
        if (player.mediaItemCount == 0) return
        if (player.currentPosition > 3_000L) {
            player.seekTo(0L)
        } else {
            currentTrack()?.let { _signals.tryEmit(PlaybackSignal.TrackSkipped(it, player.currentPosition.coerceAtLeast(0L))) }
            if (player.hasPreviousMediaItem()) {
                player.seekToPreviousMediaItem()
            } else if (player.repeatMode == Player.REPEAT_MODE_ALL) {
                player.seekTo(player.mediaItemCount - 1, 0L)
            } else {
                player.seekTo(0L)
            }
        }
        if (player.playbackState == Player.STATE_IDLE || player.playbackState == Player.STATE_ENDED) player.prepare()
        if (player.playWhenReady) player.play()
        publish()
    }

    fun seekTo(positionMs: Long) {
        val duration = player.duration.takeIf { it > 0 && it != C.TIME_UNSET } ?: _state.value.durationMs
        val target = positionMs.coerceIn(0L, if (duration > 0) duration else Long.MAX_VALUE)
        player.seekTo(target)
        _state.value = _state.value.copy(positionMs = target)
    }

    fun toggleShuffle() {
        val next = !player.shuffleModeEnabled
        player.shuffleModeEnabled = next
        repoRef.update { it.copy(state = it.state.copy(shuffle = next)) }
        publish()
    }

    fun cycleRepeat() {
        val next = when (player.repeatMode) {
            Player.REPEAT_MODE_OFF -> Player.REPEAT_MODE_ALL
            Player.REPEAT_MODE_ALL -> Player.REPEAT_MODE_ONE
            else -> Player.REPEAT_MODE_OFF
        }
        player.repeatMode = next
        val label = repeatLabel(next)
        repoRef.update { it.copy(state = it.state.copy(repeat = label)) }
        publish()
    }

    fun setVolume(value: Float) {
        val v = value.coerceIn(0f, 1f)
        player.volume = v
        repoRef.update { it.copy(state = it.state.copy(volume = v)) }
        publish()
    }

    fun removeQueueItem(index: Int) {
        if (index !in 0 until player.mediaItemCount) return
        player.removeMediaItem(index)
        if (player.mediaItemCount == 0) {
            player.stop()
            player.clearMediaItems()
            activeTrackId = null
            _state.value = PlaybackUiState(volume = player.volume, shuffle = player.shuffleModeEnabled, repeat = repeatLabel(player.repeatMode))
        }
        persistQueue()
        publish()
    }

    fun dismissError() {
        _state.value = _state.value.copy(error = null)
    }

    /** Таймер сна: minutes = 0 выключает таймер. */
    fun setSleepTimer(minutes: Int) {
        sleepJob?.cancel()
        sleepJob = null
        if (minutes <= 0) {
            sleepEndsAt = null
            publish()
            return
        }
        val ends = System.currentTimeMillis() + minutes * 60_000L
        sleepEndsAt = ends
        _state.value = _state.value.copy(sleepTimerEndsAt = ends)
        sleepJob = scope.launch {
            delay(minutes * 60_000L)
            if (sleepEndsAt == ends) {
                player.pause()
                sleepEndsAt = null
                _state.value = _state.value.copy(sleepTimerEndsAt = null)
                publish()
            }
        }
    }

    fun stopAndClear() {
        player.stop()
        player.clearMediaItems()
        activeTrackId = null
        _state.value = PlaybackUiState(
            volume = player.volume,
            shuffle = player.shuffleModeEnabled,
            repeat = repeatLabel(player.repeatMode),
        )
        persistQueue()
    }

    /** Убирает из очереди треки отключённого сервиса; если они там были — плеер останавливается. */
    fun purgeProvider(provider: String) {
        val currentStore = repoRef.store.value
        var found = false
        for (i in 0 until player.mediaItemCount) {
            val id = player.getMediaItemAt(i).mediaId
            if (currentStore.findTrack(id)?.provider == provider) {
                found = true
                break
            }
        }
        if (found) stopAndClear()
    }

    /** Удаляет локальный трек из очереди; если он играет — останавливает воспроизведение. */
    fun purgeLocalTrack(trackId: String) {
        val index = (0 until player.mediaItemCount).firstOrNull { player.getMediaItemAt(it).mediaId == trackId } ?: return
        if (player.currentMediaItem?.mediaId == trackId) {
            stopAndClear()
            return
        }
        player.removeMediaItem(index)
        persistQueue()
        publish()
    }

    // ------------------------------------------------------------------ Слушатель ExoPlayer

    override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
        val id = mediaItem?.mediaId.orEmpty()
        val previousId = activeTrackId
        val naturalEnd = reason == Player.MEDIA_ITEM_TRANSITION_REASON_AUTO ||
            reason == Player.MEDIA_ITEM_TRANSITION_REASON_REPEAT
        if (previousId != null && naturalEnd) {
            repoRef.store.value.findTrack(previousId)?.let { _signals.tryEmit(PlaybackSignal.TrackFinished(it)) }
        }
        if (id.isNotEmpty()) {
            val store = repoRef.store.value
            val history = ArrayList<String>(store.state.history.size + 1)
            history.add(id)
            for (h in store.state.history) if (h != id && history.size < 200) history.add(h)
            repoRef.update { it.copy(state = it.state.copy(history = history)) }
            val restarted = reason == Player.MEDIA_ITEM_TRANSITION_REASON_PLAYLIST_CHANGED
            if (id != previousId || restarted) {
                repoRef.store.value.findTrack(id)?.let { _signals.tryEmit(PlaybackSignal.TrackStarted(it)) }
            }
        }
        activeTrackId = id.ifEmpty { null }
        if (_state.value.error != null) _state.value = _state.value.copy(error = null)
        persistQueue()
        publish()
    }

    override fun onIsPlayingChanged(isPlaying: Boolean) {
        refreshPosition()
        publish()
    }

    override fun onPlaybackStateChanged(playbackState: Int) {
        if (playbackState == Player.STATE_ENDED) {
            activeTrackId?.let { id ->
                repoRef.store.value.findTrack(id)?.let { _signals.tryEmit(PlaybackSignal.TrackFinished(it)) }
            }
            activeTrackId = null
        }
        refreshPosition()
        publish()
    }

    override fun onPlayWhenReadyChanged(playWhenReady: Boolean, reason: Int) {
        publish()
    }

    override fun onRepeatModeChanged(repeatMode: Int) {
        publish()
    }

    override fun onShuffleModeEnabledChanged(shuffleModeEnabled: Boolean) {
        publish()
    }

    override fun onVolumeChanged(volume: Float) {
        publish()
    }

    override fun onPlayerError(error: PlaybackException) {
        val track = currentTrack()
        val provider = track?.provider.orEmpty()
        val msg = extractErrorMessage(error)
        val friendly = if (provider.isNotEmpty() && !msg.startsWith("Яндекс") && !msg.startsWith("VK") && !msg.startsWith("Spotify")) {
            "${ProviderMeta.label(provider)}: $msg"
        } else {
            msg
        }
        _state.value = _state.value.copy(
            error = PlaybackError(
                message = friendly,
                externalUrl = track?.externalUrl,
                provider = provider,
                trackId = track?.id.orEmpty(),
            ),
        )
        publish()
    }

    override fun onEvents(player: Player, events: Player.Events) {
        refreshPosition()
        publish()
    }

    private fun extractErrorMessage(error: PlaybackException): String {
        var cause: Throwable? = error
        var best: String? = null
        val visited = HashSet<Throwable>()
        while (cause != null && visited.add(cause)) {
            val m = cause.message?.trim().orEmpty()
            if (m.isNotEmpty()) {
                if (m.startsWith("Яндекс") || m.startsWith("VK") || m.startsWith("Spotify") ||
                    m.startsWith("HTTP ") || m.startsWith("Нет связи") || m.startsWith("Не удалось")
                ) {
                    best = m
                    break
                }
                if (best == null) best = m
            }
            cause = cause.cause
        }
        val raw = best ?: when (error.errorCode) {
            PlaybackException.ERROR_CODE_IO_NETWORK_CONNECTION_FAILED,
            PlaybackException.ERROR_CODE_IO_NETWORK_CONNECTION_TIMEOUT -> "Нет подключения к интернету"
            PlaybackException.ERROR_CODE_IO_BAD_HTTP_STATUS -> "сервер отклонил запрос"
            PlaybackException.ERROR_CODE_DECODING_FAILED -> "формат аудио не поддерживается"
            else -> "не удалось воспроизвести трек"
        }
        return if (raw.startsWith("Unable to connect") || raw.startsWith("Unable to resolve host") || raw.startsWith("Failed to connect")) {
            "Нет подключения к интернету или сервер недоступен"
        } else if (raw.startsWith("Source error") || raw.startsWith("Unexpected") || raw.startsWith("Invalid response")) {
            "сервер вернул некорректный поток"
        } else raw
    }

    private fun refreshPosition() {
        val duration = player.duration.let { if (it == C.TIME_UNSET || it < 0) 0L else it }
        val pos = player.currentPosition.coerceAtLeast(0L)
        _state.value = _state.value.copy(
            positionMs = pos,
            durationMs = duration,
            bufferedMs = player.bufferedPosition.coerceAtLeast(0L),
        )
    }

    private fun publish() {
        val queue = ArrayList<Track>(player.mediaItemCount)
        val store = repoRef.store.value
        var curIndex = -1
        val currentId = player.currentMediaItem?.mediaId
        for (i in 0 until player.mediaItemCount) {
            val item = player.getMediaItemAt(i)
            val track = store.findTrack(item.mediaId)
            if (track != null) {
                queue.add(track)
                if (item.mediaId == currentId) curIndex = queue.lastIndex
            } else {
                // Трек ещё не в store (редкий случай) — синтезируем из метаданных.
                val md = item.mediaMetadata
                val synth = Track(
                    id = item.mediaId,
                    title = md.title?.toString().orEmpty().ifEmpty { "Без названия" },
                    artist = md.artist?.toString().orEmpty(),
                    album = md.albumTitle?.toString().orEmpty(),
                    cover = md.artworkUri?.toString().orEmpty(),
                )
                queue.add(synth)
                if (item.mediaId == currentId) curIndex = queue.lastIndex
            }
        }
        if (curIndex < 0) {
            if (currentId != null && queue.isNotEmpty()) curIndex = 0
        }
        val current = if (curIndex in queue.indices) queue[curIndex] else null
        val duration = player.duration.let { if (it == C.TIME_UNSET || it < 0) 0L else it }
        val buffering = player.playbackState == Player.STATE_BUFFERING
        _state.value = _state.value.copy(
            currentTrack = current,
            isPlaying = player.isPlaying,
            isBuffering = buffering,
            positionMs = player.currentPosition.coerceAtLeast(0L),
            durationMs = duration,
            bufferedMs = player.bufferedPosition.coerceAtLeast(0L),
            shuffle = player.shuffleModeEnabled,
            repeat = repeatLabel(player.repeatMode),
            volume = player.volume,
            queue = queue,
            currentIndex = curIndex,
            preview = current?.let { previewFlags[it.id] == true } ?: false,
            sleepTimerEndsAt = sleepEndsAt,
        )
    }

    companion object {
        @Volatile
        private var instance: PlayerManager? = null

        fun get(context: Context): PlayerManager {
            val app = context.applicationContext
            return instance ?: synchronized(this) {
                instance ?: PlayerManager(app, TishoraRepository.get(app)).also { instance = it }
            }
        }

        fun repeatLabel(mode: Int): String = when (mode) {
            Player.REPEAT_MODE_ALL -> "all"
            Player.REPEAT_MODE_ONE -> "one"
            else -> "off"
        }

        fun repeatModeOf(label: String): Int = when (label) {
            "all" -> Player.REPEAT_MODE_ALL
            "one" -> Player.REPEAT_MODE_ONE
            else -> Player.REPEAT_MODE_OFF
        }

        fun formatTime(ms: Long): String {
            if (ms <= 0L) return "0:00"
            val total = ms / 1000L
            val h = total / 3600L
            val m = (total % 3600L) / 60L
            val s = total % 60L
            return if (h > 0) "%d:%02d:%02d".format(h, m, s) else "%d:%02d".format(m, s)
        }

        fun formatDuration(seconds: Double): String {
            if (seconds <= 0.0) return ""
            return formatTime((seconds * 1000).toLong())
        }
    }
}
