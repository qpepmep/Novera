package com.qpepmep.tishora.data

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** Общий JSON для файла настроек и сетевых ответов. */
val AppJson = Json {
    ignoreUnknownKeys = true
    encodeDefaults = true
    isLenient = true
    prettyPrint = true
}

const val APP_VERSION = "0.2.0"
const val GITHUB_URL = "https://github.com/qpepmep/Tishora"
const val RELEASES_URL = "https://github.com/qpepmep/Tishora/releases"

@Serializable
data class Track(
    val id: String = "",
    val provider: String = "",
    val providerId: String = "",
    val title: String = "",
    val artist: String = "",
    val album: String = "",
    val cover: String = "",
    val duration: Double = 0.0,
    val src: String? = null,
    val externalUrl: String? = null,
    val ownerId: Long? = null,
    val audioId: Long? = null,
    val accessKey: String? = null,
    val playable: Boolean? = null,
    val path: String? = null,
    val year: Long? = null,
    val genre: String? = null,
)

@Serializable
data class Playlist(
    val id: String = "",
    val provider: String = "",
    val title: String = "",
    val description: String = "",
    val trackIds: List<String> = emptyList(),
    val cover: String? = null,
    val externalUrl: String? = null,
    val plId: Long? = null,
    val plOwner: Long? = null,
    val accessKey: String? = null,
    val count: Long? = null,
)

@Serializable
data class UserInfo(
    val name: String = "",
    val login: String = "",
    val id: String = "",
    val avatar: String = "",
    val product: String = "",
)

@Serializable
data class AppState(
    val theme: String = "aurora",
    val volume: Float = 1.0f,
    val shuffle: Boolean = false,
    val repeat: String = "off",
    val liked: List<String> = emptyList(),
    val queueIds: List<String> = emptyList(),
    val queueIndex: Int = 0,
    val history: List<String> = emptyList(),
    val waveMood: String = "auto",
    val waveDiversity: String = "default",
    val waveLanguage: String = "default",
    /** Выбранный источник волны: "yandex", "vk", "spotify" или "" (авто: Яндекс → VK → Spotify → локально). */
    val waveProvider: String = "",
    /** Жанр для «Моей волны» Яндекса (сид Rotor genre:*). */
    val waveYandexGenre: String = "any",
    /** Жанр для «ВК Микса» (локальная фильтрация рекомендаций VK). */
    val waveVkGenre: String = "any",
    /** Настройки ВК Микса, выбранные пользователем: категория → id опций. */
    val waveVkOptions: Map<String, List<String>> = emptyMap(),
    /** Старое общее поле жанра (до разделения на Яндекс/VK); нужно только для миграции. */
    val waveGenre: String = "any",
)

@Serializable
data class YandexCfg(
    var token: String = "",
    var refreshToken: String = "",
    var expiresAt: Long = 0,
    var connected: Boolean = false,
    var method: String = "",
    var oauth: Boolean = false,
) {
    val isConnected: Boolean get() = token.isNotEmpty() && connected
}

@Serializable
data class VkCfg(
    var token: String = "",
    var deviceId: String = "",
) {
    val isConnected: Boolean get() = token.isNotEmpty()
}

@Serializable
data class SpotifyCfg(
    var clientId: String = "",
    var accessToken: String = "",
    var refreshToken: String = "",
    var expiresAt: Long = 0,
    var connected: Boolean = false,
    var scope: String = "",
) {
    val isConnected: Boolean
        get() = connected || accessToken.isNotEmpty() || refreshToken.isNotEmpty()
}

@Serializable
data class ProviderLib(
    val user: UserInfo? = null,
    val tracks: List<Track> = emptyList(),
    val playlists: List<Playlist> = emptyList(),
    val synced: Long? = null,
    val live: Boolean = false,
)

@Serializable
data class Providers(
    val yandex: YandexCfg = YandexCfg(),
    val yandexLib: ProviderLib = ProviderLib(),
    val vk: VkCfg = VkCfg(),
    val vkLib: ProviderLib = ProviderLib(),
    val spotify: SpotifyCfg = SpotifyCfg(),
    val spotifyLib: ProviderLib = ProviderLib(),
)

@Serializable
data class Store(
    val version: Int = 1,
    val state: AppState = AppState(),
    val providers: Providers = Providers(),
    val local: List<Track> = emptyList(),
    val yandexDeviceId: String = "",
    /** Треки из поиска, волны и рекомендаций, которых нет в библиотеке, но на которые есть ссылки (лайки, очередь). */
    val extras: List<Track> = emptyList(),
    /** Пользовательские плейлисты (provider = "user"). */
    val customPlaylists: List<Playlist> = emptyList(),
)

// ------------------------------------------------------------------ Несериализуемые доменные типы

data class Imported(
    val user: UserInfo? = null,
    val tracks: List<Track> = emptyList(),
    val playlists: List<Playlist> = emptyList(),
)

data class SearchEntity(
    val title: String,
    val subtitle: String = "",
    val cover: String = "",
    val url: String = "",
    val provider: String = "",
)

data class CatalogSearch(
    val tracks: List<Track> = emptyList(),
    val artists: List<SearchEntity> = emptyList(),
    val albums: List<SearchEntity> = emptyList(),
    val playlists: List<SearchEntity> = emptyList(),
)

data class YandexDeviceStart(
    val deviceCode: String,
    val userCode: String,
    val url: String,
    val intervalSec: Long,
    val expiresInSec: Long,
)

sealed interface YandexDevicePoll {
    data class Ok(val cfg: YandexCfg) : YandexDevicePoll
    data object Pending : YandexDevicePoll
    data class SlowDown(val intervalSec: Long) : YandexDevicePoll
    data object Expired : YandexDevicePoll
    data object Denied : YandexDevicePoll
    data class Error(val message: String) : YandexDevicePoll
}

// ------------------------------------------------------------------ Удобные выборки из Store

fun Store.connectedIds(): List<String> = buildList {
    if (providers.yandex.isConnected) add("yandex")
    if (providers.vk.isConnected) add("vk")
    if (providers.spotify.isConnected) add("spotify")
}

fun Store.hasConnected(): Boolean = connectedIds().isNotEmpty()

fun Store.hasContent(): Boolean = hasConnected() || local.isNotEmpty()

fun Store.lib(provider: String): ProviderLib = when (provider) {
    "yandex" -> providers.yandexLib
    "vk" -> providers.vkLib
    else -> providers.spotifyLib
}

fun Store.providerTracks(provider: String): List<Track> = when (provider) {
    "yandex" -> providers.yandexLib.tracks
    "vk" -> providers.vkLib.tracks
    "spotify" -> providers.spotifyLib.tracks
    "local" -> local
    else -> emptyList()
}

fun Store.allTracks(): List<Track> {
    val out = ArrayList<Track>()
    val seen = HashSet<String>()
    for (t in providers.yandexLib.tracks + providers.vkLib.tracks + providers.spotifyLib.tracks + local + extras) {
        if (t.id.isNotEmpty() && seen.add(t.id)) out.add(t)
    }
    return out
}

fun Store.findTrack(id: String): Track? {
    for (t in providers.yandexLib.tracks) if (t.id == id) return t
    for (t in providers.vkLib.tracks) if (t.id == id) return t
    for (t in providers.spotifyLib.tracks) if (t.id == id) return t
    for (t in local) if (t.id == id) return t
    for (t in extras) if (t.id == id) return t
    return null
}

/** Запоминает треки вне библиотеки (волна, поиск, рекомендации), чтобы лайки и очередь пережили перезапуск. */
fun Store.rememberTracks(tracks: List<Track>, limit: Int = 600): Store {
    val canonical = HashSet<String>()
    for (t in providers.yandexLib.tracks + providers.vkLib.tracks + providers.spotifyLib.tracks + local) canonical.add(t.id)
    val merged = LinkedHashMap<String, Track>()
    for (t in extras) if (t.id.isNotEmpty() && t.id !in canonical) merged[t.id] = t
    for (t in tracks) {
        if (t.id.isEmpty() || t.id in canonical) continue
        merged.remove(t.id)
        merged[t.id] = t
    }
    while (merged.size > limit) {
        val first = merged.keys.firstOrNull() ?: break
        merged.remove(first)
    }
    return copy(extras = merged.values.toList())
}

fun Store.likedTracks(): List<Track> = state.liked.mapNotNull { findTrack(it) }

fun Store.allPlaylists(): List<Playlist> {
    val base = providers.yandexLib.playlists + providers.vkLib.playlists + providers.spotifyLib.playlists
    val out = ArrayList<Playlist>()
    if (local.isNotEmpty()) {
        out.add(
            Playlist(
                id = "local:pl:local",
                provider = "local",
                title = "Локальные файлы",
                description = "Аудиофайлы, добавленные на этом устройстве",
                trackIds = local.map { it.id },
                count = local.size.toLong(),
            ),
        )
    }
    out.addAll(customPlaylists)
    out.addAll(base)
    return out
}

fun Store.playlistTracks(pl: Playlist): List<Track> {
    if (pl.id == "local:pl:local") return local
    val map = HashMap<String, Track>(allTracks().size * 2)
    for (t in allTracks()) map[t.id] = t
    return pl.trackIds.mapNotNull { map[it] }
}

fun Store.findPlaylist(id: String): Playlist? = allPlaylists().firstOrNull { it.id == id }

fun Track.isPlayable(): Boolean = when (provider) {
    "spotify" -> !src.isNullOrBlank()
    "local" -> !path.isNullOrBlank()
    "yandex", "vk" -> true
    else -> !src.isNullOrBlank()
}

object ProviderMeta {
    fun label(id: String): String = when (id) {
        "yandex" -> "Яндекс Музыка"
        "vk" -> "VK Музыка"
        "spotify" -> "Spotify"
        "local" -> "Локальные файлы"
        "user" -> "Мой плейлист"
        else -> id
    }

    fun shortLabel(id: String): String = when (id) {
        "yandex" -> "Яндекс"
        "vk" -> "VK"
        "spotify" -> "Spotify"
        "local" -> "Файл"
        "user" -> "Плейлист"
        else -> id
    }
}
