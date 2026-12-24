package com.qpepmep.tishora.data

import java.util.Locale
import kotlin.math.abs
import kotlin.random.Random

/** Настроения и пресеты «Моей волны» (порт rust/src/wave.rs). */
data class WavePreset(
    val id: String,
    val label: String,
    val hint: String,
    val rotorSeed: String?,
    val localMood: Mood,
    val energy: Float,
)

data class WaveOption(val id: String, val label: String, val seed: String?)

data class WaveGenreOption(val id: String, val label: String, val rotorSeed: String?)

enum class Mood(val id: String, val label: String, val hint: String) {
    Calm("calm", "Спокойное", "Мягкие и неспешные треки для тихого вечера"),
    Sad("sad", "Грустное", "Треки для тихой грусти и размышлений"),
    Happy("happy", "Весёлое", "Светлые и тёплые мелодии, которые поднимают настроение"),
    Energetic("energetic", "Бодрое", "Драйв, ритм и максимум энергии"),
    Sleep("sleep", "Для сна", "Тихие, ровные и спокойные треки для сна"),
    Drive("drive", "В дороге", "Ритмичная музыка для дороги и поездок"),
    Romantic("romantic", "Романтичное", "Нежные мелодии о любви и близости"),
    Focus("focus", "Фокус", "Фоновая музыка для работы, учёбы и концентрации"),
}

val WAVE_PRESETS: List<WavePreset> = listOf(
    WavePreset("auto", "Для вас", "Персональная волна по вашим вкусам, истории и лайкам", null, Mood.Calm, 0.60f),
    WavePreset("calm", "Спокойное", "Мягкие и неспешные треки для тихого вечера", "settingMoodEnergy:calm", Mood.Calm, 0.42f),
    WavePreset("sad", "Грустное", "Треки для тихой грусти и размышлений", "settingMoodEnergy:sad", Mood.Sad, 0.32f),
    WavePreset("fun", "Весёлое", "Светлые и тёплые мелодии, которые поднимают настроение", "settingMoodEnergy:fun", Mood.Happy, 0.82f),
    WavePreset("active", "Бодрое", "Драйв, ритм и максимум энергии", "settingMoodEnergy:active", Mood.Energetic, 1.0f),
    WavePreset("wake-up", "Просыпаюсь", "Бодрое начало дня", "activity:wake-up", Mood.Happy, 0.80f),
    WavePreset("road-trip", "В дороге", "Ритмичная музыка для дороги и поездок", "activity:road-trip", Mood.Drive, 0.85f),
    WavePreset("work-background", "Работаю", "Фоновая музыка для работы, учёбы и концентрации", "activity:work-background", Mood.Focus, 0.50f),
    WavePreset("workout", "Тренируюсь", "Энергия и ритм для тренировки", "activity:workout", Mood.Energetic, 1.0f),
    WavePreset("fall-asleep", "Засыпаю", "Тихие, ровные и спокойные треки для сна", "activity:fall-asleep", Mood.Sleep, 0.28f),
)

val WAVE_DIVERSITY: List<WaveOption> = listOf(
    WaveOption("default", "Любое", null),
    WaveOption("favorite", "Любимое", "settingDiversity:favorite"),
    WaveOption("discover", "Незнакомое", "settingDiversity:discover"),
    WaveOption("popular", "Популярное", "settingDiversity:popular"),
)

val WAVE_LANGUAGES: List<WaveOption> = listOf(
    WaveOption("default", "Любой", null),
    WaveOption("russian", "Русский", "settingLanguage:russian"),
    WaveOption("not-russian", "Иностранный", "settingLanguage:not-russian"),
    WaveOption("without-words", "Без слов", "settingLanguage:without-words"),
)

val WAVE_GENRES: List<WaveGenreOption> = listOf(
    WaveGenreOption("any", "Любой жанр", null),
    WaveGenreOption("pop", "Поп", "genre:pop"),
    WaveGenreOption("rock", "Рок", "genre:rock"),
    WaveGenreOption("rap", "Рэп и хип-хоп", "genre:rap"),
    WaveGenreOption("electronics", "Электроника", "genre:electronics"),
    WaveGenreOption("jazz", "Джаз и соул", "genre:jazz"),
    WaveGenreOption("classical", "Классика", "genre:classical"),
    WaveGenreOption("indie", "Инди и фолк", "genre:indie"),
)

fun wavePreset(id: String): WavePreset {
    val normalized = when (id) {
        "happy" -> "fun"
        "energetic" -> "active"
        "sleep" -> "fall-asleep"
        "drive" -> "road-trip"
        "focus" -> "work-background"
        "romantic" -> "auto"
        else -> id
    }
    return WAVE_PRESETS.firstOrNull { it.id == normalized } ?: WAVE_PRESETS[0]
}

fun rotorSeeds(presetId: String, diversityId: String, languageId: String, genreId: String): List<String> {
    val seeds = ArrayList<String>()
    seeds.add("user:onyourwave")
    wavePreset(presetId).rotorSeed?.let { seeds.add(it) }
    WAVE_DIVERSITY.firstOrNull { it.id == diversityId }?.seed?.let { seeds.add(it) }
    WAVE_LANGUAGES.firstOrNull { it.id == languageId }?.seed?.let { seeds.add(it) }
    WAVE_GENRES.firstOrNull { it.id == genreId }?.rotorSeed?.let { seeds.add(it) }
    return seeds
}

fun detectGenre(track: Track): String? {
    val raw = track.genre.orEmpty().lowercase(Locale.ROOT).trim()
    if (raw.isNotEmpty()) {
        return when {
            raw.contains("rock") || raw.contains("рок") || raw.contains("metal") || raw.contains("метал") || raw.contains("punk") || raw.contains("панк") -> "rock"
            raw.contains("rap") || raw.contains("хип") || raw.contains("hip") || raw.contains("рэп") || raw.contains("trap") || raw.contains("трэп") -> "rap"
            raw.contains("electro") || raw.contains("электро") || raw.contains("house") || raw.contains("techno") || raw.contains("техно") || raw.contains("dance") || raw.contains("edm") || raw.contains("ambient") || raw.contains("idm") -> "electronics"
            raw.contains("jazz") || raw.contains("джаз") || raw.contains("soul") || raw.contains("соул") || raw.contains("blues") || raw.contains("блюз") || raw.contains("funk") -> "jazz"
            raw.contains("classic") || raw.contains("классик") || raw.contains("opera") || raw.contains("опера") || raw.contains("symphon") || raw.contains("симфон") -> "classical"
            raw.contains("indie") || raw.contains("инди") || raw.contains("folk") || raw.contains("фолк") || raw.contains("alternative") || raw.contains("альтернатив") -> "indie"
            raw.contains("pop") || raw.contains("поп") || raw.contains("шансон") || raw.contains("r&b") || raw.contains("rnb") -> "pop"
            else -> null
        }
    }
    val text = "${track.title} ${track.artist} ${track.album}".lowercase(Locale.ROOT)
    return when {
        listOf("рок", "rock", "metal", "метал", "punk", "панк").any { text.contains(it) } -> "rock"
        listOf("рэп", "rap", "хип-хоп", "hip-hop", "trap", "трэп").any { text.contains(it) } -> "rap"
        listOf("techno", "house", "ambient", "electronic", "synth", "lo-fi", "lofi").any { text.contains(it) } -> "electronics"
        listOf("jazz", "джаз", "soul", "blues", "блюз").any { text.contains(it) } -> "jazz"
        listOf("classic", "классик", "symphony", "симфон", "оркестр").any { text.contains(it) } -> "classical"
        listOf("indie", "инди", "folk", "фолк").any { text.contains(it) } -> "indie"
        else -> null
    }
}

private val MOOD_KEYWORDS: Map<Mood, List<String>> = mapOf(
    Mood.Calm to listOf("спокойн", "тих", "нежн", "мягк", "акуст", "acoustic", "chill", "calm", "relax", "lo-fi", "lofi", "ambient", "эмбиент", "вечер", "закат", "рассвет", "дыш", "breath", "dream", "мечт", "уют", "cozy", "тепл", "soft", "slow", "медлен", "piano", "пиан", "light", "sunset", "morning", "утр", "дожд", "rain", "ветер", "breeze", "море", "берег", "home", "дома", "peace", "покой"),
    Mood.Sad to listOf("груст", "печал", "тоск", "слез", "слёз", "плач", "одинок", "боль", "прощай", "разлук", "осен", "дожд", "меланхол", "sad", "cry", "tears", "lonely", "alone", "hurt", "pain", "broken", "lost", "miss", "fade", "goodbye", "without", "empty", "cold", "холод", "тишин", "ушед", "потер", "sorrow", "blue", "night", "ноч", "забыть", "память", "воспомина", "пуст", "далеко", "ждать"),
    Mood.Happy to listOf("весел", "весёл", "счаст", "радост", "улыб", "солн", "лето", "праздн", "танц", "пляс", "happy", "joy", "smile", "sun", "summer", "dance", "party", "fun", "bright", "good", "love", "любов", "друз", "вместе", "хорош", "кайф", "легк", "ура", "позитив", "shine", "побед", "день", "day", "смех", "пляж", "beach", "light", "ярк", "искр", "звезд", "звёзд", "чудо", "сказк", "добр"),
    Mood.Energetic to listOf("огонь", "fire", "power", "сила", "бег", "run", "speed", "скорост", "dance", "танц", "party", "вечерин", "energy", "энерг", "драйв", "drive", "bass", "бас", "rock", "рок", "рэп", "rap", "trap", "bang", "boom", "вперёд", "вперед", "fight", "бой", "прыг", "jump", "старт", "start", "gym", "зал", "workout"),
    Mood.Sleep to listOf("сон", "сна", "sleep", "dream", "мечт", "ноч", "night", "lullaby", "колыбель", "тих", "quiet", "soft", "мягк", "нежн", "calm", "спокой", "ambient", "эмбиент", "piano", "пиан", "rain", "дожд", "звезд", "звёзд", "луна", "moon", "небо", "sky", "дыш", "breath"),
    Mood.Drive to listOf("дорог", "road", "trip", "drive", "driving", "трасс", "highway", "машин", "car", "speed", "скорост", "ветер", "wind", "даль", "путь", "way", "run", "бег", "night", "ноч", "неон", "neon", "city", "город", "sunset", "закат"),
    Mood.Romantic to listOf("любов", "love", "любл", "сердц", "heart", "ты", "you", "нежн", "romance", "романт", "kiss", "поцел", "свидан", "date", "вдвоем", "вдвоём", "together", "вместе", "sweet", "мил", "красив", "beautiful", "луна", "moon", "звезд", "звёзд", "роз", "rose"),
    Mood.Focus to listOf("focus", "фокус", "work", "работа", "study", "учёб", "учеб", "lo-fi", "lofi", "ambient", "эмбиент", "instrumental", "инструментал", "piano", "пиан", "concentrat", "концентрац", "calm", "спокой", "chill", "study", "coding", "mind", "deep", "minimal"),
)

private val MOOD_GENRE_WEIGHTS: Map<Mood, Map<String, Double>> = mapOf(
    Mood.Calm to mapOf("pop" to 0.2, "indie" to 0.8, "jazz" to 0.8, "classical" to 0.8, "electronics" to 0.3, "rock" to 0.1, "rap" to 0.0),
    Mood.Sad to mapOf("pop" to 0.2, "indie" to 0.9, "jazz" to 0.6, "classical" to 0.6, "electronics" to 0.3, "rock" to 0.4, "rap" to 0.2),
    Mood.Happy to mapOf("pop" to 1.0, "indie" to 0.7, "jazz" to 0.3, "classical" to 0.1, "electronics" to 0.6, "rock" to 0.3, "rap" to 0.5),
    Mood.Energetic to mapOf("pop" to 0.8, "indie" to 0.4, "jazz" to 0.1, "classical" to 0.0, "electronics" to 1.0, "rock" to 1.0, "rap" to 0.9),
    Mood.Sleep to mapOf("pop" to 0.1, "indie" to 0.4, "jazz" to 0.5, "classical" to 0.8, "electronics" to 0.6, "rock" to 0.0, "rap" to 0.0),
    Mood.Drive to mapOf("pop" to 0.7, "indie" to 0.6, "jazz" to 0.2, "classical" to 0.0, "electronics" to 0.8, "rock" to 0.9, "rap" to 0.7),
    Mood.Romantic to mapOf("pop" to 0.7, "indie" to 0.7, "jazz" to 0.7, "classical" to 0.6, "electronics" to 0.3, "rock" to 0.2, "rap" to 0.1),
    Mood.Focus to mapOf("pop" to 0.1, "indie" to 0.5, "jazz" to 0.6, "classical" to 0.8, "electronics" to 0.7, "rock" to 0.1, "rap" to 0.1),
)

private fun moodKeywordScore(track: Track, mood: Mood): Double {
    val text = "${track.title} ${track.artist} ${track.album}".lowercase(Locale.ROOT)
    var hits = 0
    for (kw in MOOD_KEYWORDS[mood].orEmpty()) if (text.contains(kw)) hits++
    return hits.coerceAtMost(4) * 0.42
}

private fun durationBonus(track: Track, mood: Mood): Double {
    val d = track.duration
    if (d <= 0.0) return 0.0
    return when (mood) {
        Mood.Energetic -> if (d in 130.0..280.0) 0.25 else if (d > 360.0) -0.5 else 0.0
        Mood.Sleep, Mood.Focus -> if (d >= 180.0) 0.28 else if (d < 100.0) -0.3 else 0.0
        Mood.Calm, Mood.Romantic, Mood.Sad -> if (d in 150.0..340.0) 0.20 else if (d > 420.0) -0.25 else 0.0
        Mood.Drive -> if (d in 140.0..300.0) 0.18 else 0.0
        Mood.Happy -> if (d in 120.0..260.0) 0.15 else 0.0
    }
}

private fun hasCyrillic(text: String): Boolean = text.any { it in '\u0400'..'\u04FF' }

private fun jitter(id: String, seed: Long, salt: String): Double {
    var h = (seed xor 0x9E3779B97F4A7C15uL.toLong())
    for (ch in "$id|$salt") {
        h = h xor ch.code.toLong()
        h *= -7046029254386353131L // 0xc4ceb9fe1a85ec53 как знаковое Long
    }
    h = h xor (h ushr 33)
    return ((h ushr 1) % 10_000).toDouble() / 10_000.0
}

data class LocalWaveResult(
    val tracks: List<Track>,
    val source: String,
    val poolSize: Int,
)

/**
 * Локальная «Моя волна»: подбирает треки из всей библиотеки с учётом настроения,
 * жанра, лайков, истории и разнообразия исполнителей. Работает даже без Яндекса.
 */
fun buildLocalWave(
    store: Store,
    presetId: String,
    diversityId: String,
    languageId: String,
    genreId: String,
    seed: Long,
): LocalWaveResult {
    val preset = wavePreset(presetId)
    val mood = preset.localMood
    // Волна собирается из библиотеки и локальных файлов; разовые треки из поиска (extras) не учитываем.
    var pool = (store.providers.yandexLib.tracks + store.providers.vkLib.tracks + store.providers.spotifyLib.tracks + store.local)
        .filter { it.isPlayable() }
        .distinctBy { it.id }
    if (genreId != "any" && genreId.isNotBlank()) {
        val filtered = pool.filter { detectGenre(it) == genreId }
        if (filtered.size >= 3) pool = filtered
    }
    if (languageId == "russian" || languageId == "not-russian") {
        val wantRu = languageId == "russian"
        val filtered = pool.filter { hasCyrillic("${it.title} ${it.artist}") == wantRu }
        if (filtered.size >= 3) pool = filtered
    }
    if (pool.isEmpty()) return LocalWaveResult(emptyList(), "local", 0)

    val familiarWeight = when (diversityId) { "favorite" -> 3.0; "discover" -> 0.3; else -> 1.0 }
    val jitterWeight = when (diversityId) { "favorite" -> 0.7; "discover" -> 1.7; "popular" -> 0.85; else -> 1.15 }
    val liked = store.state.liked.toHashSet()
    val history = store.state.history.withIndex().associate { it.value to it.index }
    val weights = MOOD_GENRE_WEIGHTS[mood].orEmpty()

    data class Candidate(val track: Track, val artistKey: String, val albumKey: String, val genre: String, val score: Double)

    val candidates = pool.map { t ->
        val artistKey = t.artist.trim().lowercase(Locale.ROOT)
        val albumKey = t.album.trim().lowercase(Locale.ROOT)
        val genre = detectGenre(t).orEmpty()
        var score = 0.0
        score += moodKeywordScore(t, mood)
        score += (weights[genre] ?: 0.0) * 1.7
        if (t.id in liked) score += 1.15 * familiarWeight
        val histPos = history[t.id]
        if (histPos != null) {
            val h = (1.6 - histPos * 0.08).coerceIn(0.2, 1.6)
            score += 1.1 * h * familiarWeight
        }
        if (diversityId == "discover" && t.id !in liked && histPos == null) score += 0.85
        score += durationBonus(t, mood)
        score += jitter(t.id, seed, mood.id) * jitterWeight
        Candidate(t, artistKey, albumKey, genre, score)
    }.toMutableList()

    val limit = candidates.size.coerceAtMost(32)
    val artistCounts = HashMap<String, Int>()
    val genreCounts = HashMap<String, Int>()
    val albumCounts = HashMap<String, Int>()
    val picked = ArrayList<Track>(limit)
    val artistWeight = when (diversityId) { "favorite" -> 0.25; "discover" -> 0.35; else -> 1.35 }
    repeat(limit) {
        var bestIndex = -1
        var bestValue = Double.NEGATIVE_INFINITY
        for (i in candidates.indices) {
            val c = candidates[i]
            val ac = (artistCounts[c.artistKey] ?: 0).toDouble()
            val penalty = if (ac <= 0.0) 0.0 else minOf(artistWeight * ac, 5.4)
            val genreCount = genreCounts[c.genre] ?: 0
            val albumCount = albumCounts[c.albumKey] ?: 0
            val value = c.score - penalty - genreCount * 0.12 - albumCount * 0.35
            if (value > bestValue) {
                bestValue = value
                bestIndex = i
            }
        }
        if (bestIndex < 0) return@repeat
        val chosen = candidates.removeAt(bestIndex)
        artistCounts[chosen.artistKey] = (artistCounts[chosen.artistKey] ?: 0) + 1
        if (chosen.genre.isNotEmpty()) genreCounts[chosen.genre] = (genreCounts[chosen.genre] ?: 0) + 1
        albumCounts[chosen.albumKey] = (albumCounts[chosen.albumKey] ?: 0) + 1
        picked.add(chosen.track)
    }
    return LocalWaveResult(picked, "local", pool.size)
}
