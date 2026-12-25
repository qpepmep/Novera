package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.CatalogSearch
import com.qpepmep.tishora.data.Imported
import com.qpepmep.tishora.data.Playlist
import com.qpepmep.tishora.data.SearchEntity
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.UserInfo
import com.qpepmep.tishora.data.YandexCfg
import com.qpepmep.tishora.data.YandexDevicePoll
import com.qpepmep.tishora.data.YandexDeviceStart
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.put
import java.security.MessageDigest

/** Яндекс Музыка: OAuth Device Flow, синхронизация, поиск, Rotor и прямые потоки. */
object YandexApi {
    const val CLIENT_ID = "23cabbbdc6cd418abb4b39c32c41195d"
    const val CLIENT_SECRET = "53bc75238f0c4d08a118e51fe9203300"
    private const val TOKEN_URL = "https://oauth.yandex.ru/token"
    private const val DEVICE_CODE_URL = "https://oauth.yandex.ru/device/code"
    private const val DEVICE_URL = "https://ya.ru/device"
    private const val SIGN_SALT = "XGRlBW9FXlekgbPrRHuSiA"
    private const val API = "https://api.music.yandex.net"

    fun friendlyError(raw: String): String = when {
        raw.startsWith("Нет связи") -> "Не удалось связаться с API Яндекс Музыки. Проверьте подключение к интернету и повторите попытку."
        raw.startsWith("HTTP 451") -> "Яндекс Музыка недоступна из вашей сети (HTTP 451). Если включён VPN, отключите его или выберите российский сервер."
        raw.startsWith("HTTP 401") -> "Яндекс Музыка не приняла токен (HTTP 401). Войдите через Яндекс заново."
        raw.startsWith("HTTP 403") -> "Яндекс не разрешил доступ (HTTP 403). Возможно, трек доступен только с подпиской Яндекс Плюс."
        else -> raw
    }

    private fun nowMs(): Long = System.currentTimeMillis()

    private fun refresh(cfg: YandexCfg) {
        if (cfg.refreshToken.isEmpty()) throw ApiException("Нет refresh token")
        val result = Http.postForm(
            TOKEN_URL,
            listOf(
                "grant_type" to "refresh_token",
                "refresh_token" to cfg.refreshToken,
                "client_id" to CLIENT_ID,
                "client_secret" to CLIENT_SECRET,
            ),
        )
        val data = try {
            parseJson(result.body) as? JsonObject
        } catch (_: Exception) {
            null
        }
        val access = data?.strOrNull("access_token")
        if (result.code == 200 && access != null) {
            cfg.token = access
            data.strOrNull("refresh_token")?.let { cfg.refreshToken = it }
            cfg.expiresAt = data.long("expires_in")?.let { nowMs() + it * 1000 } ?: 0
            return
        }
        throw ApiException(data?.strOrNull("error_description") ?: "Не удалось обновить токен")
    }

    fun ensure(cfg: YandexCfg) {
        if (cfg.token.isEmpty()) throw ApiException("Войдите через Яндекс или укажите OAuth-токен")
        if (cfg.expiresAt == 0L) return
        val now = nowMs()
        if (cfg.refreshToken.isNotEmpty() && now + 120_000 > cfg.expiresAt) {
            try {
                refresh(cfg)
            } catch (e: Exception) {
                if (now >= cfg.expiresAt) throw ApiException("Сессия Яндекса истекла — войдите через Яндекс заново")
            }
        } else if (now >= cfg.expiresAt) {
            throw ApiException("Сессия Яндекса истекла — войдите через Яндекс заново")
        }
    }

    private fun get(cfg: YandexCfg, path: String): JsonElement {
        ensure(cfg)
        return getJson(API + path, mapOf("Authorization" to "OAuth ${cfg.token}", "Accept-Language" to "ru"))
    }

    private fun postJson(cfg: YandexCfg, path: String, body: JsonObject): JsonElement {
        ensure(cfg)
        val result = Http.postJson(
            API + path,
            body.toJsonString(),
            mapOf(
                "Authorization" to "OAuth ${cfg.token}",
                "Accept-Language" to "ru",
                "Content-Type" to "application/json",
                "X-Yandex-Music-Client" to "YandexMusicDesktopAppWindows/5.95.0",
                "X-Yandex-Music-Frontend" to "new",
                "X-Yandex-Music-Without-Invocation-Info" to "1",
            ),
        )
        if (!result.ok) throw ApiException(statusErr(result.code, result.body))
        return try {
            parseJson(result.body)
        } catch (_: Exception) {
            throw ApiException("Некорректный ответ Rotor")
        }
    }

    private fun genreValue(element: JsonElement?): String? {
        return when (element) {
            is JsonPrimitive -> element.contentOrNull?.trim()?.takeIf { it.isNotEmpty() }
            is JsonArray -> element.filterIsInstance<JsonPrimitive>().mapNotNull { it.contentOrNull?.trim() }
                .firstOrNull { it.isNotEmpty() }
            else -> null
        }
    }

    fun mapTrack(t: JsonObject?): Track? {
        if (t == null) return null
        val idStr = t.str("id")
        if (idStr.isEmpty()) return null
        val albums = t.objList("albums")
        val album0 = albums.firstOrNull()
        val artist = t.objList("artists").mapNotNull { it.strOrNull("name") }
            .filter { it.isNotEmpty() }.joinToString(", ")
        var cover = t.str("coverUri")
        if (cover.isEmpty()) cover = album0?.str("coverUri").orEmpty()
        if (cover.isNotEmpty()) cover = "https://" + cover.replace("%%", "400x400")
        val albumId = album0?.str("id").orEmpty()
        val title = t.str("title").ifEmpty { "Без названия" }
        return Track(
            id = "yandex:$idStr",
            provider = "yandex",
            providerId = idStr,
            title = title,
            artist = artist.ifEmpty { "Яндекс Музыка" },
            album = album0?.str("title").orEmpty(),
            cover = cover,
            duration = (t.double("durationMs") ?: 0.0) / 1000.0,
            externalUrl = if (albumId.isNotEmpty()) "https://music.yandex.ru/album/$albumId/track/$idStr" else "https://music.yandex.ru/track/$idStr",
            year = t.long("year"),
            genre = genreValue(t["genre"]) ?: genreValue(album0?.get("genre")),
            playable = true,
        )
    }

    fun sync(cfg: YandexCfg): Imported {
        try {
            val status = get(cfg, "/account/status")
            val acc = status.path("result", "account") ?: throw ApiException("Яндекс не подтвердил вход в Музыку. Войдите через Яндекс заново.")
            val uid = acc.str("uid")
            if (uid.isEmpty()) throw ApiException("Яндекс не подтвердил вход в Музыку. Войдите через Яндекс заново.")
            val displayName = acc.str("displayName").ifEmpty { acc.str("login") }.ifEmpty { "Аккаунт" }
            val user = UserInfo(
                name = displayName,
                login = acc.str("login"),
                id = uid,
                avatar = acc.str("avatarUrl"),
            )
            val tracks = ArrayList<Track>()
            val playlists = ArrayList<Playlist>()
            val seen = HashSet<String>()

            val list = get(cfg, "/users/${enc(uid)}/playlists/list")
            for (p in (list as? JsonObject)?.objList("result").orEmpty()) {
                val kind = p.str("kind")
                if (kind.isEmpty()) continue
                val full = try {
                    get(cfg, "/users/${enc(uid)}/playlists/${enc(kind)}?rich=false")
                } catch (_: Exception) {
                    continue
                }
                val ids = ArrayList<String>()
                val arr = full.path("result")?.arrOrNull("tracks")
                if (arr != null) {
                    for (x in arr) {
                        val xo = x as? JsonObject ?: continue
                        val t = xo.objOrNull("track") ?: xo
                        val m = mapTrack(t) ?: continue
                        ids.add(m.id)
                        if (seen.add(m.id)) tracks.add(m)
                    }
                }
                val coverUri = p.path("cover")?.str("uri").orEmpty()
                val cover = if (coverUri.isEmpty()) null else "https://${coverUri.replace("%%", "400x400")}"
                playlists.add(
                    Playlist(
                        id = "yandex:pl:$kind",
                        provider = "yandex",
                        title = p.str("title").ifEmpty { "Плейлист" },
                        description = p.str("description"),
                        trackIds = ids,
                        cover = cover,
                        externalUrl = "https://music.yandex.ru/users/${user.login.ifEmpty { uid }}/playlists/$kind",
                    ),
                )
            }

            // «Мне нравится» у Яндекса — отдельная коллекция, а не обычный плейлист.
            try {
                val likes = get(cfg, "/users/${enc(uid)}/likes/tracks")
                val likeRows = likes.path("result")?.objList("tracks") ?: emptyList()
                val likeKeys = likeRows.mapNotNull { row ->
                    val id = row.str("id")
                    if (id.isEmpty()) return@mapNotNull null
                    val album = row.str("albumId")
                    if (album.isEmpty()) id else "$album:$id"
                }.take(1000)
                if (likeKeys.isNotEmpty()) {
                    val likedTracks = ArrayList<Track>()
                    for (batch in likeKeys.chunked(100)) {
                        try {
                            val data = get(cfg, "/tracks?trackIds=${enc(batch.joinToString(","))}")
                            for (rawEl in (data as? JsonObject)?.arrOrNull("result").orEmpty()) {
                                val m = mapTrack(rawEl as? JsonObject) ?: continue
                                if (seen.add(m.id)) tracks.add(m)
                                likedTracks.add(m)
                            }
                        } catch (_: Exception) {
                        }
                    }
                    if (likedTracks.isNotEmpty()) {
                        playlists.add(
                            Playlist(
                                id = "yandex:pl:liked",
                                provider = "yandex",
                                title = "Понравилось",
                                description = "Треки, отмеченные в Яндекс Музыке",
                                trackIds = likedTracks.map { it.id },
                                externalUrl = "https://music.yandex.ru/users/${user.login}/likes",
                                count = likeKeys.size.toLong(),
                            ),
                        )
                    }
                }
            } catch (_: Exception) {
            }
            return Imported(user = user, tracks = tracks, playlists = playlists)
        } catch (e: ApiException) {
            throw ApiException(friendlyError(e.raw))
        }
    }

    fun search(cfg: YandexCfg, q: String): List<Track> = catalogSearch(cfg, q).tracks

    /** Поиск по каталогу: треки, исполнители, альбомы и плейлисты за две страницы. */
    fun catalogSearch(cfg: YandexCfg, q: String): CatalogSearch {
        try {
            val outTracks = ArrayList<Track>()
            val outArtists = ArrayList<SearchEntity>()
            val outAlbums = ArrayList<SearchEntity>()
            val outPlaylists = ArrayList<SearchEntity>()
            val seenTracks = HashSet<String>()
            val seenEntities = HashSet<String>()
            for (page in 0..1) {
                val data = get(cfg, "/search?text=${enc(q)}&type=all&page=$page&nocorrect=false")
                val result = data.path("result") ?: break
                val tracks = result.objOrNull("tracks")?.arrOrNull("results") ?: result.arrOrNull("tracks")
                for (raw in tracks.orEmpty()) {
                    val t = mapTrack(raw as? JsonObject) ?: continue
                    if (seenTracks.add(t.id)) outTracks.add(t)
                }
                result.objOrNull("artists")?.arrOrNull("results")?.let { list ->
                    for (raw in list) addEntity(raw as? JsonObject, "yandex", outArtists, seenEntities)
                }
                result.objOrNull("albums")?.arrOrNull("results")?.let { list ->
                    for (raw in list) addEntity(raw as? JsonObject, "yandex", outAlbums, seenEntities)
                }
                result.objOrNull("playlists")?.arrOrNull("results")?.let { list ->
                    for (raw in list) addEntity(raw as? JsonObject, "yandex", outPlaylists, seenEntities)
                }
            }
            return CatalogSearch(outTracks, outArtists, outAlbums, outPlaylists)
        } catch (e: ApiException) {
            throw ApiException(friendlyError(e.raw))
        }
    }

    private fun addEntity(raw: JsonObject?, provider: String, dest: MutableList<SearchEntity>, seen: MutableSet<String>) {
        if (raw == null) return
        val title = raw.str("name").ifEmpty { raw.str("title") }
        if (title.isEmpty()) return
        val coverUri = raw.str("coverUri").ifEmpty { raw.objOrNull("cover")?.str("uri").orEmpty() }
        val cover = if (coverUri.isEmpty()) "" else "https://" + coverUri.replace("%%", "400x400")
        val subtitle = raw.str("description").ifEmpty {
            raw.objList("artists").mapNotNull { it.strOrNull("name") }.filter { it.isNotEmpty() }.joinToString(", ")
        }
        val url = raw.str("url")
        if (!seen.add("$provider|$title|$url")) return
        dest.add(SearchEntity(title = title, subtitle = subtitle, cover = cover, url = url, provider = provider))
    }

    /**
     * Варианты потока из ответа download-info. API возвращает их в поле `result` массивом,
     * но на всякий случай поддерживаем и ответ без обёртки.
     */
    internal fun downloadInfoOptions(info: JsonElement): List<JsonObject> {
        var raw = info
        (raw as? JsonObject)?.get("result")?.let { raw = it }
        return (raw as? JsonArray)?.filterIsInstance<JsonObject>() ?: emptyList()
    }

    /** Прямая ссылка на MP3: download-info → подписанный JSON/XML → get-mp3. Возвращает (url, preview). */
    fun resolveStream(cfg: YandexCfg, trackId: String): Pair<String, Boolean> {
        try {
            val info: JsonElement = try {
                get(cfg, "/tracks/${enc(trackId)}/download-info")
            } catch (e: ApiException) {
                throw when {
                    e.raw.startsWith("HTTP 403") -> ApiException("Яндекс не разрешил воспроизведение (HTTP 403). Возможно, трек доступен только с подпиской Яндекс Плюс.")
                    e.raw.startsWith("HTTP 404") -> ApiException("Трек не найден в Яндекс Музыке (HTTP 404). Возможно, он удалён или недоступен в вашем регионе.")
                    else -> ApiException(friendlyError(e.raw))
                }
            }
            val list = downloadInfoOptions(info)
            if (list.isEmpty()) throw ApiException("Яндекс не вернул варианты потока для этого трека")
            fun score(x: JsonObject): Long {
                var s = x.long("bitrateInKbps") ?: 0L
                if (x.str("codec") == "mp3") s += 10_000
                if (x.bool("preview") != true) s += 100_000
                return s
            }
            val best = list.maxByOrNull { score(it) } ?: throw ApiException("Яндекс не вернул варианты потока для этого трека")
            val preview = best.bool("preview") ?: false
            var infoUrl = best.str("downloadInfoUrl")
            if (infoUrl.isEmpty()) throw ApiException("Яндекс не вернул ссылку на поток трека")
            if (infoUrl.startsWith("http://")) infoUrl = "https://" + infoUrl.removePrefix("http://")
            infoUrl += if (infoUrl.contains('?')) "&format=json" else "?format=json"
            val textResult = Http.get(infoUrl)
            if (!textResult.ok) throw ApiException(friendlyError(statusErr(textResult.code, textResult.body)))
            val text = textResult.body
            val parsed = try {
                parseJson(text)
            } catch (_: Exception) {
                null
            }
            var host = ""
            var path = ""
            var ts = ""
            var s = ""
            val obj = (parsed as? JsonObject)?.objOrNull("result") ?: parsed as? JsonObject
            if (obj != null) {
                host = obj.str("host")
                path = obj.str("path")
                ts = obj.str("ts")
                s = obj.str("s")
            }
            if (host.isEmpty()) {
                fun tag(name: String): String {
                    val open = "<$name>"
                    val close = "</$name>"
                    val a = text.indexOf(open)
                    if (a < 0) return ""
                    val b = text.indexOf(close, a + open.length)
                    if (b < 0) return ""
                    return text.substring(a + open.length, b).trim()
                }
                host = tag("host")
                path = tag("path")
                ts = tag("ts")
                s = tag("s")
            }
            if (host.isEmpty() || path.isEmpty() || ts.isEmpty() || s.isEmpty()) {
                throw ApiException("Яндекс вернул некорректную ссылку на поток. Попробуйте ещё раз.")
            }
            val pathTail = if (path.length > 1) path.substring(1) else ""
            val sign = md5Hex("$SIGN_SALT$pathTail$s")
            return Pair("https://$host/get-mp3/$sign/$ts$path", preview)
        } catch (e: ApiException) {
            throw ApiException(friendlyError(e.raw))
        }
    }

    private fun md5Hex(input: String): String {
        val digest = MessageDigest.getInstance("MD5").digest(input.toByteArray(Charsets.UTF_8))
        return digest.joinToString("") { "%02x".format(it) }
    }

    fun deviceStart(deviceId: String): YandexDeviceStart {
        val result = try {
            Http.postForm(
                DEVICE_CODE_URL,
                listOf(
                    "client_id" to CLIENT_ID,
                    "device_id" to deviceId,
                    "device_name" to "Tishora Android",
                ),
            )
        } catch (_: ApiException) {
            throw ApiException("Не удалось связаться с oauth.yandex.ru. Проверьте подключение к интернету и повторите попытку.")
        }
        val d = try {
            parseJson(result.body) as? JsonObject
        } catch (_: Exception) {
            null
        }
        val dc = d?.str("device_code").orEmpty()
        val uc = d?.str("user_code").orEmpty()
        if (result.code >= 400 || dc.isEmpty() || uc.isEmpty()) {
            val why = d?.str("error_description").orEmpty().ifEmpty { "HTTP ${result.code}" }
            throw ApiException("Яндекс не выдал код устройства: $why")
        }
        val url = d?.str("verification_url").orEmpty().ifEmpty { DEVICE_URL }
        val interval = (d?.long("interval") ?: 5L).coerceAtLeast(1L)
        val expires = (d?.long("expires_in") ?: 300L).coerceAtLeast(30L)
        return YandexDeviceStart(dc, uc, url, interval, expires)
    }

    fun devicePoll(deviceCode: String): YandexDevicePoll {
        val result = try {
            Http.postForm(
                TOKEN_URL,
                listOf(
                    "grant_type" to "device_code",
                    "code" to deviceCode,
                    "client_id" to CLIENT_ID,
                    "client_secret" to CLIENT_SECRET,
                ),
            )
        } catch (_: ApiException) {
            return YandexDevicePoll.Error("Не удалось связаться с oauth.yandex.ru. Проверьте подключение к интернету.")
        }
        val d = try {
            parseJson(result.body) as? JsonObject
        } catch (_: Exception) {
            null
        } ?: return YandexDevicePoll.Error("Некорректный ответ oauth.yandex.ru (HTTP ${result.code})")
        val at = d.strOrNull("access_token")
        if (at != null && result.code == 200) {
            return YandexDevicePoll.Ok(
                YandexCfg(
                    token = at,
                    refreshToken = d.str("refresh_token"),
                    expiresAt = d.long("expires_in")?.let { nowMs() + it * 1000 } ?: 0,
                    connected = true,
                    method = "device",
                    oauth = true,
                ),
            )
        }
        return when (val err = d.str("error")) {
            "authorization_pending" -> YandexDevicePoll.Pending
            "slow_down" -> YandexDevicePoll.SlowDown((d.long("interval") ?: 6L).coerceAtLeast(1L))
            "expired_token" -> YandexDevicePoll.Expired
            "access_denied" -> YandexDevicePoll.Denied
            else -> YandexDevicePoll.Error(d.str("error_description").ifEmpty { "HTTP ${result.code} (${err.ifEmpty { "unknown" }})" })
        }
    }

    // ------------------------------------------------------------------ Rotor («Моя волна»)

    data class YandexWaveSession(
        val radioSessionId: String,
        val batchId: String,
        val seeds: List<String>,
        val queue: List<String>,
        val tracks: List<Track>,
        val terminated: Boolean,
    )

    data class YandexWaveBatch(
        val batchId: String,
        val tracks: List<Track>,
        val queue: List<String>,
        val terminated: Boolean,
        val unknownSession: Boolean,
        val adsOnly: Boolean,
    )

    private val ROTOR_TS: java.time.format.DateTimeFormatter =
        java.time.format.DateTimeFormatter.ofPattern("yyyy-MM-dd'T'HH:mm:ss.SSS'Z'", java.util.Locale.US)
            .withZone(java.time.ZoneOffset.UTC)

    /** Обратная связь Rotor (обучает рекомендации, не меняет коллекцию лайков). */
    fun rotorFeedback(
        cfg: YandexCfg,
        sessionId: String,
        batchId: String,
        eventType: String,
        trackId: String? = null,
        playedSeconds: Double? = null,
    ): Boolean {
        if (sessionId.isEmpty()) return false
        val body = buildJsonObject {
            put(
                "event",
                buildJsonObject {
                    put("type", eventType)
                    put("timestamp", ROTOR_TS.format(java.time.Instant.ofEpochMilli(nowMs())))
                    if (!trackId.isNullOrEmpty()) put("trackId", trackId)
                    if (playedSeconds != null) put("totalPlayedSeconds", playedSeconds.coerceAtLeast(0.0))
                },
            )
            if (batchId.isNotEmpty()) put("batchId", batchId)
            if (eventType == "radioStarted") put("from", "radio-mobile-user-onyourwave")
        }
        return try {
            postJson(cfg, "/rotor/session/${enc(sessionId)}/feedback", body)
            true
        } catch (_: Exception) {
            false
        }
    }

    private data class RotorSequence(val tracks: List<Track>, val queue: List<String>, val adsOnly: Boolean)

    private fun rotorSequence(data: JsonObject): RotorSequence {
        val tracks = ArrayList<Track>()
        val queue = ArrayList<String>()
        val seen = HashSet<String>()
        var ads = 0
        var nonAds = 0
        for (item in data.objList("sequence")) {
            if (item.str("type") != "track") continue
            val raw = item.objOrNull("track") ?: continue
            if (raw.str("title") == "Промокод Upgrade") {
                ads++
                continue
            }
            nonAds++
            val mapped = mapTrack(raw) ?: continue
            val albumId = raw.objList("albums").firstOrNull()?.str("id").orEmpty()
            val queueId = if (albumId.isNotEmpty()) "${mapped.providerId}:$albumId" else mapped.providerId
            if (seen.add(mapped.id)) {
                tracks.add(mapped)
                queue.add(queueId)
            }
        }
        return RotorSequence(tracks, queue, ads > 0 && nonAds == 0)
    }

    fun rotorSessionNew(cfg: YandexCfg, seeds: List<String>): YandexWaveSession {
        val body = buildJsonObject {
            put("seeds", JsonArray(seeds.map { JsonPrimitive(it) }))
            put("includeTracksInResponse", true)
            put("includeWaveModel", false)
        }
        val data = try {
            postJson(cfg, "/rotor/session/new", body).obj()
        } catch (e: ApiException) {
            throw ApiException(friendlyError(e.raw))
        } ?: throw ApiException("Яндекс Rotor вернул пустой ответ.")
        val sessionId = data.str("radioSessionId")
        if (sessionId.isEmpty()) throw ApiException("Яндекс Rotor не создал сессию «Моей волны».")
        val accepted = data.objList("acceptedSeeds").map { "${it.str("type")}:${it.str("tag")}" }
            .filter { !it.startsWith(":") }
            .ifEmpty { seeds }
        val seq = rotorSequence(data)
        if (seq.tracks.isEmpty()) {
            throw ApiException(
                if (seq.adsOnly) "Rotor вернул только «Промокод Upgrade». Похоже, рекомендации временно недоступны."
                else "Яндекс Rotor пока не вернул рекомендации. Попробуйте обновить волну.",
            )
        }
        return YandexWaveSession(
            radioSessionId = sessionId,
            batchId = data.str("batchId"),
            seeds = accepted,
            queue = seq.queue,
            tracks = seq.tracks,
            terminated = data.bool("terminated") ?: false,
        )
    }

    fun rotorSessionTracks(cfg: YandexCfg, session: YandexWaveSession): YandexWaveBatch {
        val body = buildJsonObject {
            put("queue", JsonArray(session.queue.map { JsonPrimitive(it) }))
        }
        val data = try {
            postJson(cfg, "/rotor/session/${enc(session.radioSessionId)}/tracks", body).obj()
        } catch (e: ApiException) {
            throw ApiException(friendlyError(e.raw))
        } ?: throw ApiException("Яндекс Rotor вернул пустой ответ.")
        val seq = rotorSequence(data)
        return YandexWaveBatch(
            batchId = data.str("batchId"),
            tracks = seq.tracks,
            queue = seq.queue,
            terminated = data.bool("terminated") ?: false,
            unknownSession = data.bool("unknownSession") ?: false,
            adsOnly = seq.adsOnly,
        )
    }
}
