package com.qpepmep.tishora.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WaveTest {

    private fun tr(
        id: String,
        title: String,
        artist: String = "Артист",
        album: String = "Альбом",
        provider: String = "yandex",
        duration: Double = 200.0,
        genre: String? = null,
    ) = Track(
        id = id,
        provider = provider,
        providerId = id,
        title = title,
        artist = artist,
        album = album,
        duration = duration,
        src = if (provider == "spotify") "https://example.com/a.mp3" else null,
        path = if (provider == "local") "/storage/emulated/0/Music/$id.mp3" else null,
        playable = true,
        genre = genre,
    )

    private fun localTrack(
        n: Int,
        title: String,
        artist: String = "Артист $n",
        album: String = "Альбом",
        genre: String? = null,
    ) = tr("local:$n", title, artist, album, "local", genre = genre)

    /** Аналог store_with из rust/src/wave.rs: все треки в библиотеке и в истории. */
    private fun storeWith(
        tracks: List<Track>,
        liked: List<String> = emptyList(),
        history: List<String> = tracks.map { it.id },
        playlists: List<Playlist> = emptyList(),
    ): Store = Store(
        state = AppState(liked = liked, history = history),
        providers = Providers(yandexLib = ProviderLib(tracks = tracks, playlists = playlists)),
        local = tracks.filter { it.provider == "local" },
    )

    @Test
    fun rotorSeeds_alwaysStartWithOnYourWave() {
        assertEquals(listOf("user:onyourwave"), rotorSeeds("auto", "default", "default", "any"))
    }

    @Test
    fun rotorSeeds_includeMoodDiversityLanguageAndGenre() {
        val seeds = rotorSeeds("fun", "favorite", "russian", "rock")
        assertEquals(
            listOf(
                "user:onyourwave",
                "settingMoodEnergy:fun",
                "settingDiversity:favorite",
                "settingLanguage:russian",
                "genre:rock",
            ),
            seeds,
        )
        assertEquals(
            listOf(
                "user:onyourwave",
                "activity:road-trip",
                "settingDiversity:discover",
                "settingLanguage:russian",
                "genre:rock",
            ),
            rotorSeeds("road-trip", "discover", "russian", "rock"),
        )
        assertEquals(listOf("user:onyourwave"), rotorSeeds("", "", "", ""))
    }

    @Test
    fun wavePreset_supportsLegacyAliases() {
        assertEquals("fun", wavePreset("happy").id)
        assertEquals("settingMoodEnergy:fun", wavePreset("happy").rotorSeed)
        assertEquals("active", wavePreset("energetic").id)
        assertEquals("fall-asleep", wavePreset("sleep").id)
        assertEquals("road-trip", wavePreset("drive").id)
        assertEquals("work-background", wavePreset("focus").id)
        assertEquals("auto", wavePreset("romantic").id)
        assertEquals("auto", wavePreset("unknown").id)
        assertEquals("wake-up", wavePreset("wake-up").id)
    }

    @Test
    fun waveOptions_fallBackToDefaults() {
        assertEquals("favorite", waveDiversity("favorite").id)
        assertEquals("settingDiversity:favorite", waveDiversity("favorite").seed)
        assertEquals("default", waveDiversity("nope").id)
        assertEquals("settingLanguage:without-words", waveLanguage("without-words").seed)
        assertEquals("default", waveLanguage("nope").id)
        assertEquals("genre:rap", waveGenre("rap").rotorSeed)
        assertEquals("any", waveGenre("invalid").id)
        assertNull(waveGenre("any").rotorSeed)
    }

    @Test
    fun detectGenre_readsGenreFieldAndFallsBackToTitle() {
        assertEquals("rock", detectGenre(Track(title = "x", genre = "Russian Rock")))
        assertEquals("electronics", detectGenre(Track(title = "Lo-Fi Beats")))
        assertEquals("rap", detectGenre(Track(title = "Хип-хоп вечер")))
        assertNull(detectGenre(Track(title = "Просто песня", artist = "Кто-то")))
    }

    @Test
    fun genreOf_matchesDesktopRules() {
        assertEquals("рок", genreOf(tr("1", "Smells Like Teen Spirit", "Nirvana", "Nevermind")))
        assertEquals("джаз и соул", genreOf(tr("2", "So What", "Miles Davis", "Kind of Blue")))
        assertEquals("электроника", genreOf(tr("3", "One More Time", "Daft Punk", "Discovery")))
        assertEquals("рэп и хип-хоп", genreOf(tr("4", "Lose Yourself", "Eminem", "8 Mile")))
        assertEquals("поп", genreOf(tr("5", "Песня", "Артист", "Альбом", genre = "pop")))
        assertEquals("рок", genreOf(tr("6", "Песня", "Артист", "Альбом", genre = "rock")))
    }

    @Test
    fun filterGenre_usesTrackGenreAndKeepsAnyGenre() {
        val rock = tr("rock", "Song", "Artist", "Album", provider = "vk", genre = "rock")
        val pop = tr("pop", "Song", "Artist", "Album", provider = "vk", genre = "pop")
        val tracks = listOf(rock, pop)
        assertEquals(listOf("rock"), filterGenre(tracks, "rock").map { it.id })
        assertEquals(listOf("pop"), filterGenre(tracks, "pop").map { it.id })
        assertEquals(2, filterGenre(tracks, "any").size)
        assertTrue(genreMatches(rock, "rock"))
        assertFalse(genreMatches(pop, "rock"))
        assertTrue(genreMatches(pop, "any"))
    }

    @Test
    fun buildLocalWave_skipsUnplayableTracks() {
        val playable = (1..4).map { localTrack(it, "Тихая песня $it") }
        val spotifyWithoutPreview = Track(
            id = "spotify:1",
            provider = "spotify",
            title = "Без превью",
            src = null,
        )
        val yandex = tr("yandex:1", "Яндекс трек")
        val store = Store(
            state = AppState(history = playable.map { it.id } + yandex.id),
            local = playable + spotifyWithoutPreview,
            extras = listOf(spotifyWithoutPreview, yandex),
        )

        val result = buildLocalWave(store, "auto", "default", "default", "any", seed = 7L)
        assertEquals("local", result.source)
        assertEquals(5, result.tracks.size)
        assertFalse(result.tracks.any { it.id == "spotify:1" })
        assertTrue(result.tracks.any { it.id == "yandex:1" })
        assertEquals(5, result.tracks.map { it.id }.distinct().size)
    }

    @Test
    fun buildLocalWave_excludesExplicitlyUnplayableTracks() {
        val bad = tr("unknown", "Обычный трек", "Artist", "Album", provider = "other").copy(playable = false)
        val good = tr("y", "Обычный трек", "Кто-то", "Альбом")
        val store = storeWith(listOf(bad, good))
        val result = buildLocalWave(store, "calm", "default", "default", "any", seed = 4L)
        assertEquals(listOf("y"), result.tracks.map { it.id })
    }

    @Test
    fun buildLocalWave_ordinaryPlaylistTracksNeverReachTheWave() {
        val y1 = tr("y1", "Тихий вечер", "А", "Любимый альбом")
        val y2 = tr("y2", "Тихий вечер 2", "Б", "Любимый альбом")
        val y3 = tr("y3", "Тихий вечер 3", "В", "Другой альбом")
        val playlist = Playlist(
            id = "yandex:pl:42",
            provider = "yandex",
            title = "Плейлист",
            trackIds = listOf("y1", "y2", "y3"),
        )
        val store = storeWith(
            tracks = listOf(y1, y2, y3),
            liked = listOf("y1"),
            history = emptyList(),
            playlists = listOf(playlist),
        )
        val wave = buildLocalWave(store, "calm", "default", "default", "any", seed = 1L)
        assertEquals(listOf("y1"), wave.tracks.map { it.id })
        assertEquals(1, wave.poolSize)

        val withoutTaste = store.copy(state = store.state.copy(liked = emptyList()))
        val empty = buildLocalWave(withoutTaste, "calm", "default", "default", "any", seed = 1L)
        assertTrue(empty.tracks.isEmpty())
        assertEquals(0, empty.poolSize)
    }

    @Test
    fun buildLocalWave_likedCollectionCountsAsTaste() {
        val y1 = tr("y1", "Тихий вечер", "А", "Любимый альбом")
        val y2 = tr("y2", "Тихий вечер 2", "Б", "Любимый альбом")
        val playlist = Playlist(
            id = "yandex:pl:liked",
            provider = "yandex",
            title = "Мне нравится",
            trackIds = listOf("y1", "y2"),
        )
        val store = storeWith(listOf(y1, y2), history = emptyList(), playlists = listOf(playlist))
        val wave = buildLocalWave(store, "calm", "default", "default", "any", seed = 5L)
        assertEquals(2, wave.poolSize)
        assertEquals(2, wave.tracks.size)
    }

    @Test
    fun buildLocalWave_historyTracksAreAllowedEvenIfTheyAreInAPlaylist() {
        val y1 = tr("y1", "Тихий вечер", "А", "Альбом")
        val playlist = Playlist(
            id = "yandex:pl:42",
            provider = "yandex",
            title = "Плейлист",
            trackIds = listOf("y1"),
        )
        val store = storeWith(listOf(y1), history = listOf("y1"), playlists = listOf(playlist))
        val wave = buildLocalWave(store, "calm", "default", "default", "any", seed = 5L)
        assertEquals(listOf("y1"), wave.tracks.map { it.id })
    }

    @Test
    fun buildLocalWave_remoteTracksJoinPool() {
        val local = tr("loc", "Тихий вечер", "А", "Дом", provider = "local")
        val remote = tr("vk:1", "Тихий вечер 2", "Б", "Сеть", provider = "vk")
        val store = storeWith(listOf(local), liked = listOf("loc"), history = emptyList())
        val wave = buildLocalWave(store, "calm", "default", "default", "any", seed = 2L, remote = listOf(remote))
        assertEquals(2, wave.poolSize)
        assertTrue(wave.tracks.any { it.id == "loc" })
        assertTrue(wave.tracks.any { it.id == "vk:1" })
    }

    @Test
    fun buildLocalWave_isDeterministicForSameSeed() {
        val tracks = (0..11).map { tr("t$it", "Тихая песня $it", "Artist ${it % 4}", "Album ${it % 3}") }
        val store = storeWith(tracks)
        val a = buildLocalWave(store, "calm", "default", "default", "any", seed = 11L)
        val b = buildLocalWave(store, "calm", "default", "default", "any", seed = 11L)
        val c = buildLocalWave(store, "calm", "default", "default", "any", seed = 12L)
        assertEquals(a.tracks.map { it.id }, b.tracks.map { it.id })
        assertNotEquals(a.tracks.map { it.id }, c.tracks.map { it.id })
    }

    @Test
    fun buildLocalWave_filtersByGenreStrictly() {
        val rock = (1..3).map { tr("r$it", "Песня $it", "Рокер $it", "Альбом", genre = "rock") }
        val pop = tr("p1", "Поп-песня", "Попер", "Альбом", genre = "pop")
        val store = storeWith(rock + pop)
        val result = buildLocalWave(store, "auto", "default", "default", "rock", seed = 1L)
        assertEquals(3, result.tracks.size)
        assertTrue(result.tracks.all { it.genre == "rock" })
        assertEquals(3, result.poolSize)
        assertEquals(listOf("рок" to 3), result.genres)
    }

    @Test
    fun buildLocalWave_filtersByLanguageWhenEnoughTracks() {
        val tracks = listOf(
            tr("ru1", "Тихий вечер", "А", "Альбом"),
            tr("ru2", "Тихий вечер 2", "Б", "Альбом"),
            tr("ru3", "Тихий вечер 3", "В", "Альбом"),
            tr("en1", "Quiet evening", "A", "Album"),
            tr("en2", "Quiet evening 2", "B", "Album"),
            tr("en3", "Quiet evening 3", "C", "Album"),
        )
        val store = storeWith(tracks)
        val russian = buildLocalWave(store, "calm", "default", "russian", "any", seed = 1L)
        assertEquals(3, russian.poolSize)
        assertTrue(russian.tracks.all { !it.id.startsWith("en") })
        val foreign = buildLocalWave(store, "calm", "default", "not-russian", "any", seed = 1L)
        assertEquals(3, foreign.poolSize)
        assertTrue(foreign.tracks.all { it.id.startsWith("en") })
        // «Без слов» не отсекает треки по языку.
        val any = buildLocalWave(store, "calm", "default", "without-words", "any", seed = 1L)
        assertEquals(6, any.poolSize)
    }

    @Test
    fun buildLocalWave_discoverModePrefersUnfamiliarTracks() {
        val known = (0..5).map { tr("known$it", "Тихий вечер $it", "А", "Знакомый") }
        val remote = (0..5).map { tr("new$it", "Тихий вечер new $it", "Б", "Новый") }
        val store = storeWith(known, liked = known.map { it.id }, history = emptyList())
        val fav = buildLocalWave(store, "calm", "favorite", "default", "any", seed = 3L, remote = remote)
        assertTrue(fav.tracks.take(4).all { it.id.startsWith("known") })
        val disc = buildLocalWave(store, "calm", "discover", "default", "any", seed = 3L, remote = remote)
        assertTrue(disc.tracks.count { it.id.startsWith("new") } >= 4)
    }

    @Test
    fun buildLocalWave_moodPresetsPickMatchingTracks() {
        val tracks = listOf(
            tr("1", "Грустный дождь", "Осень", "Тишина"),
            tr("2", "Солнечный день", "Лето", "Улыбка"),
            tr("3", "Просто трек", "Неизвестный", "Сборник"),
        )
        val store = storeWith(tracks, history = emptyList(), liked = tracks.map { it.id })
        val sad = buildLocalWave(store, "sad", "default", "default", "any", seed = 7L)
        assertEquals("1", sad.tracks.first().id)
        val happy = buildLocalWave(store, "fun", "default", "default", "any", seed = 7L)
        assertEquals("2", happy.tracks.first().id)
    }

    @Test
    fun buildLocalWave_keywordNormalizationMatchesHyphensAndYo() {
        val lofi = tr("lofi", "lo-fi dreams")
        val plain = tr("plain", "Обычный трек")
        val calm = buildLocalWave(storeWith(listOf(lofi, plain)), "calm", "default", "default", "any", seed = 1L)
        assertEquals("lofi", calm.tracks.first().id)
        val stars = tr("star", "Песня о звёздах")
        val sleep = buildLocalWave(storeWith(listOf(stars, plain)), "fall-asleep", "default", "default", "any", seed = 1L)
        assertEquals("star", sleep.tracks.first().id)
    }

    @Test
    fun buildLocalWave_capsResultAt32Tracks() {
        val genres = listOf("rock", "pop", "jazz")
        val tracks = (0..39).map {
            tr(
                "big$it",
                "Ночной город и звёзды $it",
                "Исполнитель ${it % 37}",
                "Альбом ${it % 53}",
                genre = genres[it % genres.size],
            )
        }
        val wave = buildLocalWave(storeWith(tracks), "calm", "default", "default", "any", seed = 7L)
        assertEquals(32, wave.tracks.size)
        assertEquals(40, wave.poolSize)
        assertTrue(wave.genres.isNotEmpty())
        assertEquals(32, wave.genres.sumOf { it.second })
    }

    @Test
    fun buildLocalWave_returnsEmptyWhenNothingIsPlayable() {
        val store = Store(local = emptyList())
        val result = buildLocalWave(store, "auto", "default", "default", "any", seed = 1L)
        assertTrue(result.tracks.isEmpty())
        assertEquals(0, result.poolSize)
    }

    @Test
    fun vkWavePreferences_mapsVkOptionsToWaveSettings() {
        assertEquals(VkWavePreferences("auto", "default", "default"), vkWavePreferences(emptyMap()))
        assertEquals("active", vkWavePreferences(mapOf("vibes" to listOf("active"))).presetId)
        assertEquals("fun", vkWavePreferences(mapOf("vibes" to listOf("happy"))).presetId)
        assertEquals("sad", vkWavePreferences(mapOf("vibes" to listOf("sad"))).presetId)
        assertEquals("calm", vkWavePreferences(mapOf("vibes" to listOf("calm"))).presetId)
        assertEquals("auto", vkWavePreferences(mapOf("vibes" to listOf("love"))).presetId)
        assertEquals("auto", vkWavePreferences(mapOf("vibes" to listOf("unknown-option"))).presetId)
        assertEquals("favorite", vkWavePreferences(mapOf("recognitions" to listOf("known"))).diversityId)
        assertEquals("discover", vkWavePreferences(mapOf("recognitions" to listOf("unknown"))).diversityId)
        assertEquals("discover", vkWavePreferences(mapOf("recognitions" to listOf("fresh"))).diversityId)
        assertEquals("default", vkWavePreferences(mapOf("recognitions" to listOf("x"))).diversityId)
        assertEquals("russian", vkWavePreferences(mapOf("langs" to listOf("ru"))).languageId)
        assertEquals("not-russian", vkWavePreferences(mapOf("langs" to listOf("international"))).languageId)
        assertEquals("without-words", vkWavePreferences(mapOf("langs" to listOf("instrumental"))).languageId)
        assertEquals("default", vkWavePreferences(mapOf("langs" to listOf("xx"))).languageId)
        val full = vkWavePreferences(
            mapOf(
                "vibes" to listOf("happy", "active"),
                "recognitions" to listOf("fresh"),
                "langs" to listOf("international"),
            ),
        )
        assertEquals(VkWavePreferences("active", "discover", "not-russian"), full)
    }

    @Test
    fun rankWavePool_keepsAllGenresAndAppliesLanguageAndMood() {
        val chartTracks = listOf(
            tr("j1", "Тихий джазовый вечер", "Артист", "Альбом", provider = "vk", genre = "Джаз и соул"),
            tr("j2", "Грустный блюз", "Артист 2", "Альбом", provider = "vk", genre = "Джаз и соул"),
            tr("j3", "Солнечный свинг", "Артист 3", "Альбом", provider = "vk", genre = "Джаз и соул"),
            tr("r1", "Тихий рок", "Рокер", "Альбом", provider = "vk", genre = "Рок"),
            tr("e1", "Quiet evening", "A", "Album", provider = "vk", genre = "Джаз и соул"),
            tr("e2", "Quiet morning", "B", "Album", provider = "vk", genre = "Джаз и соул"),
            tr("e3", "Quiet night", "C", "Album", provider = "vk", genre = "Джаз и соул"),
        )
        val store = storeWith(emptyList())

        val all = rankWavePool(store, "calm", "default", "default", 5L, chartTracks)
        assertEquals(7, all.poolSize)
        assertEquals(7, all.tracks.size)
        assertEquals("j1", all.tracks.first().id)

        val ru = rankWavePool(store, "calm", "default", "russian", 5L, chartTracks)
        assertEquals(4, ru.poolSize)
        assertEquals(setOf("j1", "j2", "j3", "r1"), ru.tracks.map { it.id }.toSet())

        val foreign = rankWavePool(store, "calm", "default", "not-russian", 5L, chartTracks)
        assertEquals(3, foreign.poolSize)
        assertEquals(setOf("e1", "e2", "e3"), foreign.tracks.map { it.id }.toSet())

        // «Без слов» не отсекает треки по языку.
        val anyLang = rankWavePool(store, "calm", "default", "without-words", 5L, chartTracks)
        assertEquals(7, anyLang.poolSize)
    }

    @Test
    fun activeWaveProvider_fallsBackInOrderAndHonorsExplicitChoice() {
        val vk = VkCfg(token = "vk-token")
        assertEquals("local", Store().activeWaveProvider())
        assertEquals("vk", Store(providers = Providers(vk = vk)).activeWaveProvider())
        val both = Store(
            state = AppState(waveProvider = "vk"),
            providers = Providers(yandex = YandexCfg(token = "ya", connected = true), vk = vk),
        )
        assertEquals("vk", both.activeWaveProvider())
        val auto = both.copy(state = both.state.copy(waveProvider = ""))
        assertEquals("yandex", auto.activeWaveProvider())
        // Выбран VK, но он отключён — падаем на доступный Яндекс.
        val vkGone = both.copy(providers = both.providers.copy(vk = VkCfg()))
        assertEquals("yandex", vkGone.activeWaveProvider())
    }
}
