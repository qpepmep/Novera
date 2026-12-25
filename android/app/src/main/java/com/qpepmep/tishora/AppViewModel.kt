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
import com.qpepmep.tishora.data.YandexCfg
import com.qpepmep.tishora.data.YandexDevicePoll
import com.qpepmep.tishora.data.activeWaveProvider
import com.qpepmep.tishora.data.allPlaylists
import com.qpepmep.tishora.data.buildLocalWave
import com.qpepmep.tishora.data.connectedIds
import com.qpepmep.tishora.data.filterGenre
import com.qpepmep.tishora.data.findTrack
import com.qpepmep.tishora.data.hasContent
import com.qpepmep.tishora.data.rankWavePool
import com.qpepmep.tishora.data.rememberTracks
import com.qpepmep.tishora.data.rotorSeeds
import com.qpepmep.tishora.data.vkWavePreferences
import com.qpepmep.tishora.data.waveGenre
import com.qpepmep.tishora.data.wavePreset
import com.qpepmep.tishora.net.ApiException
import com.qpepmep.tishora.net.SpotifyApi
import com.qpepmep.tishora.net.SpotifyAuth
import com.qpepmep.tishora.net.VkApi
import com.qpepmep.tishora.net.YandexApi
import com.qpepmep.tishora.playback.PlaybackSignal
import com.qpepmep.tishora.playback.PlaybackUiState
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
    /** Фактический источник показанной подборки: "yandex", "vk", "local" или "". */
    val source: String = "",
    val notice: String? = null,
    val error: String? = null,
    val presetLabel: String = "Для вас",
    /** Выбранный источник волны на момент загрузки: "yandex", "vk", "spotify" или "local". */
    val provider: String = "",
    val poolSize: Int = 0,
    /** Жанры подобранных треков (для локальной волны), по убыванию количества. */
    val genres: List<String> = emptyList(),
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

    /** Категории и опции ВК Микса, которые вернул VK (включая выбранные по умолчанию). */
    private val _vkMixSettings = MutableStateFlow<List<VkApi.VkMixCategory>>(emptyList())
    val vkMixSettings: StateFlow<List<VkApi.VkMixCategory>> = _vkMixSettings.asStateFlow()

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
    private var waveGeneration: Long = 0L
    private var waveSession: YandexApi.YandexWaveSession? = null
    private val vkMixSeen: MutableSet<String> = HashSet()
    private var vkMixExhausted: Boolean = false
    private var vkWaveGenreMode: Boolean = false
    private var vkChartOffset: Int = 0
    private val vkGenreRemainder: MutableList<Track> = ArrayList()
    private val rotorSeen: MutableSet<String> = HashSet()
    private val rotorBatches: MutableMap<String, String> = HashMap()
    private var waveQueueActive: Boolean = false
    private var lastWaveFetchIndex: Int = -1
    private var waveFetchJob: Job? = null

    init {
        syncWaveToStore()
        viewModelScope.launch {
            player.signals.collect { signal -> handlePlaybackSignal(signal) }
        }
        viewModelScope.launch {
            player.state.collect { st -> maybeFetchMoreWave(st) }
        }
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

    /** Переключение источника волны: "yandex" («Моя волна») или "vk" («ВК Микс»). */
    fun setWaveProvider(id: String) {
        if (repo.store.value.state.waveProvider == id) return
        repo.update { it.copy(state = it.state.copy(waveProvider = id)) }
        syncWaveToStore()
    }

    fun setWaveYandexGenre(id: String) {
        if (repo.store.value.state.waveYandexGenre == id) return
        repo.update { it.copy(state = it.state.copy(waveYandexGenre = id)) }
        syncWaveToStore()
    }

    fun setWaveVkGenre(id: String) {
        if (repo.store.value.state.waveVkGenre == id) return
        repo.update { it.copy(state = it.state.copy(waveVkGenre = id)) }
        syncWaveToStore()
    }

    /** Включает/выключает опцию ВК Микса (настроение, узнаваемость, язык и т.п.). */
    fun toggleVkOption(categoryId: String, optionId: String) {
        repo.update { s ->
            val current = s.state.waveVkOptions[categoryId].orEmpty()
            val next = if (optionId in current) current.filter { it != optionId } else current + optionId
            val map = LinkedHashMap(s.state.waveVkOptions)
            if (next.isEmpty()) map.remove(categoryId) else map[categoryId] = next
            s.copy(state = s.state.copy(waveVkOptions = map))
        }
        syncWaveToStore()
    }

    // ------------------------------------------------------------------ Лайки, плейлисты, история

    fun toggleLike(track: Track) {
        val updated = repo.update { store ->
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
        if (track.id in rotorSeen) {
            val likedNow = track.id in updated.state.liked
            rotorFeedback(if (likedNow) "like" else "unlike", track, null)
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
                        var cfg = repo.store.value.providers.vk.copy()
                        if (!TishoraRepository.isVkDeviceId(cfg.deviceId)) {
                            cfg = cfg.copy(deviceId = TishoraRepository.randomHex(8))
                        }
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
                _vkMixSettings.value = emptyList()
                vkMixSeen.clear()
                vkMixExhausted = false
                vkWaveGenreMode = false
                vkChartOffset = 0
                vkGenreRemainder.clear()
                repo.update { s ->
                    val base = s.copy(
                        providers = s.providers.copy(
                            vk = VkCfg(deviceId = s.providers.vk.deviceId),
                            vkLib = ProviderLib(),
                        ),
                        state = s.state.copy(waveVkOptions = emptyMap()),
                    )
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
        repo.update { s ->
            val existing = s.providers.vk.deviceId
            val deviceId = if (TishoraRepository.isVkDeviceId(existing)) existing else TishoraRepository.randomHex(8)
            s.copy(providers = s.providers.copy(vk = VkCfg(token = token, deviceId = deviceId)))
        }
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
        val provider = store.activeWaveProvider()
        val vkOptions = st.waveVkOptions.toSortedMap().entries.joinToString(";") { (k, v) ->
            "$k=${v.sorted().joinToString(",")}"
        }
        return buildString {
            append(provider)
            append('|').append(store.connectedIds().joinToString(","))
            append("|y:").append(store.providers.yandexLib.tracks.size).append(":").append(store.providers.yandexLib.playlists.size)
            append("|v:").append(store.providers.vkLib.tracks.size).append(":").append(store.providers.vkLib.playlists.size)
            append("|s:").append(store.providers.spotifyLib.tracks.size).append(":").append(store.providers.spotifyLib.playlists.size)
            append("|l:").append(store.local.size).append(":").append(store.local.joinToString(",") { it.id }.hashCode())
            append("|w:").append(st.waveMood).append(":").append(st.waveDiversity).append(":").append(st.waveLanguage)
            append(":").append(st.waveYandexGenre).append(":").append(st.waveVkGenre)
            append("|o:").append(vkOptions)
            append("|t:").append(st.liked.hashCode()).append(":").append(st.history.hashCode())
        }
    }

    /** Пересобирает волну, если изменились подключения, библиотека или настройки волны. */
    fun syncWaveToStore() {
        val store = repo.store.value
        val signature = waveSignatureOf(store)
        if (signature == waveSignature) {
            if (signature.isEmpty()) {
                waveJob?.cancel()
                waveFetchJob?.cancel()
                waveFetchJob = null
                if (_wave.value != WaveUiState() || waveSession != null) {
                    waveGeneration++
                    resetWaveTracking()
                    _wave.value = WaveUiState()
                }
            }
            return
        }
        waveSignature = signature
        loadWave(refresh = false)
    }

    fun shuffleWave() {
        loadWave(refresh = true)
    }

    /** Сбрасывает состояние текущей волны (сессию Rotor, увиденные треки VK, догрузку). */
    private fun resetWaveTracking() {
        waveSession = null
        vkMixSeen.clear()
        vkMixExhausted = false
        vkWaveGenreMode = false
        vkChartOffset = 0
        vkGenreRemainder.clear()
        rotorSeen.clear()
        rotorBatches.clear()
        waveQueueActive = false
        lastWaveFetchIndex = -1
    }

    fun loadWave(refresh: Boolean) {
        val snapshot = repo.store.value
        waveGeneration++
        waveJob?.cancel()
        waveFetchJob?.cancel()
        waveFetchJob = null
        if (!snapshot.hasContent()) {
            resetWaveTracking()
            _wave.value = WaveUiState()
            return
        }
        resetWaveTracking()
        val st = snapshot.state
        val provider = snapshot.activeWaveProvider()
        val preset = wavePreset(st.waveMood)
        val generation = waveGeneration
        val seed = System.nanoTime() xor (if (refresh) 0x9E3779B97F4A7C15uL.toLong() else 0L)
        waveJob = viewModelScope.launch {
            _wave.update {
                it.copy(
                    loading = it.tracks.isEmpty(),
                    refreshing = true,
                    error = null,
                    notice = null,
                    presetLabel = preset.label,
                    provider = provider,
                )
            }
            var remoteError: String? = null
            var remoteTracks: List<Track> = emptyList()
            var remoteProvider = provider
            var remoteGenres: List<String> = emptyList()
            var remotePoolSize = 0
            when (provider) {
                "yandex" -> {
                    if (snapshot.providers.yandex.isConnected) {
                        val cfg = snapshot.providers.yandex.copy()
                        try {
                            val result = withContext(Dispatchers.IO) {
                                val seeds = rotorSeeds(
                                    st.waveMood,
                                    st.waveDiversity,
                                    st.waveLanguage,
                                    st.waveYandexGenre,
                                )
                                val session = YandexApi.rotorSessionNew(cfg, seeds)
                                val collected = LinkedHashMap<String, Track>()
                                val batches = HashMap<String, String>()
                                for (t in session.tracks) {
                                    collected[t.id] = t
                                    batches[t.id] = session.batchId
                                }
                                var current = session
                                var calls = 0
                                while (collected.size < 28 && !current.terminated && calls < 5) {
                                    calls++
                                    val batch = try {
                                        YandexApi.rotorSessionTracks(cfg, current)
                                    } catch (e: CancellationException) {
                                        throw e
                                    } catch (_: Exception) {
                                        break
                                    }
                                    if (batch.unknownSession) break
                                    for (t in batch.tracks) {
                                        if (!collected.containsKey(t.id)) {
                                            collected[t.id] = t
                                            batches[t.id] = batch.batchId
                                        }
                                    }
                                    val empty = batch.tracks.isEmpty() && batch.queue.isEmpty()
                                    current = current.copy(
                                        batchId = batch.batchId.ifEmpty { current.batchId },
                                        queue = current.queue + batch.queue,
                                        tracks = batch.tracks,
                                        terminated = batch.terminated || empty,
                                    )
                                    if (batch.terminated || empty) break
                                }
                                // Обратная связь Rotor в фоне: помогает рекомендациям учиться.
                                if (session.radioSessionId.isNotEmpty()) {
                                    YandexApi.rotorFeedback(cfg, session.radioSessionId, session.batchId, "radioStarted")
                                }
                                YandexWaveLoad(current, collected.values.toList(), batches)
                            }
                            if (generation != waveGeneration) return@launch
                            waveSession = result.session
                            rotorSeen.clear()
                            rotorSeen.addAll(result.trackBatches.keys)
                            rotorBatches.clear()
                            rotorBatches.putAll(result.trackBatches)
                            remoteTracks = result.tracks
                            remoteProvider = "yandex"
                            remotePoolSize = result.tracks.size
                        } catch (e: CancellationException) {
                            throw e
                        } catch (e: Exception) {
                            if (generation == waveGeneration) waveSession = null
                            remoteError = e.message?.takeIf { it.isNotBlank() } ?: "Яндекс Rotor недоступен"
                        } finally {
                            persistYandex(cfg)
                        }
                    }
                }
                "vk" -> {
                    if (snapshot.providers.vk.isConnected) {
                        var cfg = snapshot.providers.vk.copy()
                        if (!TishoraRepository.isVkDeviceId(cfg.deviceId)) {
                            cfg = cfg.copy(deviceId = TishoraRepository.randomHex(8))
                            repo.update { s ->
                                s.copy(providers = s.providers.copy(vk = s.providers.vk.copy(deviceId = cfg.deviceId)))
                            }
                        }
                        val deviceId = cfg.deviceId
                        val savedOptions = st.waveVkOptions
                        val vkGenre = st.waveVkGenre
                        try {
                            val result = withContext(Dispatchers.IO) {
                                // Настройки Микса нужны для опций и UI; если метод временно недоступен,
                                // не блокируем волну — попробуем собрать треки с сохранёнными опциями.
                                val settings = try {
                                    VkApi.vkMixSettings(cfg, deviceId, "common")
                                } catch (e: CancellationException) {
                                    throw e
                                } catch (_: Exception) {
                                    emptyList()
                                }
                                val options = if (savedOptions.isEmpty()) {
                                    VkApi.vkMixSelectedOptions(settings)
                                } else {
                                    savedOptions
                                }
                                if (vkGenre == "any" || vkGenre.isEmpty()) {
                                    val tracks = VkApi.vkMixTracks(cfg, "common", deviceId, false, options, "any")
                                    if (tracks.isEmpty()) {
                                        throw ApiException("ВК Микс не вернул треки. Попробуйте обновить волну.")
                                    }
                                    VkLoad(settings, options, tracks, emptyList(), tracks.size, 0, genreMode = false)
                                } else {
                                    // Конкретный жанр: чарт VK (audio.getPopular) работает для всех жанров,
                                    // плюс одна порция Микса, если жанр есть в его таксономии.
                                    val chart = VkApi.vkGenreChart(cfg, vkGenre, pages = 2, count = 50)
                                    val mix = if (VkApi.mixSupportsGenre(vkGenre)) {
                                        try {
                                            val batch = VkApi.vkMixBatch(cfg, "common", deviceId, false, options)
                                            filterGenre(batch, vkGenre)
                                        } catch (e: CancellationException) {
                                            throw e
                                        } catch (_: Exception) {
                                            emptyList()
                                        }
                                    } else {
                                        emptyList()
                                    }
                                    val combined = LinkedHashMap<String, Track>()
                                    for (t in chart) combined.putIfAbsent(t.id, t)
                                    for (t in mix) combined.putIfAbsent(t.id, t)
                                    if (combined.isEmpty()) {
                                        throw ApiException(
                                            "VK не вернул треки жанра «${waveGenre(vkGenre).label}». Попробуйте выбрать другой жанр.",
                                        )
                                    }
                                    val prefs = vkWavePreferences(options)
                                    // Ранжируем весь чарт: первые 32 трека показываем сразу,
                                    // остальные придерживаем для догрузки без лишних запросов.
                                    val ranked = withContext(Dispatchers.Default) {
                                        rankWavePool(
                                            repo.store.value,
                                            prefs.presetId,
                                            prefs.diversityId,
                                            prefs.languageId,
                                            seed,
                                            combined.values.toList(),
                                            limit = combined.size,
                                        )
                                    }
                                    VkLoad(
                                        settings = settings,
                                        options = options,
                                        tracks = ranked.tracks.take(WAVE_INITIAL_LIMIT),
                                        remainder = ranked.tracks.drop(WAVE_INITIAL_LIMIT),
                                        genres = ranked.genres.map { it.first },
                                        poolSize = ranked.poolSize,
                                        chartOffset = 100,
                                        genreMode = true,
                                    )
                                }
                            }
                            if (generation != waveGeneration) return@launch
                            _vkMixSettings.value = result.settings
                            if (result.options != savedOptions) {
                                repo.update { s ->
                                    if (s.state.waveVkOptions == result.options) s
                                    else s.copy(state = s.state.copy(waveVkOptions = result.options))
                                }
                                if (isActive) waveSignature = waveSignatureOf(repo.store.value)
                            }
                            vkMixSeen.clear()
                            vkMixSeen.addAll(result.tracks.map { it.id })
                            vkWaveGenreMode = result.genreMode
                            vkChartOffset = result.chartOffset
                            vkGenreRemainder.clear()
                            vkGenreRemainder.addAll(result.remainder)
                            vkMixExhausted = false
                            if (result.tracks.isEmpty()) {
                                remoteError = "VK не нашёл подходящие треки. Попробуйте изменить настройки или выбрать другой жанр."
                            } else {
                                remoteTracks = result.tracks
                                remoteProvider = "vk"
                                remoteGenres = result.genres
                                remotePoolSize = result.poolSize
                            }
                        } catch (e: CancellationException) {
                            throw e
                        } catch (e: Exception) {
                            remoteError = e.message?.takeIf { it.isNotBlank() } ?: "VK Микс недоступен"
                        }
                    }
                }
                else -> {}
            }
            if (generation != waveGeneration) return@launch
            if (remoteTracks.isNotEmpty()) {
                _wave.value = WaveUiState(
                    loading = false,
                    refreshing = false,
                    tracks = remoteTracks,
                    source = remoteProvider,
                    notice = null,
                    error = null,
                    presetLabel = preset.label,
                    provider = provider,
                    poolSize = if (remotePoolSize > 0) remotePoolSize else remoteTracks.size,
                    genres = remoteGenres,
                )
                return@launch
            }
            // Запасной вариант — локальная подборка по вкусам (лайки, история, локальные файлы).
            waveSession = null
            rotorSeen.clear()
            rotorBatches.clear()
            vkMixSeen.clear()
            vkMixExhausted = false
            vkWaveGenreMode = false
            vkChartOffset = 0
            vkGenreRemainder.clear()
            val baseStore = repo.store.value
            val genreId = if (provider == "vk") st.waveVkGenre else st.waveYandexGenre
            val local = withContext(Dispatchers.Default) {
                buildLocalWave(baseStore, st.waveMood, st.waveDiversity, st.waveLanguage, genreId, seed)
            }
            if (generation != waveGeneration) return@launch
            val notice = when {
                remoteError != null && local.tracks.isNotEmpty() -> when (provider) {
                    "vk" -> "ВК Микс сейчас недоступен, поэтому собрана локальная подборка. $remoteError"
                    else -> "Яндекс Rotor сейчас недоступен, поэтому собрана локальная подборка. $remoteError"
                }
                else -> null
            }
            val error = when {
                remoteError != null && local.tracks.isEmpty() -> remoteError
                local.tracks.isEmpty() ->
                    "Пока не из чего собрать волну. Подключите Яндекс Музыку или VK Музыку, поставьте лайки или добавьте локальные файлы."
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
                provider = provider,
                poolSize = local.poolSize,
                genres = local.genres.map { it.first },
            )
        }
    }

    fun playWave(startId: String? = null) {
        val tracks = _wave.value.tracks
        if (tracks.isEmpty()) return
        player.play(tracks, startId ?: tracks.first().id)
    }

    // ------------------------------------------------------------------ Догрузка и обратная связь волны

    private data class YandexWaveLoad(
        val session: YandexApi.YandexWaveSession,
        val tracks: List<Track>,
        val trackBatches: Map<String, String>,
    )

    private data class VkLoad(
        val settings: List<VkApi.VkMixCategory>,
        val options: Map<String, List<String>>,
        val tracks: List<Track>,
        val genres: List<String>,
        val poolSize: Int,
        val chartOffset: Int,
        val genreMode: Boolean,
        val remainder: List<Track> = emptyList(),
    )

    private companion object {
        /** Сколько треков волны показываем сразу; остаток жанрового чарта VK уходит в догрузку. */
        const val WAVE_INITIAL_LIMIT = 32
    }

    private data class RotorMore(
        val session: YandexApi.YandexWaveSession,
        val batchId: String,
        val tracks: List<Track>,
        val empty: Boolean,
        val recreated: Boolean = false,
    )

    /** События плеера → обратная связь Rotor (как в desktop-версии). */
    private fun handlePlaybackSignal(signal: PlaybackSignal) {
        when (signal) {
            is PlaybackSignal.TrackStarted -> {
                val track = signal.track
                if (track.id in rotorSeen) rotorFeedback("trackStarted", track, null)
            }
            is PlaybackSignal.TrackFinished -> {
                val track = signal.track
                if (track.id in rotorSeen) {
                    rotorFeedback("trackFinished", track, track.duration.takeIf { it > 0.0 })
                }
            }
            is PlaybackSignal.TrackSkipped -> {
                val track = signal.track
                if (track.id in rotorSeen) {
                    rotorFeedback("skip", track, signal.positionMs / 1000.0)
                }
            }
        }
    }

    private fun rotorFeedback(event: String, track: Track? = null, seconds: Double? = null) {
        val session = waveSession ?: return
        val snapshot = repo.store.value
        if (!snapshot.providers.yandex.isConnected) return
        if (session.radioSessionId.isEmpty()) return
        val trackId = track?.providerId?.takeIf { it.isNotEmpty() }
        if (event != "radioStarted" && trackId == null) return
        val batchId = if (track != null) rotorBatches[track.id] ?: session.batchId else session.batchId
        val cfg = snapshot.providers.yandex.copy()
        viewModelScope.launch(Dispatchers.IO) {
            try {
                YandexApi.rotorFeedback(cfg, session.radioSessionId, batchId, event, trackId, seconds)
            } finally {
                persistYandex(cfg)
            }
        }
    }

    /** Определяет, играет ли сейчас очередь волны, и заранее догружает следующие треки. */
    private fun maybeFetchMoreWave(st: PlaybackUiState) {
        val cur = _wave.value
        if (cur.refreshing || cur.loading) return
        val queue = st.queue
        val isWaveQueue = queue.isNotEmpty() && queue.all { it.id in rotorSeen || it.id in vkMixSeen }
        if (!isWaveQueue) {
            waveQueueActive = false
            lastWaveFetchIndex = -1
            return
        }
        if (!waveQueueActive) {
            waveQueueActive = true
            lastWaveFetchIndex = -1
        }
        val index = st.currentIndex
        if (index < 0) return
        if (index + 2 >= queue.size && index != lastWaveFetchIndex) {
            lastWaveFetchIndex = index
            fetchMoreWave()
        }
    }

    private fun fetchMoreWave() {
        if (waveFetchJob?.isActive == true) return
        val cur = _wave.value
        if (cur.tracks.isEmpty()) return
        when (cur.source) {
            "yandex" -> fetchMoreRotor()
            "vk" -> fetchMoreVk()
        }
    }

    private fun fetchMoreRotor() {
        val session = waveSession ?: return
        if (session.terminated) return
        val snapshot = repo.store.value
        if (!snapshot.providers.yandex.isConnected) return
        val generation = waveGeneration
        val st = snapshot.state
        val cfg = snapshot.providers.yandex.copy()
        waveFetchJob = viewModelScope.launch {
            val result: Result<RotorMore> = withContext(Dispatchers.IO) {
                try {
                    val raw = YandexApi.rotorSessionTracks(cfg, session)
                    if (raw.unknownSession) {
                        // Сервер сбросил временную сессию — пересоздаём её с теми же сидами.
                        val seeds = session.seeds.ifEmpty {
                            rotorSeeds(st.waveMood, st.waveDiversity, st.waveLanguage, st.waveYandexGenre)
                        }
                        val fresh = YandexApi.rotorSessionNew(cfg, seeds)
                        if (fresh.radioSessionId.isNotEmpty()) {
                            YandexApi.rotorFeedback(cfg, fresh.radioSessionId, fresh.batchId, "radioStarted")
                        }
                        Result.success(
                            RotorMore(fresh, fresh.batchId, fresh.tracks, fresh.tracks.isEmpty(), recreated = true),
                        )
                    } else {
                        val empty = raw.tracks.isEmpty()
                        val batchId = raw.batchId.ifEmpty { session.batchId }
                        val next = session.copy(
                            batchId = batchId,
                            queue = session.queue + raw.queue,
                            tracks = raw.tracks,
                            terminated = raw.terminated || empty,
                        )
                        Result.success(RotorMore(next, batchId, raw.tracks, empty))
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    Result.failure(e)
                }
            }
            persistYandex(cfg)
            if (generation != waveGeneration) return@launch
            val more = result.getOrNull() ?: return@launch
            waveSession = more.session
            val added = ArrayList<Track>()
            for (t in more.tracks) {
                val fresh = rotorSeen.add(t.id)
                if (more.recreated || fresh) rotorBatches[t.id] = more.batchId
                if (fresh) added.add(t)
            }
            if (more.empty) {
                _wave.update { w ->
                    if (w.provider == "yandex" && w.source == "yandex") {
                        w.copy(notice = "В этой сессии Яндекса больше нет рекомендаций.")
                    } else w
                }
                return@launch
            }
            if (added.isNotEmpty()) {
                _wave.update { w ->
                    if (w.provider == "yandex" && w.source == "yandex") {
                        w.copy(tracks = w.tracks + added, poolSize = w.poolSize + added.size)
                    } else w
                }
                if (waveQueueActive) player.appendToQueue(added)
            }
        }
    }

    /** Достаёт из отложенного остатка жанрового чарта VK до [limit] ещё не показанных треков. */
    private fun takeVkRemainder(limit: Int): List<Track> {
        val out = ArrayList<Track>()
        val it = vkGenreRemainder.iterator()
        while (it.hasNext() && out.size < limit) {
            val t = it.next()
            it.remove()
            if (t.id !in vkMixSeen) out.add(t)
        }
        return out
    }

    /** Добавляет догруженные треки VK в список волны и в конец очереди плеера, если играет волна. */
    private fun appendVkWave(candidate: List<Track>, generation: Long) {
        if (generation != waveGeneration) return
        val added = candidate.filter { vkMixSeen.add(it.id) }
        if (added.isEmpty()) return
        _wave.update { w ->
            if (w.provider == "vk" && w.source == "vk") {
                w.copy(tracks = w.tracks + added, poolSize = maxOf(w.poolSize, w.tracks.size + added.size))
            } else w
        }
        if (waveQueueActive && _wave.value.provider == "vk" && _wave.value.source == "vk") {
            player.appendToQueue(added)
        }
    }

    private fun fetchMoreVk() {
        if (vkMixExhausted) return
        val snapshot = repo.store.value
        if (!snapshot.providers.vk.isConnected) return
        val cfg = snapshot.providers.vk.copy()
        val st = snapshot.state
        val options = st.waveVkOptions
        val genre = st.waveVkGenre
        val genreMode = vkWaveGenreMode
        val deviceId = cfg.deviceId
        val generation = waveGeneration
        val offset = vkChartOffset

        if (genreMode) {
            // 1. Остаток уже отранжированного чарта: без сети и с сохранением порядка/настроек.
            val fresh = takeVkRemainder(WAVE_INITIAL_LIMIT)
            if (fresh.isNotEmpty()) {
                appendVkWave(fresh, generation)
                return
            }
        }

        waveFetchJob = viewModelScope.launch {
            val loaded: Result<Pair<List<Track>, Int>> = withContext(Dispatchers.IO) {
                try {
                    if (genreMode) {
                        // 2. Чарт закончился в первой сотне — пробуем следующие страницы (если VK их отдаёт).
                        val chart = VkApi.vkGenreChart(cfg, genre, pages = 2, count = 50, offset = offset)
                        val nextOffset = offset + 100
                        val unseen = chart.filter { it.id !in vkMixSeen }
                        if (unseen.isEmpty()) {
                            Result.success(emptyList<Track>() to nextOffset)
                        } else {
                            val prefs = vkWavePreferences(options)
                            val ranked = withContext(Dispatchers.Default) {
                                rankWavePool(
                                    repo.store.value,
                                    prefs.presetId,
                                    prefs.diversityId,
                                    prefs.languageId,
                                    System.nanoTime(),
                                    unseen,
                                    limit = unseen.size,
                                )
                            }
                            Result.success(ranked.tracks to nextOffset)
                        }
                    } else {
                        // VK Микс — живой поток: продолжаем его (append=1), пока не наберём новую порцию.
                        val collected = LinkedHashMap<String, Track>()
                        for (attempt in 0 until 3) {
                            val batch = VkApi.vkMixBatch(cfg, "common", deviceId, true, options)
                            if (batch.isEmpty()) break
                            for (t in batch) {
                                if (t.id !in vkMixSeen && !collected.containsKey(t.id)) collected[t.id] = t
                            }
                            if (collected.size >= 6) break
                        }
                        Result.success(collected.values.toList() to offset)
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    Result.failure(e)
                }
            }
            if (generation != waveGeneration) return@launch
            val payload = loaded.getOrNull() ?: return@launch
            val tracks = payload.first
            if (genreMode) {
                vkChartOffset = payload.second
                if (tracks.isEmpty()) {
                    vkMixExhausted = true
                    return@launch
                }
                val head = tracks.take(WAVE_INITIAL_LIMIT)
                val tail = tracks.drop(WAVE_INITIAL_LIMIT)
                if (tail.isNotEmpty()) {
                    vkGenreRemainder.clear()
                    vkGenreRemainder.addAll(tail)
                }
                appendVkWave(head, generation)
            } else {
                if (tracks.isEmpty()) {
                    vkMixExhausted = true
                    return@launch
                }
                val before = vkMixSeen.size
                appendVkWave(tracks, generation)
                if (vkMixSeen.size == before) vkMixExhausted = true
            }
        }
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
