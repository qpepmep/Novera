package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.isPlayable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class VkApiTest {

    @Test
    fun parseToken_extractsTokenFromRedirectUrl() {
        val url = "https://oauth.vk.ru/blank.html#access_token=vk1.aGVsbG8%3D&expires_in=0&user_id=42"
        assertEquals("vk1.aGVsbG8=", VkApi.parseToken(url))
    }

    @Test
    fun parseToken_acceptsPlainTokenAndBearerPrefix() {
        assertEquals("vk1.abcDEF", VkApi.parseToken("vk1.abcDEF"))
        assertEquals("vk1.abcDEF", VkApi.parseToken("  Bearer vk1.abcDEF  "))
        assertEquals("token-without-prefix", VkApi.parseToken("token-without-prefix"))
    }

    @Test
    fun parseToken_returnsEmptyForEmptyAndErrorUrls() {
        assertEquals("", VkApi.parseToken(""))
        assertEquals("", VkApi.parseToken("   "))
        assertEquals("", VkApi.parseToken("https://oauth.vk.ru/blank.html#error=access_denied"))
    }

    @Test
    fun mapTrack_buildsPlayableTrackFromCatalogJson() {
        val raw = Json.parseToJsonElement(
            """
            {
              "id": 456239017,
              "owner_id": 2000000001,
              "title": "Ночной город",
              "artist": "Тестовый исполнитель",
              "duration": 213,
              "url": "https://cs1.example/audio.mp3?extra=abc",
              "thumb": { "photo_600": "https://sun.example/cover.jpg" },
              "album": { "title": "Альбом", "id": 5, "genre": "rock" },
              "genre_id": 2,
              "access_key": "abc123"
            }
            """.trimIndent(),
        ).jsonObject

        val track = VkApi.mapTrack(raw)
        assertNotNull(track)
        track!!
        assertEquals("vk:2000000001_456239017", track.id)
        assertEquals("vk", track.provider)
        assertEquals("2000000001_456239017", track.providerId)
        assertEquals(2000000001L, track.ownerId)
        assertEquals(456239017L, track.audioId)
        assertEquals("Ночной город", track.title)
        assertEquals("Тестовый исполнитель", track.artist)
        assertEquals("Альбом", track.album)
        assertEquals(213.0, track.duration, 0.0)
        assertEquals("https://sun.example/cover.jpg", track.cover)
        assertEquals("abc123", track.accessKey)
        assertEquals("rock", track.genre)
        assertEquals("https://vk.com/audio?z=audio_2000000001_456239017", track.externalUrl)
        assertTrue(track.isPlayable())
        assertEquals("https://cs1.example/audio.mp3?extra=abc", track.src)
    }

    @Test
    fun mapTrack_marksUnavailableUrlAsNotPlayable() {
        val raw = Json.parseToJsonElement(
            """
            {
              "id": 10,
              "owner_id": 20,
              "title": "Закрытый трек",
              "main_artists": [ { "name": "Первый" }, { "name": "Второй" } ],
              "duration": 180,
              "url": "https://api.vk.com/method/audio.get?audio_api_unavailable=1"
            }
            """.trimIndent(),
        ).jsonObject

        val track = VkApi.mapTrack(raw)!!
        assertEquals("Первый, Второй", track.artist)
        assertFalse(track.playable!!)
        assertNull(track.src)
        // VK-треки разрешаются лениво при воспроизведении, поэтому isPlayable() зависит только от провайдера.
        assertTrue(track.isPlayable())
    }

    @Test
    fun mapTrack_returnsNullWithoutIdOrOwner() {
        assertNull(VkApi.mapTrack(null))
        assertNull(VkApi.mapTrack(Json.parseToJsonElement("""{"title":"Без id"}""").jsonObject))
        assertNull(VkApi.mapTrack(Json.parseToJsonElement("""{"id":1,"title":"Без owner"}""").jsonObject))
    }

    @Test
    fun mapTrack_usesLegacyTaxonomyForCatalogAndMixTaxonomyForMix() {
        val raw = Json.parseToJsonElement(
            """{"id":11,"owner_id":22,"title":"Трек","artist":"Артист","url":"https://cs.example/a.mp3","genre_id":10}""",
        ).jsonObject
        // Классическая таксономия: 10 = Drum & Bass. Новая (VK Микс): 10 = Хип-хоп.
        assertEquals("electronic", VkApi.mapTrack(raw)!!.genre)
        assertEquals("rap", VkApi.mapTrack(raw, mixGenre = true)!!.genre)

        val popInMix = Json.parseToJsonElement(
            """{"id":12,"owner_id":22,"title":"Трек","artist":"Артист","url":"https://cs.example/b.mp3","genre_id":1}""",
        ).jsonObject
        assertEquals("rock", VkApi.mapTrack(popInMix)!!.genre)
        assertEquals("pop", VkApi.mapTrack(popInMix, mixGenre = true)!!.genre)
    }

    @Test
    fun genreTaxonomiesMapAllAppGenres() {
        assertEquals("pop", VkApi.legacyVkGenre(2L))
        assertEquals("rock", VkApi.legacyVkGenre(1L))
        assertEquals("rock", VkApi.legacyVkGenre(21L))
        assertEquals("rap", VkApi.legacyVkGenre(3L))
        assertEquals("electronic", VkApi.legacyVkGenre(5L))
        assertEquals("jazz", VkApi.legacyVkGenre(1001L))
        assertEquals("classical", VkApi.legacyVkGenre(16L))
        assertEquals("indie", VkApi.legacyVkGenre(17L))
        assertNull(VkApi.legacyVkGenre(18L))

        assertEquals("pop", VkApi.mixVkGenre(1L))
        assertEquals("rock", VkApi.mixVkGenre(2L))
        assertEquals("rock", VkApi.mixVkGenre(21L))
        assertEquals("rock", VkApi.mixVkGenre(41L))
        assertEquals("rock", VkApi.mixVkGenre(44L))
        assertEquals("rock", VkApi.mixVkGenre(151L))
        assertEquals("rock", VkApi.mixVkGenre(154L))
        assertEquals("rap", VkApi.mixVkGenre(10L))
        assertEquals("rap", VkApi.mixVkGenre(17L))
        assertEquals("electronic", VkApi.mixVkGenre(6L))
        assertEquals("electronic", VkApi.mixVkGenre(36L))
        assertEquals("electronic", VkApi.mixVkGenre(53L))
        assertEquals("indie", VkApi.mixVkGenre(138L))
        assertNull(VkApi.mixVkGenre(18L))
        assertNull(VkApi.mixVkGenre(null))
    }

    @Test
    fun popularGenreIdsAndMixGenresCoverWaveGenres() {
        assertEquals(2L, VkApi.vkPopularGenreId("pop"))
        assertEquals(1L, VkApi.vkPopularGenreId("rock"))
        assertEquals(3L, VkApi.vkPopularGenreId("rap"))
        assertEquals(5L, VkApi.vkPopularGenreId("electronics"))
        assertEquals(1001L, VkApi.vkPopularGenreId("jazz"))
        assertEquals(16L, VkApi.vkPopularGenreId("classical"))
        assertEquals(17L, VkApi.vkPopularGenreId("indie"))
        assertNull(VkApi.vkPopularGenreId("any"))
        for (g in listOf("pop", "rock", "rap", "electronics", "indie")) {
            assertTrue(g, VkApi.mixSupportsGenre(g))
        }
        for (g in listOf("jazz", "classical", "any", "")) {
            assertFalse(g, VkApi.mixSupportsGenre(g))
        }
    }

    @Test
    fun parseVkMixSettings_readsCategoriesOptionsAndDefaults() {
        val response = Json.parseToJsonElement(
            """
            {
              "settings": {
                "mix_categories": [
                  {
                    "id": "vibes",
                    "title": "Настроение",
                    "options": [
                      { "id": "calm", "title": "Спокойное", "selected": true },
                      { "id": "active", "title": "Бодрое", "selected": false }
                    ]
                  },
                  {
                    "id": "langs",
                    "title": "Язык",
                    "options": [ { "id": "ru", "title": "Русский", "selected": false } ]
                  },
                  { "id": "empty", "title": "Без опций" },
                  { "id": "" }
                ]
              }
            }
            """.trimIndent(),
        )
        val categories = VkApi.parseVkMixSettings(response)
        assertEquals(listOf("vibes", "langs", "empty"), categories.map { it.id })
        assertEquals("Настроение", categories[0].title)
        assertEquals(listOf("calm", "active"), categories[0].options.map { it.id })
        assertTrue(categories[0].options[0].selected)
        assertFalse(categories[0].options[1].selected)
        assertEquals(mapOf("vibes" to listOf("calm")), VkApi.vkMixSelectedOptions(categories))
        assertTrue(VkApi.parseVkMixSettings(Json.parseToJsonElement("""{"response":{}}""")).isEmpty())
    }
}
