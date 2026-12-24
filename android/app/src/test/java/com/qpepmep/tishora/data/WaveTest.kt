package com.qpepmep.tishora.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WaveTest {

    private fun localTrack(
        n: Int,
        title: String,
        artist: String = "Артист $n",
        album: String = "Альбом",
        genre: String? = null,
    ) = Track(
        id = "local:$n",
        provider = "local",
        title = title,
        artist = artist,
        album = album,
        duration = 200.0,
        path = "/storage/emulated/0/Music/track$n.mp3",
        genre = genre,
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
    }

    @Test
    fun wavePreset_supportsLegacyAliases() {
        assertEquals("fun", wavePreset("happy").id)
        assertEquals("active", wavePreset("energetic").id)
        assertEquals("fall-asleep", wavePreset("sleep").id)
        assertEquals("road-trip", wavePreset("drive").id)
        assertEquals("work-background", wavePreset("focus").id)
        assertEquals("auto", wavePreset("romantic").id)
        assertEquals("auto", wavePreset("unknown").id)
        assertEquals("wake-up", wavePreset("wake-up").id)
    }

    @Test
    fun detectGenre_readsGenreFieldAndFallsBackToTitle() {
        assertEquals("rock", detectGenre(Track(title = "x", genre = "Russian Rock")))
        assertEquals("electronics", detectGenre(Track(title = "Lo-Fi Beats")))
        assertEquals("rap", detectGenre(Track(title = "Хип-хоп вечер")))
        assertNull(detectGenre(Track(title = "Просто песня", artist = "Кто-то")))
    }

    @Test
    fun buildLocalWave_returnsPlayableTracksOnly() {
        val playable = (1..4).map { localTrack(it, "Тихая песня $it") }
        val spotifyWithoutPreview = Track(
            id = "spotify:1",
            provider = "spotify",
            title = "Без превью",
            src = null,
        )
        val yandex = Track(id = "yandex:1", provider = "yandex", title = "Яндекс трек")
        val store = Store(local = playable + spotifyWithoutPreview, providers = Providers())
        val extra = store.copy(extras = listOf(yandex))

        val result = buildLocalWave(extra, "auto", "default", "default", "any", seed = 7L)
        assertEquals("local", result.source)
        assertEquals(4, result.tracks.size)
        assertTrue(result.tracks.all { it.provider == "local" })
        assertEquals(4, result.tracks.map { it.id }.distinct().size)
        assertFalse(result.tracks.any { it.id == "spotify:1" })
    }

    @Test
    fun buildLocalWave_isDeterministicForSameSeed() {
        val store = Store(local = (1..8).map { localTrack(it, "Песня $it") })
        val a = buildLocalWave(store, "calm", "default", "default", "any", seed = 42L)
        val b = buildLocalWave(store, "calm", "default", "default", "any", seed = 42L)
        assertEquals(a.tracks.map { it.id }, b.tracks.map { it.id })
        val c = buildLocalWave(store, "calm", "default", "default", "any", seed = 43L)
        assertEquals(8, c.tracks.size)
    }

    @Test
    fun buildLocalWave_filtersByGenreWhenEnoughTracks() {
        val rock = (1..3).map { localTrack(it, "Рок-песня $it", genre = "rock") }
        val pop = localTrack(4, "Поп-песня", genre = "pop")
        val store = Store(local = rock + pop)
        val result = buildLocalWave(store, "auto", "default", "default", "rock", seed = 1L)
        assertEquals(3, result.tracks.size)
        assertTrue(result.tracks.all { it.genre == "rock" })
    }

    @Test
    fun buildLocalWave_filtersByLanguageWhenEnoughTracks() {
        val ru = (1..3).map { localTrack(it, "Русская песня $it") }
        val en = localTrack(4, "English Song", artist = "Someone")
        val store = Store(local = ru + en)
        val russian = buildLocalWave(store, "auto", "default", "russian", "any", seed = 1L)
        assertEquals(3, russian.tracks.size)
        assertTrue(russian.tracks.all { it.id != "local:4" })
        val foreign = buildLocalWave(store, "auto", "default", "not-russian", "any", seed = 1L)
        // Иностранных меньше трёх, поэтому фильтр не применяется.
        assertEquals(4, foreign.tracks.size)
    }

    @Test
    fun buildLocalWave_returnsEmptyWhenNothingIsPlayable() {
        val store = Store(local = emptyList())
        val result = buildLocalWave(store, "auto", "default", "default", "any", seed = 1L)
        assertTrue(result.tracks.isEmpty())
        assertEquals(0, result.poolSize)
    }
}
