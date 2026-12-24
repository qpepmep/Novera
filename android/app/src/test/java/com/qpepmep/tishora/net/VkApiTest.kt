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
}
