package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.CatalogSearch
import com.qpepmep.tishora.data.Imported
import com.qpepmep.tishora.data.Playlist
import com.qpepmep.tishora.data.SearchEntity
import com.qpepmep.tishora.data.Track
import com.qpepmep.tishora.data.UserInfo
import com.qpepmep.tishora.data.VkCfg
import com.qpepmep.tishora.data.filterGenre
import com.qpepmep.tishora.data.waveGenre
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.put
import kotlinx.coroutines.CancellationException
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

    private fun vkGenreId(raw: JsonObject): Long? = raw.long("genre_id") ?: raw.long("genreId")

    /**
     * Классическая таксономия VK API (audio.get, audio.search, audio.getPopular, audio.getById):
     * 1 Rock, 2 Pop, 3 Rap & Hip-Hop, 4 Easy Listening, 5 House & Dance, 7 Metal, 8 Dubstep,
     * 10 Drum & Bass, 11 Trance, 13 Ethnic, 14 Acoustic & Vocal, 16 Classical, 17 Indie Pop,
     * 21 Alternative, 22 Electropop & Disco, 1001 Jazz & Blues.
     */
    internal fun legacyVkGenre(id: Long?): String? = when (id) {
        1L, 7L, 21L -> "rock"
        2L, 4L, 22L -> "pop"
        3L -> "rap"
        5L, 8L, 10L, 11L -> "electronic"
        13L, 14L -> "indie"
        16L -> "classical"
        17L -> "indie"
        1001L -> "jazz"
        else -> null
    }

    /**
     * Новая таксономия VK Музыки, которую отдают треки VK Микса и плейлисты каталога
     * (id отличается от классической: 10 — хип-хоп, 17 — рэп, 53 — электронная и т.д.).
     */
    internal fun mixVkGenre(id: Long?): String? = when (id) {
        1L -> "pop"        // Поп
        2L -> "rock"       // Рок
        6L -> "electronic" // Танцевальная
        10L -> "rap"       // Хип-хоп
        17L -> "rap"       // Рэп
        21L -> "rock"      // Альтернатива
        36L -> "electronic" // Хаус
        41L -> "rock"      // Альтернативный рок
        44L -> "rock"      // Панк
        53L -> "electronic" // Электронная
        138L -> "indie"    // Инди
        151L -> "rock"     // Пост-хардкор
        154L -> "rock"     // Поп-рок
        else -> null
    }

    fun mapTrack(raw: JsonObject?, mixGenre: Boolean = false): Track? {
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
            genre = genreValue(raw["genre"])
                ?: genreValue(album?.get("genre"))
                ?: (if (mixGenre) mixVkGenre(vkGenreId(raw)) else legacyVkGenre(vkGenreId(raw))),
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

    // ------------------------------------------------------------------ VK Микс

    data class VkMixOption(
        val id: String = "",
        val title: String = "",
        val selected: Boolean = false,
    )

    data class VkMixCategory(
        val id: String = "",
        val title: String = "",
        val options: List<VkMixOption> = emptyList(),
    )

    /** Выбранные по умолчанию опции из настроек VK Микса (категория → id опций). */
    fun vkMixSelectedOptions(categories: List<VkMixCategory>): Map<String, List<String>> {
        val out = LinkedHashMap<String, List<String>>()
        for (category in categories) {
            val selected = category.options.filter { it.selected }.map { it.id }
            if (selected.isNotEmpty()) out[category.id] = selected
        }
        return out
    }

    private fun vkError(code: Long, message: String): String = when (code) {
        5L -> "Токен VK не подошёл или истёк. Получите новый токен и вставьте его в карточку VK Музыки."
        6L -> "Слишком много запросов к VK. Подождите минуту и повторите."
        15L -> "VK отказал в доступе к VK Миксу для этого токена."
        else -> "VK API: ${if (message.isEmpty()) "ошибка $code" else message}"
    }

    /** POST-запрос к VK API: методы VK Микса работают через form POST с версией 5.207 (как в desktop-версии). */
    private fun vkApiPost(token: String, method: String, params: List<Pair<String, String>>): JsonElement {
        if (token.isEmpty()) throw ApiException("Укажите токен доступа VK")
        val form = ArrayList<Pair<String, String>>()
        form.add("v" to "5.207")
        form.add("access_token" to token)
        form.add("lang" to "ru")
        form.addAll(params)
        val result = try {
            Http.postForm("https://api.vk.ru/method/$method", form)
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
            throw ApiException(vkError(err.long("error_code") ?: 0L, err.str("error_msg")))
        }
        if (!result.ok) throw ApiException(statusErr(result.code, result.body))
        return obj?.get("response") ?: data
    }

    /** Разбор ответа audio.getStreamMixSettings: categories из response.settings.mix_categories. */
    internal fun parseVkMixSettings(response: JsonElement): List<VkMixCategory> {
        val raw = response.pathValue("settings", "mix_categories") as? JsonArray ?: return emptyList()
        val out = ArrayList<VkMixCategory>()
        for (el in raw) {
            val cat = el as? JsonObject ?: continue
            val id = cat.str("id")
            if (id.isEmpty()) continue
            val options = cat.objList("options").mapNotNull { opt ->
                val optionId = opt.str("id")
                if (optionId.isEmpty()) null
                else VkMixOption(id = optionId, title = opt.str("title"), selected = opt.bool("selected") ?: false)
            }
            out.add(VkMixCategory(id = id, title = cat.str("title"), options = options))
        }
        return out
    }

    fun vkMixSettings(cfg: VkCfg, deviceId: String, mixId: String = "common"): List<VkMixCategory> {
        val token = parseToken(cfg.token)
        val response = vkApiPost(
            token,
            "audio.getStreamMixSettings",
            listOf("mix_id" to mixId, "device_id" to deviceId),
        )
        return parseVkMixSettings(response)
    }

    /**
     * Одна порция VK Микса (append=false — начало потока, append=true — продолжение).
     * VK отдаёт по несколько треков за вызов; жанр берётся из новой таксономии VK Микса.
     */
    fun vkMixBatch(
        cfg: VkCfg,
        mixId: String,
        deviceId: String,
        append: Boolean,
        options: Map<String, List<String>>,
    ): List<Track> {
        val token = parseToken(cfg.token)
        val optionsJson = if (options.isEmpty()) "" else buildJsonObject {
            for ((k, v) in options) {
                if (v.isNotEmpty()) put(k, JsonArray(v.map { JsonPrimitive(it) }))
            }
        }.toString()
        val params = ArrayList<Pair<String, String>>()
        params.add("mix_id" to mixId)
        params.add("append" to if (append) "1" else "0")
        params.add("count" to "50")
        params.add("device_id" to deviceId)
        if (optionsJson.isNotEmpty()) params.add("options" to optionsJson)
        val response = vkApiPost(token, "audio.getStreamMixAudios", params)
        return pickItems(response).mapNotNull { mapTrack(it, mixGenre = true) }
    }

    /** Жанры, которые реально встречаются в потоке ВК Микса (новая таксономия). */
    internal fun mixSupportsGenre(genreId: String): Boolean = genreId in setOf(
        "pop", "rock", "rap", "electronics", "indie",
    )

    /**
     * Треки VK Микса с фильтром по жанру. VK отдаёт поток порциями: если выбранный жанр
     * не встретился, запрашиваем следующую порцию (append=1), не сбрасывая поток.
     */
    fun vkMixTracks(
        cfg: VkCfg,
        mixId: String,
        deviceId: String,
        append: Boolean,
        options: Map<String, List<String>>,
        genreId: String,
    ): List<Track> {
        val wanted = genreId.takeIf { it.isNotEmpty() && it != "any" }
        if (wanted != null && !mixSupportsGenre(wanted)) {
            throw ApiException(
                "В потоке ВК Микса нет жанра «${waveGenre(wanted).label}» — для него используется чарт VK.",
            )
        }
        var useAppend = append
        for (attempt in 0 until 6) {
            val tracks = vkMixBatch(cfg, mixId, deviceId, useAppend, options)
            if (tracks.isEmpty()) return emptyList()
            if (wanted == null) return tracks
            val filtered = filterGenre(tracks, wanted)
            if (filtered.isNotEmpty()) return filtered
            useAppend = true
        }
        throw ApiException(
            "Не нашёл треки жанра «${waveGenre(genreId).label}» в нескольких партиях ВК Микса. Выберите другой жанр.",
        )
    }

    /** ID жанра для audio.getPopular (классическая таксономия VK API). */
    internal fun vkPopularGenreId(genreId: String): Long? = when (genreId) {
        "pop" -> 2L
        "rock" -> 1L
        "rap" -> 3L
        "electronics" -> 5L
        "jazz" -> 1001L
        "classical" -> 16L
        "indie" -> 17L
        else -> null
    }

    /**
     * Жанровая подборка VK (audio.getPopular): надёжно работает для всех жанров приложения,
     * в отличие от genre_id VK Микса, где джаза, классики и т.п. может не быть вовсе.
     * Жанр проставляется явно: VK часто помечает треки чарта как «Other» (18).
     */
    fun vkGenreChart(
        cfg: VkCfg,
        genreId: String,
        pages: Int = 2,
        count: Int = 50,
        offset: Int = 0,
    ): List<Track> {
        val genre = vkPopularGenreId(genreId) ?: return emptyList()
        val token = parseToken(cfg.token)
        val label = waveGenre(genreId).label
        val out = LinkedHashMap<String, Track>()
        val pageCount = pages.coerceIn(1, 3)
        val start = offset.coerceAtLeast(0)
        for (page in 0 until pageCount) {
            val data = try {
                api(
                    token,
                    "audio.getPopular",
                    listOf(
                        "genre_id" to genre.toString(),
                        "count" to count.toString(),
                        "offset" to (start + page * count).toString(),
                        "foreign" to "0",
                    ),
                )
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                // Первая страница обязательна; если следующие не отдались (лимит/сеть),
                // возвращаем то, что уже успели получить.
                if (page == 0) throw e
                break
            }
            val items = if (data is JsonArray) data.filterIsInstance<JsonObject>() else pickItems(data)
            if (items.isEmpty()) break
            for (raw in items) {
                val mapped = mapTrack(raw) ?: continue
                if (out.containsKey(mapped.id)) continue
                out[mapped.id] = mapped.copy(genre = label)
            }
        }
        return out.values.toList()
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
