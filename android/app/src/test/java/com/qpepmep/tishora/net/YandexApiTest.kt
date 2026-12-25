package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.isPlayable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class YandexApiTest {

    @Test
    fun mapTrack_convertsCoverDurationAndLinks() {
        val raw = Json.parseToJsonElement(
            """
            {
              "id": 12345,
              "title": "Песня",
              "durationMs": 185000,
              "coverUri": "avatars.mds.example/%%/orig",
              "artists": [ { "name": "Первый" }, { "name": "Второй" } ],
              "albums": [ { "id": 777, "title": "Альбом", "genre": "rock" } ],
              "year": 2020
            }
            """.trimIndent(),
        ).jsonObject

        val track = YandexApi.mapTrack(raw)
        assertNotNull(track)
        track!!
        assertEquals("yandex:12345", track.id)
        assertEquals("yandex", track.provider)
        assertEquals("12345", track.providerId)
        assertEquals("Песня", track.title)
        assertEquals("Первый, Второй", track.artist)
        assertEquals("Альбом", track.album)
        assertEquals("https://avatars.mds.example/400x400/orig", track.cover)
        assertEquals(185.0, track.duration, 0.0001)
        assertEquals("rock", track.genre)
        assertEquals(2020L, track.year)
        assertEquals("https://music.yandex.ru/album/777/track/12345", track.externalUrl)
        assertTrue(track.isPlayable())
    }

    @Test
    fun mapTrack_usesFallbacksForMissingFields() {
        val raw = Json.parseToJsonElement(
            """{"id": 99, "durationMs": 0, "artists": [], "albums": []}""",
        ).jsonObject
        val track = YandexApi.mapTrack(raw)!!
        assertEquals("yandex:99", track.id)
        assertEquals("Без названия", track.title)
        assertEquals("Яндекс Музыка", track.artist)
        assertEquals("", track.cover)
        assertEquals("https://music.yandex.ru/track/99", track.externalUrl)
        assertEquals(0.0, track.duration, 0.0)
    }

    @Test
    fun mapTrack_returnsNullWithoutId() {
        assertNull(YandexApi.mapTrack(null))
        assertNull(YandexApi.mapTrack(Json.parseToJsonElement("""{"title":"Без id"}""").jsonObject))
    }

    @Test
    fun downloadInfoOptions_readsResultArray() {
        val raw = Json.parseToJsonElement(
            """
            {
              "result": [
                {
                  "codec": "mp3",
                  "bitrateInKbps": 192,
                  "preview": false,
                  "downloadInfoUrl": "https://example.test/1?x=1"
                },
                {
                  "codec": "aac",
                  "bitrateInKbps": 64,
                  "preview": true,
                  "downloadInfoUrl": "https://example.test/2"
                }
              ]
            }
            """.trimIndent(),
        )
        val options = YandexApi.downloadInfoOptions(raw)
        assertEquals(2, options.size)
        assertEquals(192L, options[0].long("bitrateInKbps"))
        assertEquals("mp3", options[0].str("codec"))
        assertEquals("https://example.test/1?x=1", options[0].str("downloadInfoUrl"))
        assertEquals(true, options[1].bool("preview"))
        assertTrue(YandexApi.downloadInfoOptions(Json.parseToJsonElement("""{"result":{}}""")).isEmpty())
        assertTrue(YandexApi.downloadInfoOptions(Json.parseToJsonElement("""[]""")).isEmpty())
    }
}
