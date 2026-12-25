package com.qpepmep.tishora.data

import kotlinx.serialization.encodeToString
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelsTest {

    @Test
    fun store_roundTripsThroughAppJson() {
        val track = Track(
            id = "local:1",
            provider = "local",
            title = "Трек",
            artist = "Артист",
            duration = 201.5,
            path = "/data/local_audio/1.mp3",
            genre = "rock",
        )
        val store = Store(
            state = AppState(
                theme = "nebula",
                volume = 0.7f,
                shuffle = true,
                repeat = "all",
                liked = listOf("local:1", "yandex:99"),
                history = listOf("local:1"),
                waveMood = "fun",
                waveDiversity = "discover",
                waveLanguage = "russian",
                waveGenre = "rock",
            ),
            providers = Providers(
                yandex = YandexCfg(token = "y-token", refreshToken = "y-refresh", expiresAt = 123L, connected = true, method = "device", oauth = true),
                vk = VkCfg(token = "vk1.token", deviceId = "dev"),
                spotify = SpotifyCfg(clientId = "client", accessToken = "s-access", refreshToken = "s-refresh", expiresAt = 456L, connected = true, scope = "x"),
                yandexLib = ProviderLib(
                    user = UserInfo(name = "Имя", login = "login", id = "1"),
                    tracks = listOf(Track(id = "yandex:1", provider = "yandex", title = "Я", providerId = "1")),
                    playlists = listOf(Playlist(id = "yandex:pl:3", provider = "yandex", title = "Плейлист", trackIds = listOf("yandex:1"))),
                    synced = 789L,
                    live = true,
                ),
            ),
            local = listOf(track),
            yandexDeviceId = "device-1",
            extras = listOf(Track(id = "yandex:99", provider = "yandex", title = "Вне библиотеки", providerId = "99")),
            customPlaylists = listOf(Playlist(id = "user:pl:abc", provider = "user", title = "Мой", trackIds = listOf("local:1", "yandex:99"))),
        )

        val text = AppJson.encodeToString(Store.serializer(), store)
        val restored = AppJson.decodeFromString(Store.serializer(), text)
        assertEquals(store, restored)
    }

    @Test
    fun connectedIds_respectsProviderState() {
        val empty = Store()
        assertTrue(empty.connectedIds().isEmpty())
        assertFalse(empty.hasContent())

        val withSpotifyClientOnly = Store(providers = Providers(spotify = SpotifyCfg(clientId = "client")))
        assertTrue(withSpotifyClientOnly.connectedIds().isEmpty())
        assertFalse(withSpotifyClientOnly.hasContent())

        val all = Store(
            providers = Providers(
                yandex = YandexCfg(token = "t", connected = true),
                vk = VkCfg(token = "vk1.t"),
                spotify = SpotifyCfg(connected = true),
            ),
        )
        assertEquals(listOf("yandex", "vk", "spotify"), all.connectedIds())
        assertTrue(all.hasContent())

        val localOnly = Store(local = listOf(Track(id = "local:1", provider = "local", path = "/x.mp3")))
        assertTrue(localOnly.connectedIds().isEmpty())
        assertTrue(localOnly.hasContent())
    }

    @Test
    fun rememberTracks_keepsOnlyTracksOutsideLibrary() {
        val libraryTrack = Track(id = "yandex:1", provider = "yandex", providerId = "1", title = "Из библиотеки")
        val extra1 = Track(id = "yandex:2", provider = "yandex", providerId = "2", title = "Первый лишний")
        val extra2 = Track(id = "yandex:3", provider = "yandex", providerId = "3", title = "Второй лишний")
        val store = Store(
            providers = Providers(yandexLib = ProviderLib(tracks = listOf(libraryTrack))),
        )

        val next = store.rememberTracks(listOf(libraryTrack, extra1, extra2))
        assertEquals(listOf("yandex:2", "yandex:3"), next.extras.map { it.id })
        assertNotNull(next.findTrack("yandex:2"))
        assertEquals("Из библиотеки", next.findTrack("yandex:1")?.title)

        // Повторное запоминание поднимает трек в конец списка, не создавая дублей.
        val again = next.rememberTracks(listOf(extra1))
        assertEquals(listOf("yandex:3", "yandex:2"), again.extras.map { it.id })
    }

    @Test
    fun rememberTracks_respectsLimit() {
        val store = Store()
        val many = (1..10).map { Track(id = "yandex:$it", provider = "yandex", providerId = "$it") }
        val next = store.rememberTracks(many, limit = 3)
        assertEquals(listOf("yandex:8", "yandex:9", "yandex:10"), next.extras.map { it.id })
    }

    @Test
    fun allPlaylists_includesLocalCustomAndProviderPlaylists() {
        val local = listOf(Track(id = "local:1", provider = "local", path = "/a.mp3"))
        val custom = Playlist(id = "user:pl:1", provider = "user", title = "Свой", trackIds = listOf("local:1"))
        val provider = Playlist(id = "vk:pl:1_2", provider = "vk", title = "VK", trackIds = emptyList())
        val store = Store(
            local = local,
            customPlaylists = listOf(custom),
            providers = Providers(vkLib = ProviderLib(playlists = listOf(provider))),
        )

        val playlists = store.allPlaylists()
        assertEquals(listOf("local:pl:local", "user:pl:1", "vk:pl:1_2"), playlists.map { it.id })
        assertEquals(listOf("local:1"), playlists.first().trackIds)
        assertNotNull(store.findPlaylist("user:pl:1"))

        val withoutLocal = store.copy(local = emptyList())
        assertEquals(listOf("user:pl:1", "vk:pl:1_2"), withoutLocal.allPlaylists().map { it.id })
    }

    @Test
    fun playlistTracks_resolvesLibraryLocalAndExtrasInOrder() {
        val local = Track(id = "local:1", provider = "local", path = "/a.mp3")
        val yandex = Track(id = "yandex:1", provider = "yandex", providerId = "1")
        val extra = Track(id = "yandex:99", provider = "yandex", providerId = "99")
        val store = Store(
            local = listOf(local),
            extras = listOf(extra),
            providers = Providers(yandexLib = ProviderLib(tracks = listOf(yandex))),
            state = AppState(liked = listOf("yandex:99", "missing:1")),
        )
        val playlist = Playlist(
            id = "user:pl:1",
            provider = "user",
            trackIds = listOf("yandex:99", "missing:1", "local:1", "yandex:1"),
        )
        assertEquals(listOf("yandex:99", "local:1", "yandex:1"), store.playlistTracks(playlist).map { it.id })
        assertEquals(listOf("yandex:99"), store.likedTracks().map { it.id })
        assertEquals(listOf("local:1"), store.playlistTracks(Playlist(id = "local:pl:local", provider = "local")).map { it.id })
    }

    @Test
    fun isPlayable_dependsOnProvider() {
        assertTrue(Track(provider = "yandex").isPlayable())
        assertTrue(Track(provider = "vk").isPlayable())
        assertFalse(Track(provider = "local", path = null).isPlayable())
        assertTrue(Track(provider = "local", path = "/a.mp3").isPlayable())
        assertFalse(Track(provider = "spotify", src = null).isPlayable())
        assertTrue(Track(provider = "spotify", src = "https://p.scdn.co/preview").isPlayable())
        assertFalse(Track(provider = "other", src = null).isPlayable())
        assertTrue(Track(provider = "other", src = "https://example/stream").isPlayable())
    }

    @Test
    fun providerMeta_labelsAndShortLabels() {
        assertEquals("Яндекс Музыка", ProviderMeta.label("yandex"))
        assertEquals("VK Музыка", ProviderMeta.label("vk"))
        assertEquals("Spotify", ProviderMeta.label("spotify"))
        assertEquals("Локальные файлы", ProviderMeta.label("local"))
        assertEquals("Мой плейлист", ProviderMeta.label("user"))
        assertEquals("Яндекс", ProviderMeta.shortLabel("yandex"))
        assertEquals("VK", ProviderMeta.shortLabel("vk"))
        assertEquals("Файл", ProviderMeta.shortLabel("local"))
        assertEquals("Плейлист", ProviderMeta.shortLabel("user"))
    }

    @Test
    fun randomHex_returnsRequestedLengthAndVaries() {
        val a = TishoraRepository.randomHex(12)
        val b = TishoraRepository.randomHex(12)
        assertEquals(24, a.length)
        assertTrue(a.matches(Regex("[0-9a-f]+")))
        assertTrue(a != b)
    }

    @Test
    fun providerLibAndExtrasDefaultsAreSerializable() {
        val store = Store()
        assertNull(store.providers.yandexLib.user)
        assertEquals(1, store.version)
        assertEquals("aurora", store.state.theme)
        assertEquals(1.0f, store.state.volume, 0.0f)
        assertEquals("auto", store.state.waveMood)
        assertEquals("", store.state.waveProvider)
        assertEquals("any", store.state.waveYandexGenre)
        assertEquals("any", store.state.waveVkGenre)
        assertTrue(store.state.waveVkOptions.isEmpty())
    }

    @Test
    fun waveStateWithProviderAndVkOptionsRoundTrips() {
        val state = AppState(
            waveProvider = "vk",
            waveYandexGenre = "rock",
            waveVkGenre = "rap",
            waveVkOptions = mapOf("vibes" to listOf("calm", "active"), "langs" to listOf("ru")),
        )
        val restored = AppJson.decodeFromString(AppState.serializer(), AppJson.encodeToString(AppState.serializer(), state))
        assertEquals(state, restored)
        assertEquals(listOf("calm", "active"), restored.waveVkOptions["vibes"])
    }

    @Test
    fun isVkDeviceId_requires16HexCharacters() {
        assertTrue(TishoraRepository.isVkDeviceId("0123456789abcdef"))
        assertTrue(TishoraRepository.isVkDeviceId(TishoraRepository.randomHex(8)))
        assertFalse(TishoraRepository.isVkDeviceId(""))
        assertFalse(TishoraRepository.isVkDeviceId("dev"))
        assertFalse(TishoraRepository.isVkDeviceId("0123456789abcde"))
        assertFalse(TishoraRepository.isVkDeviceId("0123456789abcdeg"))
    }
}
