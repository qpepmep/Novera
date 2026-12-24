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

class SpotifyApiTest {

    @Test
    fun mapTrack_readsPreviewAndMetadata() {
        val raw = Json.parseToJsonElement(
            """
            {
              "id": "4uLU6hMCjMI75M1A2tKUQC",
              "name": "Never Gonna Give You Up",
              "duration_ms": 213573,
              "preview_url": "https://p.scdn.co/mp3-preview/abc",
              "is_local": false,
              "artists": [ { "name": "Rick Astley" } ],
              "album": {
                "name": "Whenever You Need Somebody",
                "images": [ { "url": "https://i.scdn.co/image/abc" } ],
                "release_date": "1987-11-12",
                "genres": [ "dance pop" ]
              },
              "external_urls": { "spotify": "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC" }
            }
            """.trimIndent(),
        ).jsonObject

        val track = SpotifyApi.mapTrack(raw)
        assertNotNull(track)
        track!!
        assertEquals("spotify:4uLU6hMCjMI75M1A2tKUQC", track.id)
        assertEquals("spotify", track.provider)
        assertEquals("Never Gonna Give You Up", track.title)
        assertEquals("Rick Astley", track.artist)
        assertEquals("Whenever You Need Somebody", track.album)
        assertEquals("https://i.scdn.co/image/abc", track.cover)
        assertEquals(213.573, track.duration, 0.0001)
        assertEquals("dance pop", track.genre)
        assertEquals(1987L, track.year)
        assertEquals("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC", track.externalUrl)
        assertEquals("https://p.scdn.co/mp3-preview/abc", track.src)
        assertTrue(track.playable!!)
        assertTrue(track.isPlayable())
    }

    @Test
    fun mapTrack_withoutPreviewIsNotPlayable() {
        val raw = Json.parseToJsonElement(
            """
            {
              "id": "track2",
              "name": "Без превью",
              "duration_ms": 100000,
              "preview_url": null,
              "artists": [ { "name": "Исполнитель" } ],
              "album": { "name": "Альбом", "images": [] }
            }
            """.trimIndent(),
        ).jsonObject
        val track = SpotifyApi.mapTrack(raw)!!
        assertNull(track.src)
        assertFalse(track.playable!!)
        assertFalse(track.isPlayable())
        assertNull(track.year)
    }

    @Test
    fun mapTrack_skipsLocalFilesAndMissingIds() {
        assertNull(SpotifyApi.mapTrack(null))
        assertNull(
            SpotifyApi.mapTrack(
                Json.parseToJsonElement("""{"id":"x","name":"Local","is_local":true}""").jsonObject,
            ),
        )
        assertNull(SpotifyApi.mapTrack(Json.parseToJsonElement("""{"name":"Без id"}""").jsonObject))
    }

    @Test
    fun friendlyError_explainsSpotifyRestrictions() {
        assertTrue(SpotifyApi.friendlyError("HTTP 403: Player check failed: premium subscription required").contains("Premium"))
        assertTrue(SpotifyApi.friendlyError("HTTP 429").contains("Слишком много запросов"))
        assertTrue(SpotifyApi.friendlyError("invalid_grant").contains("устарели"))
        assertEquals("Неизвестная ошибка", SpotifyApi.friendlyError(""))
    }
}
