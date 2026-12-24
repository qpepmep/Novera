package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.CatalogSearch
import com.qpepmep.tishora.data.Imported
import com.qpepmep.tishora.data.Playlist
import com.qpepmep.tishora.data.SearchEntity
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.UserInfo
import com.qpepmep.tishora.data.VkCfg
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import java.util.Locale

/** VK Музыка: OAuth-токен, каталог/аудиозаписи, плейлисты, поиск и получение потока. */
object VkApi {
    const val MOBILE_CLIENT_ID = "6767438"
    const val AUTH_URL =
        "https://oauth.vk.ru/authorize?client_id=6767438&scope=audio%2Coffline&redirect_uri=https%3A%2F%2Foauth.vk.ru%2Fblank.html&display=page&response_type=token&revoke=1"

    fun parseToken(input: String): String {
        var text = input.trim()
        if (text.isEmpty()) return text
        val pos = text.indexOf("access_token=")
        if (pos >= 0) {
            val tail = text.substring(pos + "access_token=".length)
            var end = tail.length
            for (i in tail.indices) {
                val c = tail[i]
                if (c == '&' || c == '#' || c.isWhitespace()) {
                    end = i
                    break
                }
            }
            text = dec(tail.substring(0, end))
        } else if (text.contains("oauth.vk.") || text.startsWith("#") || text.startsWith("?")) {
            return ""
        }
        if (text.lowercase(Locale.ROOT).startsWith("bearer ")) text = text.substring(7).trim()
        return text
    }

    private fun api(token: String, method: String, params: List<Pair<String, String>>): JsonElement {
        if (token.isEmpty()) throw ApiException("Укажите токен доступа VK")
        val modern = token.startsWith("vk1.")
        val ver = if (method.startsWith("catalog.")) "5.282" else "5.131"
        val qs = ArrayList<String>()
        fun add(k: String, v: String) {
            if (v.isNotEmpty()) qs.add("${enc(k)}=${enc(v)}")
        }
        add("v", ver)
        add("access_token", token)
        add("lang", "ru")
        if (modern) add("client_id", MOBILE_CLIENT_ID)
        for ((k, v) in params) add(k, v)
        val url = "https://api.vk.ru/method/$method?${qs.joinToString("&")}"
        val result = try {
            Http.get(url)
        } catch (_: ApiException) {
            throw ApiException("Не удалось связаться с VK API. Проверьте подключение к интернету и повторите попытку.")
        }
        val data = try {
            parseJson(result.body)
        } catch (_: Exception) {
            if (!result.ok) throw ApiException(statusErr(result.code, result.body))
            throw ApiException("Некорректный ответ VK")
        }
        val obj = data as? JsonObject
        val err = obj?.objOrNull("error")
        if (err != null) {
            val code = err.long("error_code") ?: 0L
            val msg = when (code) {
                5L -> "Токен VK не подошёл или истёк. Получите новый токен и вставьте его в карточку VK Музыки."
                15L -> "VK запретил доступ к аудио (Access denied). Нужен токен с доступом к VK Музыке — получите новый токен."
                6L -> "Слишком много запросов к VK. Подождите минуту и повторите."
                14L -> "VK запросил проверку капчей — повторите позже."
                else -> {
                    val m = err.str("error_msg")
                    "VK API: ${if (m.isEmpty()) "ошибка $code" else m}"
                }
            }
            throw ApiException(msg)
        }
        if (!result.ok) throw ApiException(statusErr(result.code, result.body))
        return obj?.get("response") ?: data
    }

    private fun vkPhoto(thumb: JsonElement?): String? {
        if (thumb == null) return null
        if (thumb is JsonPrimitive) {
            val s = thumb.contentOrNull ?: return null
            return if (s.startsWith("http")) s else null
        }
        if (thumb is JsonObject) {
            for ((_, v) in thumb) {
                val s = (v as? JsonPrimitive)?.contentOrNull ?: continue
                if (s.startsWith("http")) return s
            }
        }
        return null
    }

    private fun vkUsable(url: String): Boolean = url.startsWith("http") && !url.contains("audio_api_unavailable")

    private fun genreValue(element: JsonElement?): String? = when (element) {
        is JsonPrimitive -> element.contentOrNull?.trim()?.takeIf { it.isNotEmpty() }
        is JsonArray -> element.filterIsInstance<JsonPrimitive>().mapNotNull { it.contentOrNull?.trim() }
            .firstOrNull { it.isNotEmpty() }
        else -> null
    }

    private fun vkGenre(raw: JsonObject): String? {
        val id = raw.long("genre_id") ?: raw.long("genreId") ?: return null
        return when (id) {
            1L -> "rock"
            2L -> "pop"
            3L -> "rap"
            5L -> "electronic"
            9L -> "jazz"
            16L -> "classical"
            17L -> "indie"
            else -> null
        }
    }

    fun mapTrack(raw: JsonObject?): Track? {
        if (raw == null) return null
        val audioId = raw.long("id") ?: return null
        val ownerId = raw.long("owner_id") ?: raw.long("ownerId") ?: return null
        val url = raw.str("url").ifEmpty { raw.str("fileUrl") }
        val playable = vkUsable(url)
        var artist = raw.str("artist")
        if (artist.isEmpty()) {
            artist = raw.objList("main_artists").mapNotNull { it.strOrNull("name") }
                .filter { it.isNotEmpty() }.joinToString(", ")
        }
        if (artist.isEmpty()) artist = "VK Музыка"
        val album = raw.objOrNull("album")
        val cover = vkPhoto(raw["thumb"]) ?: vkPhoto(album?.get("thumb")) ?: ""
        val fullId = "${ownerId}_${audioId}"
        val accessKey = raw.str("access_key").ifEmpty { album?.str("access_key").orEmpty() }
        return Track(
            id = "vk:$fullId",
            provider = "vk",
            providerId = fullId,
            ownerId = ownerId,
            audioId = audioId,
            accessKey = accessKey,
            title = raw.str("title").ifEmpty { "Без названия" },
            artist = artist,
            album = album?.str("title").orEmpty(),
            cover = cover,
            duration = raw.double("duration") ?: 0.0,
            src = if (playable) url else null,
            externalUrl = "https://vk.com/audio?z=audio_$fullId",
            genre = genreValue(raw["genre"]) ?: genreValue(album?.get("genre")) ?: vkGenre(raw),
            playable = playable,
        )
    }

    private fun mapPlaylist(raw: JsonObject): Playlist? {
        val plId = raw.long("id") ?: return null
        val ownerId = raw.long("owner_id") ?: raw.long("ownerId") ?: return null
        val key = "${ownerId}_$plId"
        val orig = raw.objOrNull("original") ?: JsonObject(emptyMap())
        val cover = vkPhoto(raw["photo"]) ?: vkPhoto(raw.arrOrNull("thumbs")?.firstOrNull())
        val accessKey = raw.str("access_key").ifEmpty { orig.str("access_key") }
        return Playlist(
            id = "vk:pl:$key",
            provider = "vk",
            title = raw.str("title").ifEmpty { "Плейлист" },
            description = raw.str("description"),
            trackIds = emptyList(),
            cover = cover,
            externalUrl = "https://vk.com/music/playlist/$key",
            plId = plId,
            plOwner = ownerId,
            accessKey = accessKey,
            count = raw.long("count"),
        )
    }

    private fun pickItems(data: JsonElement?): List<JsonObject> {
        if (data is JsonArray) return data.filterIsInstance<JsonObject>()
        if (data is JsonObject) {
            for (key in listOf("items", "audios")) {
                val arr = data.arrOrNull(key) ?: continue
                return arr.filterIsInstance<JsonObject>()
            }
        }
        return emptyList()
    }

    private fun pickPlaylists(data: JsonElement?): List<JsonObject> {
        if (data is JsonArray) return data.filterIsInstance<JsonObject>()
        if (data is JsonObject) {
            for (key in listOf("items", "playlists")) {
                val arr = data.arrOrNull(key) ?: continue
                return arr.filterIsInstance<JsonObject>()
            }
        }
        return emptyList()
    }

    fun sync(cfg: VkCfg): Imported {
        val token = parseToken(cfg.token)
        if (token.isEmpty()) throw ApiException("Укажите токен доступа VK")
        val modern = token.startsWith("vk1.")
        val data = api(token, "users.get", listOf("fields" to "photo_100"))
        val u: JsonObject? = when (data) {
            is JsonArray -> data.firstOrNull() as? JsonObject
            else -> pickItems(data).firstOrNull()
        }
        val uid = u?.long("id") ?: u?.long("uid") ?: 0L
        val fullName = "${u?.str("first_name").orEmpty()} ${u?.str("last_name").orEmpty()}".trim()
        val user = UserInfo(
            name = fullName.ifEmpty { "Аккаунт VK" },
            id = if (uid != 0L) uid.toString() else "",
            avatar = u?.str("photo_100").orEmpty(),
        )
        val tracks = ArrayList<Track>()
        val vkLikedIds = ArrayList<String>()
        val playlistsMap = LinkedHashMap<String, Playlist>()
        val order = ArrayList<String>()
        val seen = HashSet<String>()

        fun addPlaylist(raw: JsonObject) {
            val pl = mapPlaylist(raw) ?: return
            if (!playlistsMap.containsKey(pl.id)) {
                order.add(pl.id)
                playlistsMap[pl.id] = pl
            }
        }

        var gotCatalog = false
        if (modern) {
            try {
                val home = api(token, "catalog.getAudio", listOf("need_blocks" to "1")) as? JsonObject
                if (home != null) {
                    gotCatalog = true
                    for (raw in home.objList("audios")) mapTrack(raw)?.let { t -> if (seen.add(t.id)) tracks.add(t) }
                    for (raw in home.objList("playlists")) addPlaylist(raw)
                    val cat = home.objOrNull("catalog") ?: JsonObject(emptyMap())
                    val defId = cat.str("default_section")
                    val sections = cat.objList("sections").filter { it.str("id").isNotEmpty() }.take(8)
                        .sortedBy { if (it.str("id") == defId) 0 else 1 }
                    for (sec in sections) {
                        val sid = sec.str("id")
                        val pages = if (sid == defId) 3 else 1
                        var startFrom = ""
                        var page = 0
                        while (page < pages) {
                            val params = ArrayList<Pair<String, String>>()
                            params.add("section_id" to sid)
                            if (startFrom.isNotEmpty()) params.add("start_from" to startFrom)
                            val part = try {
                                api(token, "catalog.getSection", params) as? JsonObject
                            } catch (_: ApiException) {
                                null
                            } ?: break
                            for (raw in part.objList("audios")) mapTrack(raw)?.let { t -> if (seen.add(t.id)) tracks.add(t) }
                            for (raw in part.objList("playlists")) addPlaylist(raw)
                            val next = part.objOrNull("section")?.str("next_from").orEmpty()
                            if (next.isEmpty() || next == startFrom) break
                            startFrom = next
                            page++
                        }
                    }
                }
            } catch (_: ApiException) {
            }
        }

        var failed: String? = null
        for (page in 0 until 10) {
            val params = ArrayList<Pair<String, String>>()
            params.add("count" to "100")
            params.add("offset" to (page * 100).toString())
            if (uid != 0L) params.add("owner_id" to uid.toString())
            val mine = try {
                api(token, "audio.get", params)
            } catch (e: ApiException) {
                failed = e.raw
                break
            }
            val items = pickItems(mine)
            for (raw in items) {
                val t = mapTrack(raw) ?: continue
                vkLikedIds.add(t.id)
                if (seen.add(t.id)) tracks.add(t)
            }
            if (items.size < 100) break
        }
        if (tracks.isEmpty() && !gotCatalog) failed?.let { throw ApiException(it) }

        if (vkLikedIds.isNotEmpty()) {
            playlistsMap["vk:pl:liked"] = Playlist(
                id = "vk:pl:liked",
                provider = "vk",
                title = "Понравилось",
                description = "Аудиозаписи из вашей коллекции VK",
                trackIds = vkLikedIds.toList(),
                externalUrl = "https://vk.com/audios",
                count = vkLikedIds.size.toLong(),
            )
            order.remove("vk:pl:liked")
            order.add(0, "vk:pl:liked")
        }

        for (page in 0 until 10) {
            val params = ArrayList<Pair<String, String>>()
            params.add("count" to "50")
            params.add("offset" to (page * 50).toString())
            if (uid != 0L) params.add("owner_id" to uid.toString())
            val pls = try {
                api(token, "audio.getPlaylists", params)
            } catch (_: ApiException) {
                break
            }
            val items = pickPlaylists(pls)
            for (raw in items) addPlaylist(raw)
            if (items.size < 50) break
        }

        for (key in order.toList()) {
            val pl = playlistsMap[key] ?: continue
            if (pl.id == "vk:pl:liked") continue
            val pid = pl.plId ?: 0L
            val powner = pl.plOwner ?: 0L
            val akey = pl.accessKey.orEmpty()
            val raws = ArrayList<JsonObject>()
            if (modern) {
                for (page in 0 until 10) {
                    val params = ArrayList<Pair<String, String>>()
                    params.add("id" to pid.toString())
                    params.add("owner_id" to powner.toString())
                    params.add("audio_count" to "100")
                    params.add("audio_offset" to (page * 100).toString())
                    params.add("need_playlist" to "0")
                    params.add("need_owner" to "0")
                    if (akey.isNotEmpty()) params.add("access_key" to akey)
                    val d = try {
                        api(token, "execute.getPlaylist", params)
                    } catch (_: ApiException) {
                        break
                    }
                    val part = pickItems(d)
                    raws.addAll(part)
                    if (part.size < 100) break
                }
            }
            if (raws.isEmpty()) {
                for (page in 0 until 10) {
                    val params = ArrayList<Pair<String, String>>()
                    params.add("owner_id" to powner.toString())
                    params.add("album_id" to pid.toString())
                    params.add("count" to "100")
                    params.add("offset" to (page * 100).toString())
                    if (akey.isNotEmpty()) params.add("access_key" to akey)
                    val d = try {
                        api(token, "audio.get", params)
                    } catch (_: ApiException) {
                        break
                    }
                    val part = pickItems(d)
                    raws.addAll(part)
                    if (part.size < 100) break
                }
            }
            val ids = ArrayList<String>()
            for (raw in raws) {
                val t = mapTrack(raw) ?: continue
                ids.add(t.id)
                if (seen.add(t.id)) tracks.add(t)
            }
            if (ids.isNotEmpty()) playlistsMap[key] = pl.copy(trackIds = ids)
        }

        val playlists = order.mapNotNull { playlistsMap[it] }
            .filter { it.trackIds.isNotEmpty() || (it.count ?: 0L) == 0L }
        return Imported(user = user, tracks = tracks, playlists = playlists)
    }

    fun search(cfg: VkCfg, q: String): List<Track> {
        val token = parseToken(cfg.token)
        val params = listOf(
            "q" to q,
            "count" to "30",
            "offset" to "0",
            "sort" to "0",
            "autocomplete" to "1",
        )
        val data = api(token, "audio.search", params)
        return pickItems(data).mapNotNull { mapTrack(it) }
    }

    fun catalogSearch(cfg: VkCfg, q: String): CatalogSearch {
        val token = parseToken(cfg.token)
        val outTracks = ArrayList<Track>()
        val outArtists = ArrayList<SearchEntity>()
        val outAlbums = ArrayList<SearchEntity>()
        val outPlaylists = ArrayList<SearchEntity>()
        val catalog = try {
            api(
                token,
                "catalog.search",
                listOf("query" to q, "q" to q, "count" to "30"),
            ) as? JsonObject
        } catch (_: ApiException) {
            null
        }
        if (catalog != null) {
            for (raw in catalog.objList("items")) {
                val kind = raw.str("type")
                val obj = raw.objOrNull("item") ?: raw.objOrNull("object") ?: raw
                when (kind) {
                    "audio", "track" -> mapTrack(obj)?.let { outTracks.add(it) }
                    "artist" -> outArtists.add(
                        SearchEntity(
                            title = obj.str("name"),
                            subtitle = "Исполнитель",
                            cover = vkPhoto(obj["photo"]).orEmpty(),
                            url = obj.str("url"),
                            provider = "vk",
                        ),
                    )
                    "album" -> outAlbums.add(
                        SearchEntity(
                            title = obj.str("title"),
                            subtitle = obj.str("artist"),
                            cover = vkPhoto(obj["thumb"]).orEmpty(),
                            url = obj.str("url"),
                            provider = "vk",
                        ),
                    )
                    "playlist" -> mapPlaylist(obj)?.let { pl ->
                        outPlaylists.add(
                            SearchEntity(pl.title, pl.description, pl.cover.orEmpty(), pl.externalUrl.orEmpty(), "vk"),
                        )
                    }
                }
            }
        }
        if (outTracks.isEmpty() && outArtists.isEmpty() && outAlbums.isEmpty() && outPlaylists.isEmpty()) {
            outTracks.addAll(search(cfg, q))
        }
        return CatalogSearch(outTracks, outArtists, outAlbums, outPlaylists)
    }

    fun resolveStream(cfg: VkCfg, track: Track): String {
        val token = parseToken(cfg.token)
        var url: String? = null
        val owner = track.ownerId
        val aid = track.audioId
        if (token.isNotEmpty() && owner != null && aid != null) {
            try {
                val data = api(token, "audio.getById", listOf("audios" to "${owner}_$aid"))
                val raw = pickItems(data).firstOrNull()
                if (raw != null) {
                    val cand = raw.str("url").ifEmpty { raw.str("fileUrl") }
                    if (vkUsable(cand)) url = cand
                }
            } catch (_: ApiException) {
            }
        }
        if (url == null) {
            val src = track.src
            if (src != null && vkUsable(src)) url = src
        }
        return url ?: throw ApiException("VK не отдал ссылку на этот трек. Возможно, он доступен только в приложении VK Музыка.")
    }
}
