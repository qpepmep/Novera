package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.SpotifyCfg
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.SocketTimeoutException
import java.security.MessageDigest
import java.security.SecureRandom
import java.util.Base64

/** Вход Spotify (Authorization Code + PKCE) через loopback-сервер и браузер. */
object SpotifyAuth {
    const val PORT_FIRST = 47317
    const val PORT_LAST = 47356
    const val CALLBACK_PATH = "/__tishora/spotify/callback"
    const val DEFAULT_REDIRECT_URI = "http://127.0.0.1:47317$CALLBACK_PATH"
    private const val MAX_WAIT_MS = 240_000L

    data class Pkce(val verifier: String, val challenge: String, val state: String)

    fun createPkce(): Pkce {
        val random = SecureRandom()
        val verifierBytes = ByteArray(48).also { random.nextBytes(it) }
        val verifier = base64Url(verifierBytes)
        val challenge = base64Url(MessageDigest.getInstance("SHA-256").digest(verifier.toByteArray(Charsets.US_ASCII)))
        val stateBytes = ByteArray(16).also { random.nextBytes(it) }
        return Pkce(verifier, challenge, base64Url(stateBytes))
    }

    fun base64Url(bytes: ByteArray): String =
        Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)

    fun buildAuthUrl(clientId: String, redirectUri: String, pkce: Pkce): String =
        "https://accounts.spotify.com/authorize?client_id=${enc(clientId.trim())}" +
            "&response_type=code&redirect_uri=${enc(redirectUri)}" +
            "&code_challenge_method=S256&code_challenge=${enc(pkce.challenge)}" +
            "&state=${enc(pkce.state)}&scope=${enc(SpotifyApi.SCOPES)}"

    private fun htmlPage(title: String, message: String): String =
        "<!doctype html><html lang=\"ru\"><head><meta charset=\"utf-8\">" +
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>$title</title>" +
            "<style>body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0b0c0e;color:#f1f1ee;" +
            "font:16px system-ui,sans-serif;padding:24px;box-sizing:border-box}div{max-width:420px;padding:32px;" +
            "border:1px solid #1f2227;border-radius:20px;background:#101114;text-align:center}" +
            "b{display:block;font-size:24px;margin-bottom:10px;color:#9ad1c3}</style></head><body><div>" +
            "<b>Tishora · $title</b>$message</div></body></html>"

    /**
     * Открывает страницу входа Spotify в браузере, ждёт редирект на loopback и возвращает
     * готовую конфигурацию с токенами. Отмена корутины закрывает локальный сервер.
     */
    suspend fun login(clientId: String, openBrowser: (String) -> Unit): SpotifyCfg {
        if (clientId.trim().isEmpty()) throw ApiException("Укажите Client ID приложения Spotify из Developer Dashboard.")
        val pkce = createPkce()
        var server: ServerSocket? = null
        var port = 0
        for (p in PORT_FIRST..PORT_LAST) {
            try {
                val s = ServerSocket()
                s.reuseAddress = true
                s.bind(InetSocketAddress(InetAddress.getByName("127.0.0.1"), p))
                s.soTimeout = 500
                server = s
                port = p
                break
            } catch (_: Exception) {
            }
        }
        val socket = server ?: throw ApiException("Не удалось открыть локальный порт для входа Spotify.")
        val redirect = "http://127.0.0.1:$port$CALLBACK_PATH"
        val authUrl = buildAuthUrl(clientId, redirect, pkce)
        try {
            withContext(Dispatchers.Main) { openBrowser(authUrl) }
            val started = System.currentTimeMillis()
            var code: String? = null
            var error: String? = null
            var gotState = ""
            while (code == null && error == null) {
                currentCoroutineContext().ensureActive()
                if (System.currentTimeMillis() - started > MAX_WAIT_MS) {
                    throw ApiException("Окно входа Spotify не ответило за 4 минуты. Попробуйте ещё раз.")
                }
                val client = try {
                    socket.accept()
                } catch (_: SocketTimeoutException) {
                    continue
                } catch (_: Exception) {
                    break
                }
                client.use { conn ->
                    conn.soTimeout = 2000
                    val reader = BufferedReader(InputStreamReader(conn.getInputStream(), Charsets.UTF_8))
                    val requestLine = reader.readLine().orEmpty()
                    val target = requestLine.split(' ').getOrNull(1).orEmpty()
                    val path = target.substringBefore('?')
                    val out = conn.getOutputStream()
                    if (path == CALLBACK_PATH) {
                        val query = parseQuery(target.substringAfter('?', ""))
                        val html = htmlPage("Вход через Spotify", "Вход завершён. Это окно можно закрыть и вернуться в приложение.")
                        val bytes = html.toByteArray(Charsets.UTF_8)
                        out.write(
                            ("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n" +
                                "Content-Length: ${bytes.size}\r\nConnection: close\r\n\r\n").toByteArray(Charsets.US_ASCII),
                        )
                        out.write(bytes)
                        out.flush()
                        val err = query["error"].orEmpty()
                        val c = query["code"].orEmpty()
                        gotState = query["state"].orEmpty()
                        if (err.isNotEmpty()) error = err
                        else if (c.isEmpty()) error = "empty_code"
                        else code = c
                    } else {
                        val bytes = "Not found".toByteArray(Charsets.UTF_8)
                        out.write(
                            ("HTTP/1.1 404 Not Found\r\nContent-Type: text/plain; charset=utf-8\r\n" +
                                "Content-Length: ${bytes.size}\r\nConnection: close\r\n\r\n").toByteArray(Charsets.US_ASCII),
                        )
                        out.write(bytes)
                        out.flush()
                    }
                }
            }
            error?.let { err ->
                if (err == "access_denied" || err == "cancelled") {
                    throw ApiException("Вход через Spotify отменён — можно попробовать снова.")
                }
                throw ApiException("Spotify не завершил вход: $err")
            }
            val authCode = code ?: throw ApiException("Вход через Spotify не завершён.")
            if (gotState.isNotEmpty() && gotState != pkce.state) throw ApiException("Spotify не завершил вход: state_mismatch")
            return withContext(Dispatchers.IO) {
                SpotifyApi.exchangeCode(clientId.trim(), authCode, redirect, pkce.verifier)
            }
        } finally {
            try {
                socket.close()
            } catch (_: Exception) {
            }
        }
    }
}
