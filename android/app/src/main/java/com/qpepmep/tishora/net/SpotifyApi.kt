package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.Imported
import com.qpepmep.tishora.data.Playlist
import com.qpepmep.tishora.data.SpotifyCfg
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.UserInfo
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import java.util.Locale

/** Spotify Web API: PKCE-вход, библиотека, поиск и 30-секундные превью. */
object SpotifyApi {
    const val SCOPES = "user-read-private playlist-read-private playlist-read-collaborative user-library-read"
    const val TOKEN_URL = "https://accounts.spotify.com/api/token"
    private const val API = "https://api.spotify.com"

    fun friendlyError(raw: String): String {
        val lower = raw.lowercase(Locale.ROOT)
        return when {
            raw.startsWith("Нет связи") -> "Не удалось связаться со Spotify. Проверьте подключение к интернету."
            lower.contains("invalid_grant") -> "Сессия или код входа Spotify устарели. Нажмите «Войти через Spotify» ещё раз."
            raw.startsWith("HTTP 429") -> "Слишком много запросов к Spotify. Подождите немного и повторите."
            lower.contains("premium subscription required") || lower.contains("active premium") ->
                "Spotify разрешает API только владельцу приложения с активной подпиской Spotify Premium. Оформите Premium на аккаунте, где создано приложение, и нажмите «Синхронизировать» ещё раз."
            lower.contains("not registered") || lower.contains("may not be registered") ->
                "Этот аккаунт Spotify не добавлен в приложение. В Spotify Developer Dashboard откройте приложение → User Management и добавьте аккаунт (до 5 пользователей)."
            raw.startsWith("HTTP 400") -> "Spotify отклонил запрос. Проверьте Client ID и Redirect URI в настройках приложения Spotify."
            raw.startsWith("HTTP 401") || raw.startsWith("HTTP 403") -> "Spotify отклонил запрос. Проверьте Client ID, Redirect URI или войдите заново."
            raw.startsWith("HTTP 5") -> "Сервис Spotify временно недоступен. Попробуйте ещё раз чуть позже."
            raw.isBlank() -> "Неизвестная ошибка"
            else -> raw
        }
    }

    private fun genreValue(element: JsonElement?): String? = when (element) {
        is JsonPrimitive -> element.contentOrNull?.trim()?.takeIf { it.isNotEmpty() }
        is JsonArray -> element.filterIsInstance<JsonPrimitive>().mapNotNull { it.contentOrNull?.trim() }
            .firstOrNull { it.isNotEmpty() }
        else -> null
    }

    fun mapTrack(t: JsonObject?): Track? {
        if (t == null) return null
        if (t.bool("is_local") == true) return null
        val id = t.str("id")
        if (id.isEmpty()) return null
        val album = t.objOrNull("album") ?: JsonObject(emptyMap())
        val cover = album.objList("images").firstOrNull()?.str("url").orEmpty()
        val artist = t.objList("artists").mapNotNull { it.strOrNull("name") }
            .filter { it.isNotEmpty() }.joinToString(", ")
        val preview = t.strOrNull("preview_url")?.takeIf { it.isNotEmpty() }
        return Track(
            id = "spotify:$id",
            provider = "spotify",
            providerId = id,
            title = t.str("name"),
            artist = artist.ifEmpty { "Spotify" },
            album = album.str("name"),
            cover = cover,
            duration = (t.double("duration_ms") ?: 0.0) / 1000.0,
            playable = preview != null,
            src = preview,
            externalUrl = t.objOrNull("external_urls")?.strOrNull("spotify"),
            year = album.str("release_date").take(4).toLongOrNull(),
            genre = genreValue(album["genres"]),
        )
    }

    private fun nowMs(): Long = System.currentTimeMillis()

    private fun refresh(cfg: SpotifyCfg) {
        val now = nowMs()
        if (cfg.accessToken.isNotEmpty() && (cfg.expiresAt == 0L || now + 60_000 < cfg.expiresAt)) return
        if (cfg.refreshToken.isEmpty()) throw ApiException("Сессия Spotify истекла — нажмите «Войти через Spotify» ещё раз.")
        val result = Http.postForm(
            TOKEN_URL,
            listOf(
                "grant_type" to "refresh_token",
                "refresh_token" to cfg.refreshToken,
                "client_id" to cfg.clientId,
            ),
        )
        val d = try {
            parseJson(result.body) as? JsonObject
        } catch (_: Exception) {
            null
        }
        val at = d?.strOrNull("access_token")
        if (result.code == 200 && at != null) {
            cfg.accessToken = at
            d.strOrNull("refresh_token")?.let { cfg.refreshToken = it }
            d.long("expires_in")?.let { cfg.expiresAt = nowMs() + it * 1000 }
            return
        }
        val msg = d?.strOrNull("error_description") ?: d?.strOrNull("error") ?: "HTTP ${result.code}"
        throw ApiException(msg)
    }

    private fun getOnce(cfg: SpotifyCfg, pathOrUrl: String): HttpResult {
        val url = if (pathOrUrl.startsWith("https://")) pathOrUrl else API + pathOrUrl
        return Http.get(url, mapOf("Authorization" to "Bearer ${cfg.accessToken}"))
    }

    private fun get(cfg: SpotifyCfg, pathOrUrl: String): JsonElement {
        refresh(cfg)
        var result = getOnce(cfg, pathOrUrl)
        if (result.code == 401) {
            cfg.accessToken = ""
            refresh(cfg)
            result = getOnce(cfg, pathOrUrl)
        }
        if (!result.ok) throw ApiException(statusErr(result.code, result.body))
        return parseJson(result.body)
    }

    private fun syncInner(cfg: SpotifyCfg): Imported {
        val me = get(cfg, "/me") as? JsonObject ?: throw ApiException("Spotify вернул пустой профиль")
        val image = me.objList("images").firstOrNull()?.str("url").orEmpty()
        val user = UserInfo(
            name = me.str("display_name").ifEmpty { me.str("id") },
            login = me.str("id"),
            id = me.str("id"),
            avatar = image,
            product = me.str("product"),
        )
        val tracks = ArrayList<Track>()
        val playlists = ArrayList<Playlist>()
        val seen = HashSet<String>()
        val likedIds = ArrayList<String>()
        var firstErr: String? = null

        var url = "/me/tracks?limit=50"
        var pages = 0
        while (url.isNotEmpty() && pages < 20) {
            try {
                val page = get(cfg, url) as? JsonObject
                for (it in page?.objList("items").orEmpty()) {
                    val t = mapTrack(it.objOrNull("track")) ?: continue
                    likedIds.add(t.id)
                    if (seen.add(t.id)) tracks.add(t)
                }
                url = page?.str("next").orEmpty()
            } catch (e: ApiException) {
                if (firstErr == null) firstErr = e.raw
                break
            }
            pages++
        }

        val pls = ArrayList<JsonObject>()
        url = "/me/playlists?limit=50"
        pages = 0
        while (url.isNotEmpty() && pages < 20 && pls.size < 1000) {
            try {
                val page = get(cfg, url) as? JsonObject
                pls.addAll(page?.objList("items").orEmpty())
                url = page?.str("next").orEmpty()
            } catch (e: ApiException) {
                if (firstErr == null) firstErr = e.raw
                break
            }
            pages++
        }

        for (pl in pls) {
            val plId = pl.str("id")
            if (plId.isEmpty()) continue
            val plTracks = ArrayList<Track>()
            var plUrl = "/playlists/${enc(plId)}/tracks?limit=100"
            var plPages = 0
            var okAny = true
            while (plUrl.isNotEmpty() && plPages < 10 && plTracks.size < 1000) {
                try {
                    val full = get(cfg, plUrl) as? JsonObject
                    for (it in full?.objList("items").orEmpty()) {
                        val m = mapTrack(it.objOrNull("track")) ?: continue
                        if (seen.add(m.id)) tracks.add(m)
                        plTracks.add(m)
                    }
                    plUrl = full?.str("next").orEmpty()
                } catch (e: ApiException) {
                    okAny = false
                    if (firstErr == null) firstErr = e.raw
                    break
                }
                plPages++
            }
            if (!okAny && plTracks.isEmpty()) continue
            playlists.add(
                Playlist(
                    id = "spotify:pl:$plId",
                    provider = "spotify",
                    title = pl.str("name"),
                    description = pl.str("description"),
                    trackIds = plTracks.map { it.id },
                    cover = pl.objList("images").firstOrNull()?.str("url"),
                    externalUrl = pl.objOrNull("external_urls")?.strOrNull("spotify"),
                ),
            )
        }

        val liked = likedIds.take(1000)
        if (liked.isNotEmpty()) {
            playlists.add(
                Playlist(
                    id = "spotify:pl:liked",
                    provider = "spotify",
                    title = "Понравилось",
                    description = "Треки, сохранённые в Spotify",
                    trackIds = liked,
                    externalUrl = "https://open.spotify.com/collection/tracks",
                    count = tracks.size.toLong(),
                ),
            )
        }
        if (tracks.isEmpty() && firstErr != null) throw ApiException(firstErr)
        return Imported(user = user, tracks = tracks, playlists = playlists)
    }

    fun sync(cfg: SpotifyCfg): Imported = try {
        syncInner(cfg)
    } catch (e: ApiException) {
        throw ApiException(friendlyError(e.raw))
    }

    fun search(cfg: SpotifyCfg, q: String): List<Track> = try {
        val data = get(cfg, "/search?type=track&limit=24&q=${enc(q)}") as? JsonObject
        data?.objOrNull("tracks")?.objList("items").orEmpty().mapNotNull { mapTrack(it) }
    } catch (e: ApiException) {
        throw ApiException(friendlyError(e.raw))
    }

    /** Обменивает код авторизации PKCE на токены. */
    fun exchangeCode(clientId: String, code: String, redirectUri: String, verifier: String): SpotifyCfg {
        val result = Http.postForm(
            TOKEN_URL,
            listOf(
                "grant_type" to "authorization_code",
                "code" to code,
                "redirect_uri" to redirectUri,
                "client_id" to clientId,
                "code_verifier" to verifier,
            ),
        )
        val d = try {
            parseJson(result.body) as? JsonObject
        } catch (_: Exception) {
            null
        }
        val access = d?.strOrNull("access_token")
        if (result.code != 200 || access == null) {
            val raw = d?.strOrNull("error_description") ?: d?.strOrNull("error") ?: "HTTP ${result.code}"
            val detail = if (result.code != 200) "HTTP ${result.code}: $raw" else raw
            throw ApiException(friendlyError(detail))
        }
        return SpotifyCfg(
            clientId = clientId.trim(),
            accessToken = access,
            refreshToken = d.str("refresh_token"),
            expiresAt = nowMs() + (d.long("expires_in") ?: 3600L) * 1000,
            connected = true,
            scope = d.str("scope").ifEmpty { SCOPES },
        )
    }
}
