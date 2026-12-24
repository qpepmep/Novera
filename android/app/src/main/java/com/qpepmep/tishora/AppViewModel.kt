package com.qpepmep.tishora

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.qpepmep.tishora.data.CatalogSearch
import com.qpepmep.tishora.data.LocalLibrary
import com.qpepmep.tishora.data.Playlist
import com.qpepmep.tishora.data.ProviderLib
import com.qpepmep.tishora.data.ProviderMeta
import com.qpepmep.tishora.data.SearchEntity
import com.qpepmep.tishora.data.SpotifyCfg
import com.qpepmep.tishora.data.Store
import com.qpepmep.tishora.data.TishoraRepository
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.VkCfg
import com.qpepmep.tishora.data.WAVE_DIVERSITY
import com.qpepmep.tishora.data.WAVE_GENRES
import com.qpepmep.tishora.data.WAVE_LANGUAGES
import com.qpepmep.tishora.data.WAVE_PRESETS
import com.qpepmep.tishora.data.YandexCfg
import com.qpepmep.tishora.data.YandexDevicePoll
import com.qpepmep.tishora.data.allPlaylists
import com.qpepmep.tishora.data.buildLocalWave
import com.qpepmep.tishora.data.connectedIds
import com.qpepmep.tishora.data.findTrack
import com.qpepmep.tishora.data.hasContent
import com.qpepmep.tishora.data.rememberTracks
import com.qpepmep.tishora.data.rotorSeeds
import com.qpepmep.tishora.data.wavePreset
import com.qpepmep.tishora.net.SpotifyApi
import com.qpepmep.tishora.net.SpotifyAuth
import com.qpepmep.tishora.net.VkApi
import com.qpepmep.tishora.net.YandexApi
import com.qpepmep.tishora.playback.PlayerManager
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.util.UUID

data class ProviderActionUi(
    val syncing: Boolean = false,
    val error: String? = null,
)

data class YandexAuthUi(
    val active: Boolean = false,
    val starting: Boolean = false,
    val waiting: Boolean = false,
    val code: String = "",
    val url: String = "https://ya.ru/device",
    val error: String? = null,
    val connected: Boolean = false,
)

data class VkAuthUi(
    val busy: Boolean = false,
    val error: String? = null,
    val connected: Boolean = false,
)

data class SpotifyAuthUi(
    val busy: Boolean = false,
    val error: String? = null,
    val connected: Boolean = false,
)

data class WaveUiState(
    val loading: Boolean = false,
    val refreshing: Boolean = false,
    val tracks: List<Track> = emptyList(),
    val source: String = "",
    val notice: String? = null,
    val error: String? = null,
    val presetLabel: String = "Для вас",
)

data class SearchUiState(
    val query: String = "",
    val loading: Boolean = false,
    val searched: Boolean = false,
    val tracks: List<Track> = emptyList(),
    val artists: List<SearchEntity> = emptyList(),
    val albums: List<SearchEntity> = emptyList(),
    val playlists: List<SearchEntity> = emptyList(),
    val errors: List<Pair<String, String>> = emptyList(),
    val localCount: Int = 0,
)

data class LocalImportUiState(
    val running: Boolean = false,
    val total: Int = 0,
    val added: Int = 0,
    val failures: List<String> = emptyList(),
)

class AppViewModel(app: Application) : AndroidViewModel(app) {
    private val application = app as TishoraApp
    val repo: TishoraRepository = application.repository
    val player: PlayerManager = application.player

    val store: StateFlow<Store> = repo.store
    val playback = player.state

    private val _providerActions = MutableStateFlow<Map<String, ProviderActionUi>>(emptyMap())
    val providerActions: StateFlow<Map<String, ProviderActionUi>> = _providerActions.asStateFlow()

    private val _yandexAuth = MutableStateFlow(YandexAuthUi())
    val yandexAuth: StateFlow<YandexAuthUi> = _yandexAuth.asStateFlow()

    private val _vkAuth = MutableStateFlow(VkAuthUi())
    val vkAuth: StateFlow<VkAuthUi> = _vkAuth.asStateFlow()

    private val _spotifyAuth = MutableStateFlow(SpotifyAuthUi())
    val spotifyAuth: StateFlow<SpotifyAuthUi> = _spotifyAuth.asStateFlow()

    private val _wave = MutableStateFlow(WaveUiState())
    val wave: StateFlow<WaveUiState> = _wave.asStateFlow()

    private val _search = MutableStateFlow(SearchUiState())
    val search: StateFlow<SearchUiState> = _search.asStateFlow()

    private val _localImport = MutableStateFlow(LocalImportUiState())
    val localImport: StateFlow<LocalImportUiState> = _localImport.asStateFlow()

    private val _browserUrls = MutableSharedFlow<String>(extraBufferCapacity = 8)
    val browserUrls: SharedFlow<String> = _browserUrls.asSharedFlow()

    private val _messages = MutableSharedFlow<String>(extraBufferCapacity = 8)
    val messages: SharedFlow<String> = _messages.asSharedFlow()

    private var yandexAuthJob: Job? = null
    private var spotifyAuthJob: Job? = null
    private var waveJob: Job? = null
    private var searchJob: Job? = null
    private var waveSignature: String = ""
    private var waveSession: YandexApi.YandexWaveSession? = null

    init {
        syncWaveToStore()
        viewModelScope.launch {
            delay(900)
            val snapshot = repo.store.value
            for (provider in snapshot.connectedIds()) {
                syncProvider(provider, silent = true)
            }
        }
    }

    // ------------------------------------------------------------------ Сообщения и ссылки

    fun showMessage(text: String) {
        _messages.tryEmit(text)
    }

    fun openUrl(url: String?) {
        val target = url?.trim().orEmpty()
        if (target.isNotEmpty()) _browserUrls.tryEmit(target)
    }

    // ------------------------------------------------------------------ Настройки

    fun setTheme(id: String) {
        repo.update { it.copy(state = it.state.copy(theme = id)) }
    }

    fun setWaveMood(id: String) {
        repo.update { it.copy(state = it.state.copy(waveMood = id)) }
        syncWaveToStore()
    }

    fun setWaveDiversity(id: String) {
        repo.update { it.copy(state = it.state.copy(waveDiversity = id)) }
        syncWaveToStore()
    }

    fun setWaveLanguage(id: String) {
        repo.update { it.copy(state = it.state.copy(waveLanguage = id)) }
        syncWaveToStore()
    }

    fun setWaveGenre(id: String) {
        repo.update { it.copy(state = it.state.copy(waveGenre = id)) }
        syncWaveToStore()
    }

    // ------------------------------------------------------------------ Лайки, плейлисты, история

    fun toggleLike(track: Track) {
        repo.update { store ->
            val liked = store.state.liked
            if (track.id in liked) {
                store.copy(state = store.state.copy(liked = liked.filter { it != track.id }))
            } else {
                val remembered = store.rememberTracks(listOf(track))
                remembered.copy(
                    state = remembered.state.copy(
                        liked = listOf(track.id) + remembered.state.liked.filter { it != track.id },
                    ),
                )
            }
        }
    }

    fun toggleLikeById(id: String) {
        val track = repo.store.value.findTrack(id) ?: return
        toggleLike(track)
    }

    fun createPlaylist(name: String, initialTrack: Track? = null): String {
        val title = name.trim().ifEmpty { "Мой плейлист" }
        val id = "user:pl:" + UUID.randomUUID().toString().replace("-", "").take(12)
        repo.update { store ->
            val base = if (initialTrack != null) store.rememberTracks(listOf(initialTrack)) else store
            val playlist = Playlist(
                id = id,
                provider = "user",
                title = title,
                description = "Пользовательский плейлист",
                trackIds = listOfNotNull(initialTrack?.id),
                count = if (initialTrack != null) 1L else 0L,
            )
            base.copy(customPlaylists = base.customPlaylists + playlist)
        }
        return id
    }

    fun deletePlaylist(id: String) {
        repo.update { store -> store.copy(customPlaylists = store.customPlaylists.filterNot { it.id == id }) }
        showMessage("Плейлист удалён")
    }

    fun addToPlaylist(playlistId: String, track: Track) {
        var added = false
        repo.update { store ->
            val remembered = store.rememberTracks(listOf(track))
            val updated = remembered.customPlaylists.map { pl ->
                if (pl.id == playlistId && track.id !in pl.trackIds) {
                    added = true
                    pl.copy(trackIds = pl.trackIds + track.id, count = (pl.trackIds.size + 1).toLong())
                } else {
                    pl
                }
            }
            remembered.copy(customPlaylists = updated)
        }
        val pl = repo.store.value.customPlaylists.firstOrNull { it.id == playlistId }
        if (added) showMessage("Добавлено в «${pl?.title ?: "плейлист"}»")
        else showMessage("Трек уже есть в этом плейлисте")
    }

    fun removeFromPlaylist(playlistId: String, trackId: String) {
        repo.update { store ->
            store.copy(
                customPlaylists = store.customPlaylists.map { pl ->
                    if (pl.id == playlistId && trackId in pl.trackIds) {
                        val ids = pl.trackIds.filter { it != trackId }
                        pl.copy(trackIds = ids, count = ids.size.toLong())
                    } else {
                        pl
                    }
                },
            )
        }
    }

    fun clearHistory() {
        repo.update { it.copy(state = it.state.copy(history = emptyList())) }
    }

    // ------------------------------------------------------------------ Провайдеры: синхронизация и отключение

    private fun setAction(provider: String, transform: (ProviderActionUi) -> ProviderActionUi) {
        _providerActions.update { map ->
            val current = map[provider] ?: ProviderActionUi()
            map + (provider to transform(current))
        }
    }

    fun syncProvider(provider: String, silent: Boolean = false) {
        if (_providerActions.value[provider]?.syncing == true) return
        setAction(provider) { it.copy(syncing = true, error = null) }
        viewModelScope.launch {
            var yandexCfg: YandexCfg? = null
            var spotifyCfg: SpotifyCfg? = null
            try {
                when (provider) {
                    "yandex" -> {
                        val cfg = repo.store.value.providers.yandex.copy()
                        yandexCfg = cfg
                        val imported = withContext(Dispatchers.IO) { YandexApi.sync(cfg) }
                        repo.update { s ->
                            s.copy(
                                providers = s.providers.copy(
                                    yandex = cfg.copy(connected = true),
                                    yandexLib = ProviderLib(
                                        user = imported.user,
                                        tracks = imported.tracks,
                                        playlists = imported.playlists,
                                        synced = System.currentTimeMillis(),
                                        live = true,
                                    ),
                                ),
                            )
                        }
                    }
                    "vk" -> {
                        val cfg = repo.store.value.providers.vk.copy()
                        val imported = withContext(Dispatchers.IO) { VkApi.sync(cfg) }
                        repo.update { s ->
                            s.copy(
                                providers = s.providers.copy(
                                    vk = cfg.copy(token = VkApi.parseToken(cfg.token).ifEmpty { cfg.token }),
                                    vkLib = ProviderLib(
                                        user = imported.user,
                                        tracks = imported.tracks,
                                        playlists = imported.playlists,
                                        synced = System.currentTimeMillis(),
                                        live = true,
                                    ),
                                ),
                            )
                        }
                    }
                    "spotify" -> {
                        val cfg = repo.store.value.providers.spotify.copy()
                        spotifyCfg = cfg
                        val imported = withContext(Dispatchers.IO) { SpotifyApi.sync(cfg) }
                        repo.update { s ->
                            s.copy(
                                providers = s.providers.copy(
                                    spotify = cfg.copy(connected = true),
                                    spotifyLib = ProviderLib(
                                        user = imported.user,
                                        tracks = imported.tracks,
                                        playlists = imported.playlists,
                                        synced = System.currentTimeMillis(),
                                        live = true,
                                    ),
                                ),
                            )
                        }
                    }
                }
                _providerActions.update { it + (provider to ProviderActionUi(syncing = false, error = null)) }
                syncWaveToStore()
            } catch (e: CancellationException) {
                setAction(provider) { it.copy(syncing = false) }
                throw e
            } catch (e: Exception) {
                yandexCfg?.let { persistYandex(it) }
                spotifyCfg?.let { persistSpotify(it) }
                val message = e.message?.takeIf { it.isNotBlank() } ?: "Не удалось синхронизировать библиотеку"
                setAction(provider) { ProviderActionUi(syncing = false, error = message) }
                if (!silent) showMessage("${ProviderMeta.label(provider)}: $message")
            }
        }
    }

    fun disconnect(provider: String) {
        player.purgeProvider(provider)
        when (provider) {
            "yandex" -> {
                cancelYandexAuth()
                repo.update { s ->
                    val base = s.copy(
                        providers = s.providers.copy(yandex = YandexCfg(), yandexLib = ProviderLib()),
                    )
                    base.copy(
                        state = base.state.copy(
                            liked = base.state.liked.filter { base.findTrack(it) != null },
                            history = base.state.history.filter { base.findTrack(it) != null },
                        ),
                    )
                }
            }
            "vk" -> {
                _vkAuth.value = VkAuthUi()
                repo.update { s ->
                    val base = s.copy(providers = s.providers.copy(vk = VkCfg(), vkLib = ProviderLib()))
                    base.copy(
                        state = base.state.copy(
                            liked = base.state.liked.filter { base.findTrack(it) != null },
                            history = base.state.history.filter { base.findTrack(it) != null },
                        ),
                    )
                }
            }
            "spotify" -> {
                cancelSpotifyAuth()
                repo.update { s ->
                    val base = s.copy(
                        providers = s.providers.copy(
                            spotify = SpotifyCfg(clientId = s.providers.spotify.clientId),
                            spotifyLib = ProviderLib(),
                        ),
                    )
                    base.copy(
                        state = base.state.copy(
                            liked = base.state.liked.filter { base.findTrack(it) != null },
                            history = base.state.history.filter { base.findTrack(it) != null },
                        ),
                    )
                }
            }
        }
        _providerActions.update { it - provider }
        showMessage("${ProviderMeta.label(provider)} отключён")
        syncWaveToStore()
    }

    private fun persistYandex(cfg: YandexCfg) {
        repo.update { s ->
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

    private fun persistSpotify(cfg: SpotifyCfg) {
        repo.update { s ->
            val cur = s.providers.spotify
            if (cur.accessToken == cfg.accessToken && cur.refreshToken == cfg.refreshToken && cur.expiresAt == cfg.expiresAt) {
                s
            } else {
                s.copy(
                    providers = s.providers.copy(
                        spotify = cur.copy(
                            clientId = cfg.clientId.ifEmpty { cur.clientId },
                            accessToken = cfg.accessToken,
                            refreshToken = cfg.refreshToken,
                            expiresAt = cfg.expiresAt,
                        ),
                    ),
                )
            }
        }
    }

    // ------------------------------------------------------------------ Яндекс: вход по коду

    fun startYandexAuth() {
        yandexAuthJob?.cancel()
        _yandexAuth.value = YandexAuthUi(active = true, starting = true)
        yandexAuthJob = viewModelScope.launch {
            val deviceId = repo.store.value.yandexDeviceId
            val start = try {
                withContext(Dispatchers.IO) { YandexApi.deviceStart(deviceId) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _yandexAuth.value = YandexAuthUi(
                    active = true,
                    error = e.message?.takeIf { it.isNotBlank() } ?: "Не удалось получить код устройства",
                )
                return@launch
            }
            _yandexAuth.value = YandexAuthUi(
                active = true,
                waiting = true,
                code = start.userCode,
                url = start.url,
            )
            _browserUrls.tryEmit(start.url)
            val expiresAt = System.currentTimeMillis() + start.expiresInSec * 1000L
            var interval = start.intervalSec.coerceAtLeast(1L)
            while (isActive) {
                if (System.currentTimeMillis() >= expiresAt) {
                    _yandexAuth.update { it.copy(waiting = false, error = "Код истёк. Получите новый код.") }
                    return@launch
                }
                delay(interval * 1000L)
                val poll = try {
                    withContext(Dispatchers.IO) { YandexApi.devicePoll(start.deviceCode) }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    YandexDevicePoll.Error(e.message ?: "Ошибка связи с Яндексом")
                }
                when (poll) {
                    is YandexDevicePoll.Ok -> {
                        repo.update { it.copy(providers = it.providers.copy(yandex = poll.cfg.copy(connected = true))) }
                        _yandexAuth.update { it.copy(waiting = false, connected = true, error = null) }
                        syncProvider("yandex")
                        return@launch
                    }
                    is YandexDevicePoll.Pending -> {}
                    is YandexDevicePoll.SlowDown -> interval = poll.intervalSec.coerceAtLeast(1L)
                    is YandexDevicePoll.Expired -> {
                        _yandexAuth.update { it.copy(waiting = false, error = "Код истёк. Получите новый код.") }
                        return@launch
                    }
                    is YandexDevicePoll.Denied -> {
                        _yandexAuth.update { it.copy(waiting = false, error = "Вход через Яндекс отклонён.") }
                        return@launch
                    }
                    is YandexDevicePoll.Error -> {
                        _yandexAuth.update { it.copy(waiting = false, error = poll.message) }
                        return@launch
                    }
                }
            }
        }
    }

    fun cancelYandexAuth() {
        val state = _yandexAuth.value
        if (state.connected) return
        yandexAuthJob?.cancel()
        yandexAuthJob = null
        _yandexAuth.value = YandexAuthUi()
    }

    // ------------------------------------------------------------------ VK: WebView / токен

    fun clearVkAuth() {
        _vkAuth.value = VkAuthUi()
    }

    fun connectVk(input: String) {
        val token = VkApi.parseToken(input)
        if (token.isEmpty()) {
            _vkAuth.value = VkAuthUi(error = "Не удалось найти токен. Вставьте ссылку вида https://oauth.vk.ru/blank.html#access_token=… или сам токен.")
            return
        }
        _vkAuth.value = VkAuthUi(busy = true)
        repo.update { it.copy(providers = it.providers.copy(vk = VkCfg(token = token))) }
        _vkAuth.value = VkAuthUi(connected = true)
        syncProvider("vk")
    }

    // ------------------------------------------------------------------ Spotify: PKCE

    fun setSpotifyClientId(clientId: String) {
        val id = clientId.trim()
        repo.update { s ->
            if (s.providers.spotify.clientId == id) s
            else s.copy(providers = s.providers.copy(spotify = s.providers.spotify.copy(clientId = id)))
        }
    }

    fun startSpotifyAuth(clientId: String) {
        spotifyAuthJob?.cancel()
        val id = clientId.trim()
        if (id.isEmpty()) {
            _spotifyAuth.value = SpotifyAuthUi(error = "Укажите Client ID приложения Spotify из Developer Dashboard.")
            return
        }
        setSpotifyClientId(id)
        _spotifyAuth.value = SpotifyAuthUi(busy = true)
        spotifyAuthJob = viewModelScope.launch {
            try {
                val cfg = SpotifyAuth.login(id) { url -> _browserUrls.tryEmit(url) }
                repo.update { it.copy(providers = it.providers.copy(spotify = cfg.copy(connected = true))) }
                _spotifyAuth.value = SpotifyAuthUi(connected = true)
                syncProvider("spotify")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _spotifyAuth.value = SpotifyAuthUi(error = e.message?.takeIf { it.isNotBlank() } ?: "Не удалось войти через Spotify")
            }
        }
    }

    fun cancelSpotifyAuth() {
        val state = _spotifyAuth.value
        if (state.connected) return
        spotifyAuthJob?.cancel()
        spotifyAuthJob = null
        _spotifyAuth.value = SpotifyAuthUi()
    }

    // ------------------------------------------------------------------ «Моя волна»

    private fun waveSignatureOf(store: Store): String {
        if (!store.hasContent()) return ""
        val st = store.state
        return buildString {
            append(store.connectedIds().joinToString(","))
            append("|y:").append(store.providers.yandexLib.tracks.size).append(":").append(store.providers.yandexLib.playlists.size)
            append("|v:").append(store.providers.vkLib.tracks.size).append(":").append(store.providers.vkLib.playlists.size)
            append("|s:").append(store.providers.spotifyLib.tracks.size).append(":").append(store.providers.spotifyLib.playlists.size)
            append("|l:").append(store.local.size).append(":").append(store.local.joinToString(",") { it.id }.hashCode())
            append("|w:").append(st.waveMood).append(":").append(st.waveDiversity).append(":").append(st.waveLanguage).append(":").append(st.waveGenre)
        }
    }

    /** Пересобирает волну, если изменились подключения, библиотека или настройки волны. */
    fun syncWaveToStore() {
        val store = repo.store.value
        val signature = waveSignatureOf(store)
        if (signature == waveSignature && (signature.isEmpty() || _wave.value.loading || _wave.value.tracks.isNotEmpty() || _wave.value.error != null)) {
            if (signature.isEmpty() && _wave.value.tracks.isNotEmpty()) {
                waveSession = null
                _wave.value = WaveUiState()
            }
            return
        }
        waveSignature = signature
        loadWave(refresh = false)
    }

    fun shuffleWave() {
        loadWave(refresh = true)
    }

    fun loadWave(refresh: Boolean) {
        if (!repo.store.value.hasContent()) {
            waveJob?.cancel()
            waveSession = null
            _wave.value = WaveUiState()
            return
        }
        waveJob?.cancel()
        val snapshot = repo.store.value
        val st = snapshot.state
        val preset = wavePreset(st.waveMood)
        waveJob = viewModelScope.launch {
            _wave.update {
                it.copy(
                    loading = it.tracks.isEmpty(),
                    refreshing = true,
                    error = null,
                    notice = null,
                    presetLabel = preset.label,
                )
            }
            var rotorError: String? = null
            var rotorSession: YandexApi.YandexWaveSession? = null
            var rotorTracks: List<Track> = emptyList()
            var rotorCfg: YandexCfg? = null
            if (snapshot.providers.yandex.isConnected) {
                val cfg = snapshot.providers.yandex.copy()
                rotorCfg = cfg
                try {
                    val result = withContext(Dispatchers.IO) {
                        val seeds = rotorSeeds(st.waveMood, st.waveDiversity, st.waveLanguage, st.waveGenre)
                        val session = YandexApi.rotorSessionNew(cfg, seeds)
                        val collected = LinkedHashMap<String, Track>()
                        for (t in session.tracks) collected[t.id] = t
                        var current = session
                        var calls = 0
                        while (collected.size < 28 && !current.terminated && calls < 5) {
                            calls++
                            val batch = try {
                                YandexApi.rotorSessionTracks(cfg, current)
                            } catch (_: Exception) {
                                break
                            }
                            if (batch.unknownSession) break
                            for (t in batch.tracks) collected[t.id] = t
                            val nextQueue = if (batch.queue.isNotEmpty()) batch.queue else current.queue
                            if (batch.queue.isEmpty() && batch.tracks.isEmpty()) break
                            current = current.copy(
                                batchId = batch.batchId,
                                queue = nextQueue,
                                tracks = batch.tracks,
                                terminated = batch.terminated,
                            )
                            if (batch.terminated) break
                        }
                        Pair(current, collected.values.toList())
                    }
                    rotorSession = result.first
                    rotorTracks = result.second
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    rotorError = e.message?.takeIf { it.isNotBlank() } ?: "Яндекс Rotor недоступен"
                } finally {
                    persistYandex(cfg)
                }
            }
            if (rotorTracks.isNotEmpty()) {
                waveSession = rotorSession
                _wave.value = WaveUiState(
                    loading = false,
                    refreshing = false,
                    tracks = rotorTracks,
                    source = "yandex",
                    notice = null,
                    error = null,
                    presetLabel = preset.label,
                )
                return@launch
            }
            // Запасной вариант — локальная подборка по вкусам.
            val baseStore = repo.store.value
            val seed = System.nanoTime() xor (if (refresh) 0x9E3779B97F4A7C15uL.toLong() else 0L)
            val local = withContext(Dispatchers.Default) {
                buildLocalWave(baseStore, st.waveMood, st.waveDiversity, st.waveLanguage, st.waveGenre, seed)
            }
            waveSession = null
            val notice = when {
                rotorError != null && local.tracks.isNotEmpty() ->
                    "Яндекс Rotor сейчас недоступен, поэтому собрана локальная подборка. $rotorError"
                else -> null
            }
            val error = when {
                rotorError != null && local.tracks.isEmpty() -> rotorError
                local.tracks.isEmpty() -> "Пока не из чего собрать волну. Подключите Яндекс Музыку или добавьте локальные файлы."
                else -> null
            }
            _wave.value = WaveUiState(
                loading = false,
                refreshing = false,
                tracks = local.tracks,
                source = if (local.tracks.isNotEmpty()) "local" else "",
                notice = notice,
                error = error,
                presetLabel = preset.label,
            )
        }
    }

    fun playWave(startId: String? = null) {
        val tracks = _wave.value.tracks
        if (tracks.isEmpty()) return
        player.play(tracks, startId ?: tracks.first().id)
    }

    // ------------------------------------------------------------------ Поиск

    fun runSearch(rawQuery: String) {
        val q = rawQuery.trim()
        if (q.isEmpty()) {
            searchJob?.cancel()
            _search.value = SearchUiState()
            return
        }
        searchJob?.cancel()
        _search.value = SearchUiState(query = q, loading = true, searched = true)
        searchJob = viewModelScope.launch {
            val snapshot = repo.store.value
            val jobs = ArrayList<kotlinx.coroutines.Deferred<Pair<String, Result<CatalogSearch>>>>()
            if (snapshot.providers.yandex.isConnected) {
                jobs.add(
                    async(Dispatchers.IO) {
                        "yandex" to attempt {
                            val cfg = snapshot.providers.yandex.copy()
                            try {
                                YandexApi.catalogSearch(cfg, q)
                            } finally {
                                persistYandex(cfg)
                            }
                        }
                    },
                )
            }
            if (snapshot.providers.vk.isConnected) {
                jobs.add(
                    async(Dispatchers.IO) {
                        "vk" to attempt { VkApi.catalogSearch(snapshot.providers.vk.copy(), q) }
                    },
                )
            }
            if (snapshot.providers.spotify.isConnected) {
                jobs.add(
                    async(Dispatchers.IO) {
                        "spotify" to attempt {
                            val cfg = snapshot.providers.spotify.copy()
                            try {
                                CatalogSearch(tracks = SpotifyApi.search(cfg, q))
                            } finally {
                                persistSpotify(cfg)
                            }
                        }
                    },
                )
            }
            val outcomes = jobs.awaitAll()
            val localMatches = snapshot.local.filter { t ->
                t.title.contains(q, ignoreCase = true) ||
                    t.artist.contains(q, ignoreCase = true) ||
                    t.album.contains(q, ignoreCase = true)
            }
            val tracks = ArrayList<Track>()
            val artists = ArrayList<SearchEntity>()
            val albums = ArrayList<SearchEntity>()
            val playlists = ArrayList<SearchEntity>()
            val seenTracks = HashSet<String>()
            val seenArtists = HashSet<String>()
            val seenAlbums = HashSet<String>()
            val seenPlaylists = HashSet<String>()
            for (t in localMatches + outcomes.flatMap { it.second.getOrNull()?.tracks.orEmpty() }) {
                if (seenTracks.add(t.id)) tracks.add(t)
            }
            for ((_, result) in outcomes) {
                val data = result.getOrNull() ?: continue
                for (e in data.artists) if (seenArtists.add("${e.provider}|${e.title}|${e.url}")) artists.add(e)
                for (e in data.albums) if (seenAlbums.add("${e.provider}|${e.title}|${e.url}")) albums.add(e)
                for (e in data.playlists) if (seenPlaylists.add("${e.provider}|${e.title}|${e.url}")) playlists.add(e)
            }
            val errors = ArrayList<Pair<String, String>>()
            for ((provider, result) in outcomes) {
                result.exceptionOrNull()?.let { e ->
                    errors.add(provider to (e.message?.takeIf { it.isNotBlank() } ?: "ошибка поиска"))
                }
            }
            _search.value = SearchUiState(
                query = q,
                loading = false,
                searched = true,
                tracks = tracks,
                artists = artists.take(18),
                albums = albums.take(18),
                playlists = playlists.take(18),
                errors = errors,
                localCount = localMatches.size,
            )
        }
    }

    fun clearSearch() {
        searchJob?.cancel()
        _search.value = SearchUiState()
    }

    private inline fun <T> attempt(block: () -> T): Result<T> = try {
        Result.success(block())
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        Result.failure(e)
    }

    // ------------------------------------------------------------------ Локальные файлы

    fun importLocal(uris: List<Uri>) {
        if (uris.isEmpty()) return
        if (_localImport.value.running) {
            showMessage("Дождитесь окончания импорта")
            return
        }
        _localImport.value = LocalImportUiState(running = true, total = uris.size)
        viewModelScope.launch {
            val outcome = LocalLibrary.import(getApplication(), repo, uris)
            _localImport.value = LocalImportUiState(
                running = false,
                total = uris.size,
                added = outcome.added.size,
                failures = outcome.failures,
            )
            if (outcome.added.isNotEmpty()) {
                showMessage("Добавлено треков: ${outcome.added.size}")
                syncWaveToStore()
            }
            if (outcome.failures.isNotEmpty()) {
                showMessage("Не удалось добавить файлов: ${outcome.failures.size}")
            }
        }
    }

    fun dismissLocalImport() {
        if (!_localImport.value.running) _localImport.value = LocalImportUiState()
    }

    fun removeLocal(track: Track) {
        player.purgeLocalTrack(track.id)
        LocalLibrary.deleteFiles(getApplication(), track)
        repo.update { store ->
            store.copy(
                local = store.local.filterNot { it.id == track.id },
                customPlaylists = store.customPlaylists.map { pl ->
                    if (track.id in pl.trackIds) {
                        val ids = pl.trackIds.filter { it != track.id }
                        pl.copy(trackIds = ids, count = ids.size.toLong())
                    } else pl
                },
                state = store.state.copy(
                    liked = store.state.liked.filter { it != track.id },
                    history = store.state.history.filter { it != track.id },
                ),
            )
        }
        showMessage("Файл удалён с устройства")
        syncWaveToStore()
    }

    // ------------------------------------------------------------------ Плейлисты и действия с треками

    fun playlistById(id: String): Playlist? = repo.store.value.allPlaylists().firstOrNull { it.id == id }

    fun previewPlaylists(): List<Playlist> = repo.store.value.allPlaylists()
}
