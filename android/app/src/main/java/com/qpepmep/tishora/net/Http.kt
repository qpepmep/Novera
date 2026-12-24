package com.qpepmep.tishora.net

import com.qpepmep.tishora.data.AppJson
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.longOrNull
import okhttp3.FormBody
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException
import java.net.URLDecoder
import java.net.URLEncoder
import java.util.concurrent.TimeUnit

const val USER_AGENT =
    "Mozilla/5.0 (Linux; Android 15; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) " +
        "Chrome/131.0.0.0 Mobile Safari/537.36 Tishora/3.0.0"

/** Ошибка сети/API в том же формате, что и в Rust-версии: «Нет связи: …» или «HTTP 401: …». */
class ApiException(val raw: String, override val message: String = raw) : Exception(message)

data class HttpResult(val code: Int, val body: String) {
    val ok: Boolean get() = code in 200..299

    fun requireOk(): String {
        if (!ok) throw ApiException(statusErr(code, body))
        return body
    }
}

fun statusErr(code: Int, body: String): String {
    val detail = body.trim().take(180)
    return if (detail.isEmpty()) "HTTP $code" else "HTTP $code: $detail"
}

object Http {
    val client: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .writeTimeout(20, TimeUnit.SECONDS)
        .callTimeout(90, TimeUnit.SECONDS)
        .retryOnConnectionFailure(true)
        .build()

    private val jsonType = "application/json; charset=utf-8".toMediaType()

    private fun execute(request: Request): HttpResult {
        try {
            client.newCall(request).execute().use { response ->
                return HttpResult(response.code, response.body?.string().orEmpty())
            }
        } catch (e: IOException) {
            throw ApiException("Нет связи: ${e.message ?: e.javaClass.simpleName}")
        }
    }

    fun get(url: String, headers: Map<String, String> = emptyMap()): HttpResult {
        val builder = Request.Builder().url(url).header("User-Agent", USER_AGENT)
        for ((k, v) in headers) builder.header(k, v)
        return execute(builder.build())
    }

    fun postForm(
        url: String,
        form: List<Pair<String, String>>,
        headers: Map<String, String> = emptyMap(),
    ): HttpResult {
        val bodyBuilder = FormBody.Builder()
        for ((k, v) in form) bodyBuilder.add(k, v)
        val builder = Request.Builder()
            .url(url)
            .header("User-Agent", USER_AGENT)
            .post(bodyBuilder.build())
        for ((k, v) in headers) builder.header(k, v)
        return execute(builder.build())
    }

    fun postJson(
        url: String,
        json: String,
        headers: Map<String, String> = emptyMap(),
    ): HttpResult {
        val builder = Request.Builder()
            .url(url)
            .header("User-Agent", USER_AGENT)
            .post(json.toRequestBody(jsonType))
        for ((k, v) in headers) builder.header(k, v)
        return execute(builder.build())
    }
}

private val NetJson = Json {
    ignoreUnknownKeys = true
    isLenient = true
}

fun parseJson(text: String): JsonElement = try {
    NetJson.parseToJsonElement(text)
} catch (e: Exception) {
    throw ApiException("Некорректный ответ сервера: ${e.message}")
}

fun getJson(url: String, headers: Map<String, String> = emptyMap()): JsonElement {
    val result = Http.get(url, headers)
    if (!result.ok) throw ApiException(statusErr(result.code, result.body))
    return parseJson(result.body)
}

fun enc(value: String): String = URLEncoder.encode(value, "UTF-8").replace("+", "%20")

fun dec(value: String): String = try {
    URLDecoder.decode(value, "UTF-8")
} catch (_: Exception) {
    value
}

fun parseQuery(query: String): Map<String, String> {
    val out = LinkedHashMap<String, String>()
    for (pair in query.split('&')) {
        if (pair.isEmpty()) continue
        val idx = pair.indexOf('=')
        val key = if (idx >= 0) pair.substring(0, idx) else pair
        val value = if (idx >= 0) pair.substring(idx + 1) else ""
        out[dec(key)] = dec(value)
    }
    return out
}

// ------------------------------------------------------------------ JSON-аксессоры

fun JsonElement?.obj(): JsonObject? = this as? JsonObject
fun JsonElement?.arr(): JsonArray? = this as? JsonArray

fun JsonObject.objOrNull(key: String): JsonObject? = this[key] as? JsonObject
fun JsonObject.arrOrNull(key: String): JsonArray? = this[key] as? JsonArray

fun JsonObject.objList(key: String): List<JsonObject> =
    arrOrNull(key)?.mapNotNull { it as? JsonObject } ?: emptyList()

/** Строковое значение поля: строки — как есть, числа и булевы — их текстом, null/объекты — пусто. */
fun JsonObject.str(key: String): String {
    val e = this[key] ?: return ""
    if (e is JsonNull) return ""
    return if (e is JsonPrimitive) e.content else ""
}

fun JsonObject.strOrNull(key: String): String? {
    val e = this[key] ?: return null
    if (e is JsonNull) return null
    return (e as? JsonPrimitive)?.contentOrNull
}

fun JsonObject.long(key: String): Long? {
    val p = this[key] as? JsonPrimitive ?: return null
    if (p is JsonNull) return null
    return p.longOrNull ?: p.contentOrNull?.toLongOrNull()
}

fun JsonObject.double(key: String): Double? {
    val p = this[key] as? JsonPrimitive ?: return null
    if (p is JsonNull) return null
    return p.doubleOrNull ?: p.contentOrNull?.toDoubleOrNull()
}

fun JsonObject.bool(key: String): Boolean? {
    val p = this[key] as? JsonPrimitive ?: return null
    if (p is JsonNull) return null
    return p.booleanOrNull ?: p.contentOrNull?.toBooleanStrictOrNull()
}

/** Безопасно достаёт вложенный объект по цепочке ключей. */
fun JsonElement?.path(vararg keys: String): JsonObject? {
    var cur: JsonElement? = this
    for (key in keys) {
        cur = (cur as? JsonObject)?.get(key) ?: return null
    }
    return cur as? JsonObject
}

fun JsonElement?.pathValue(vararg keys: String): JsonElement? {
    var cur: JsonElement? = this
    for (key in keys) {
        cur = (cur as? JsonObject)?.get(key) ?: return null
    }
    return cur
}

fun JsonObject.toJsonString(): String = AppJson.encodeToString(JsonElement.serializer(), this)
fun JsonElement.toJsonString(): String = AppJson.encodeToString(JsonElement.serializer(), this)
