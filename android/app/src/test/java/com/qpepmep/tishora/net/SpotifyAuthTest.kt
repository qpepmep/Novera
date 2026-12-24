package com.qpepmep.tishora.net

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.security.MessageDigest
import java.util.Base64

class SpotifyAuthTest {

    @Test
    fun createPkce_producesMatchingS256Challenge() {
        val pkce = SpotifyAuth.createPkce()
        val expectedChallenge = Base64.getUrlEncoder().withoutPadding()
            .encodeToString(MessageDigest.getInstance("SHA-256").digest(pkce.verifier.toByteArray(Charsets.US_ASCII)))
        assertEquals(expectedChallenge, pkce.challenge)
        assertEquals(64, pkce.verifier.length)
        assertEquals(43, pkce.challenge.length)
        assertEquals(22, pkce.state.length)
        val urlSafe = Regex("[A-Za-z0-9_-]+")
        assertTrue(urlSafe.matches(pkce.verifier))
        assertTrue(urlSafe.matches(pkce.challenge))
        assertTrue(urlSafe.matches(pkce.state))
    }

    @Test
    fun createPkce_isRandomEachTime() {
        val a = SpotifyAuth.createPkce()
        val b = SpotifyAuth.createPkce()
        assertNotEquals(a.verifier, b.verifier)
        assertNotEquals(a.state, b.state)
    }

    @Test
    fun buildAuthUrl_containsAllRequiredParameters() {
        val pkce = SpotifyAuth.Pkce(verifier = "verifier", challenge = "challenge_value", state = "state_value")
        val url = SpotifyAuth.buildAuthUrl(
            clientId = "  client123  ",
            redirectUri = SpotifyAuth.DEFAULT_REDIRECT_URI,
            pkce = pkce,
        )
        assertTrue(url.startsWith("https://accounts.spotify.com/authorize?"))
        assertTrue(url.contains("client_id=client123"))
        assertTrue(url.contains("response_type=code"))
        assertTrue(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A47317%2F__tishora%2Fspotify%2Fcallback"))
        assertTrue(url.contains("code_challenge_method=S256"))
        assertTrue(url.contains("code_challenge=challenge_value"))
        assertTrue(url.contains("state=state_value"))
        assertTrue(url.contains("scope=user-read-private"))
    }

    @Test
    fun defaultRedirectUri_usesLoopbackPortRangeStart() {
        assertEquals(47317, SpotifyAuth.PORT_FIRST)
        assertEquals("http://127.0.0.1:${SpotifyAuth.PORT_FIRST}${SpotifyAuth.CALLBACK_PATH}", SpotifyAuth.DEFAULT_REDIRECT_URI)
        assertTrue(SpotifyAuth.PORT_LAST > SpotifyAuth.PORT_FIRST)
    }
}
