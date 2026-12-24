package com.qpepmep.tishora.playback

import com.qpepmep.tishora.data.Track
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PlaybackFormatTest {

    @Test
    fun formatTime_handlesMinutesAndHours() {
        assertEquals("0:00", PlayerManager.formatTime(0L))
        assertEquals("0:00", PlayerManager.formatTime(-500L))
        assertEquals("1:05", PlayerManager.formatTime(65_000L))
        assertEquals("59:59", PlayerManager.formatTime(3_599_000L))
        assertEquals("1:01:01", PlayerManager.formatTime(3_661_000L))
    }

    @Test
    fun formatDuration_convertsSeconds() {
        assertEquals("", PlayerManager.formatDuration(0.0))
        assertEquals("", PlayerManager.formatDuration(-1.0))
        assertEquals("3:33", PlayerManager.formatDuration(213.0))
        assertEquals("1:00:00", PlayerManager.formatDuration(3600.0))
    }

    @Test
    fun repeatMode_roundTripsAllStates() {
        for (label in listOf("off", "all", "one")) {
            assertEquals(label, PlayerManager.repeatLabel(PlayerManager.repeatModeOf(label)))
        }
        assertEquals("off", PlayerManager.repeatLabel(PlayerManager.repeatModeOf("unknown")))
    }

    @Test
    fun playbackUiState_navigationFlags() {
        val queue = (1..3).map { Track(id = "t$it", provider = "yandex", providerId = "$it") }

        val start = PlaybackUiState(queue = queue, currentIndex = 0)
        assertTrue(start.hasNext)
        assertFalse(start.hasPrevious)

        val middle = PlaybackUiState(queue = queue, currentIndex = 1)
        assertTrue(middle.hasNext)
        assertTrue(middle.hasPrevious)

        val end = PlaybackUiState(queue = queue, currentIndex = 2)
        assertFalse(end.hasNext)
        assertTrue(end.hasPrevious)

        val repeatAll = PlaybackUiState(queue = queue, currentIndex = 2, repeat = "all")
        assertTrue(repeatAll.hasNext)

        val single = PlaybackUiState(queue = queue, currentIndex = 0)
        assertFalse(single.hasPrevious)
        assertEquals(-1, PlaybackUiState().currentIndex)
    }
}
