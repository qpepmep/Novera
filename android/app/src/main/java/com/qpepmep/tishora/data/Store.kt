package com.qpepmep.tishora.data

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.serialization.encodeToString
import java.io.File
import java.security.SecureRandom

/** Локальное хранилище Tishora: один JSON-файл в приватной папке приложения. */
class TishoraRepository(private val context: Context) {
    private val file = File(context.filesDir, "tishora.json")
    private val lock = Any()
    private val _store: MutableStateFlow<Store>
    val store: StateFlow<Store>

    init {
        // Важно: load() не должен обращаться к _store, пока он ещё не создан.
        val (initial, needsSave) = load()
        _store = MutableStateFlow(initial)
        store = _store.asStateFlow()
        if (needsSave) save(initial)
    }

    val localAudioDir: File
        get() = File(context.filesDir, "local_audio").also { it.mkdirs() }

    private fun load(): Pair<Store, Boolean> {
        val loaded = try {
            if (file.exists()) AppJson.decodeFromString(Store.serializer(), file.readText()) else null
        } catch (_: Exception) {
            try {
                file.copyTo(File(context.filesDir, "tishora.broken.json"), overwrite = true)
            } catch (_: Exception) {
            }
            null
        }
        val base = loaded ?: Store()
        val fixed = base.let {
            var s = it
            if (s.yandexDeviceId.isBlank()) s = s.copy(yandexDeviceId = "tishora-android-${randomHex(12)}")
            // Миграция старого общего жанра волны в отдельные жанры Яндекса и VK.
            val st0 = s.state
            if (st0.waveGenre.isNotBlank() && st0.waveGenre != "any" &&
                st0.waveYandexGenre == "any" && st0.waveVkGenre == "any"
            ) {
                s = s.copy(
                    state = st0.copy(waveYandexGenre = st0.waveGenre, waveVkGenre = st0.waveGenre),
                )
            }
            val st1 = s.state
            if (st1.theme.isBlank()) s = s.copy(state = st1.copy(theme = "aurora"))
            if (st1.waveProvider !in listOf("", "yandex", "vk", "spotify")) {
                s = s.copy(state = st1.copy(waveProvider = ""))
            }
            // VK Микс требует device_id из 16 hex-символов; генерируем один раз и храним.
            if (!isVkDeviceId(s.providers.vk.deviceId)) {
                s = s.copy(
                    providers = s.providers.copy(
                        vk = s.providers.vk.copy(deviceId = randomHex(8)),
                    ),
                )
            }
            s
        }
        return fixed to (loaded == null || fixed != loaded)
    }

    /** Атомарно обновляет Store и сохраняет его на диск. Все изменения идут через этот метод. */
    fun update(block: (Store) -> Store): Store = synchronized(lock) {
        val current = _store.value
        val next = block(current)
        if (next != current) {
            _store.value = next
            save(next)
        }
        next
    }

    private fun save(value: Store) {
        try {
            val tmp = File(context.filesDir, "tishora.json.tmp")
            tmp.writeText(AppJson.encodeToString(Store.serializer(), value))
            if (file.exists()) file.delete()
            if (!tmp.renameTo(file)) {
                file.writeText(AppJson.encodeToString(Store.serializer(), value))
                tmp.delete()
            }
        } catch (_: Exception) {
            // Хранилище недоступно (например, нет места) — приложение продолжает работать в памяти.
        }
    }

    companion object {
        @Volatile
        private var instance: TishoraRepository? = null

        fun get(context: Context): TishoraRepository {
            val app = context.applicationContext
            return instance ?: synchronized(this) {
                instance ?: TishoraRepository(app).also { instance = it }
            }
        }

        fun randomHex(bytes: Int): String {
            val buf = ByteArray(bytes)
            SecureRandom().nextBytes(buf)
            return buf.joinToString("") { "%02x".format(it) }
        }

        fun isVkDeviceId(id: String): Boolean =
            id.length == 16 && id.all { it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F' }
    }
}
