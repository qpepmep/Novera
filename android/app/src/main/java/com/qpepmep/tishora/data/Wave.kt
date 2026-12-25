package com.qpepmep.tishora.data

import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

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

fun waveDiversity(id: String): WaveOption = WAVE_DIVERSITY.firstOrNull { it.id == id } ?: WAVE_DIVERSITY[0]

fun waveLanguage(id: String): WaveOption = WAVE_LANGUAGES.firstOrNull { it.id == id } ?: WAVE_LANGUAGES[0]

fun waveGenre(id: String): WaveGenreOption = WAVE_GENRES.firstOrNull { it.id == id } ?: WAVE_GENRES[0]

fun rotorSeeds(presetId: String, diversityId: String, languageId: String, genreId: String): List<String> {
    val seeds = ArrayList<String>()
    seeds.add("user:onyourwave")
    wavePreset(presetId).rotorSeed?.let { seeds.add(it) }
    waveDiversity(diversityId).seed?.let { seeds.add(it) }
    waveLanguage(languageId).seed?.let { seeds.add(it) }
    waveGenre(genreId).rotorSeed?.let { seeds.add(it) }
    return seeds
}

/** Настройки волны, полученные из выбранных опций ВК Микса. */
data class VkWavePreferences(
    val presetId: String,
    val diversityId: String,
    val languageId: String,
)

/**
 * Переводит опции ВК Микса (vibes / recognitions / langs) в настройки волны Tishora.
 * Для потока «Любой жанр» опции уходят в VK как есть; для жанровых подборок (чарт VK)
 * они применяются при ранжировании пула, чтобы настроение, разнообразие и язык
 * работали одинаково в обеих версиях приложения.
 */
fun vkWavePreferences(options: Map<String, List<String>>): VkWavePreferences {
    fun selected(category: String): Set<String> = options[category].orEmpty().map { it.lowercase(Locale.ROOT) }.toSet()
    val vibes = selected("vibes")
    val presetId = when {
        "active" in vibes || "energetic" in vibes -> "active"
        "happy" in vibes || "fun" in vibes -> "fun"
        "sad" in vibes -> "sad"
        "calm" in vibes -> "calm"
        "love" in vibes || "romantic" in vibes -> "auto"
        else -> "auto"
    }
    val recognition = selected("recognitions")
    val diversityId = when {
        "known" in recognition || "favorite" in recognition -> "favorite"
        "unknown" in recognition || "fresh" in recognition || "discover" in recognition -> "discover"
        else -> "default"
    }
    val langs = selected("langs")
    val languageId = when {
        "ru" in langs || "russian" in langs -> "russian"
        "international" in langs || "not-russian" in langs -> "not-russian"
        "instrumental" in langs || "without-words" in langs -> "without-words"
        else -> "default"
    }
    return VkWavePreferences(presetId, diversityId, languageId)
}

// ------------------------------------------------------------------ Жанры

private class GenreRule(val name: String, val words: List<String>)

private val GENRE_RULES: List<GenreRule> = listOf(
    GenreRule(
        "поп",
        listOf(
            "поп", "pop", "хит", "hit", "эстрад", "радио", "диско", "disco", "taylor swift",
            "taylor", "swift", "adele", "адель", "dua lipa", "the weeknd", "weeknd",
            "billie eilish", "billie", "ariana grande", "ariana", "beyonce", "rihanna",
            "bruno mars", "maroon 5", "harry styles", "selena gomez", "miley cyrus",
            "camila cabello", "shawn mendes", "ed sheeran", "justin bieber", "bieber",
            "zivert", "зебра", "руки вверх", "мачете", "моя мишель", "винтаж",
            "olga buzova", "ольга бузова", "klava koka", "клава кока", "artik", "артик",
            "burito", "елка", "niletto", "нилетто", "gayazov", "hammali", "хаммали",
            "navai", "наваи", "imagine dragons", "one direction",
        ),
    ),
    GenreRule(
        "рок",
        listOf(
            "рок", "rock", "метал", "metal", "панк", "punk", "гитар", "guitar", "гранж",
            "grunge", "хард-рок", "hard rock", "heavy metal", "альтернатив", "alternative",
            "queen", "the beatles", "beatles", "rolling stones", "nirvana", "metallica",
            "linkin park", "linkin", "radiohead", "muse", "foo fighters", "green day",
            "red hot chili peppers", "system of a down", "slipknot", "bring me the horizon",
            "evanescence", "three days grace", "twenty one pilots", "кино", "цуой",
            "сплин", "би-2", "би 2", "ария", "кипелов", "алиса", "наутилус", "ддт",
            "ленинград", "король и шут", "анакондаз", "мумий тролль", "земфира",
            "noize mc", "лсп", "порнофильмы", "пошлая молли", "дайте танк",
            "три дня дождя", "мельница", "пикник", "крематорий", "эпидемия", "маврин",
            "серьга", "чиж", "неприкасаемые", "гарик сукачев", "разные люди", "аукцион",
            "black sabbath", "deep purple", "led zeppelin", "ac/dc", "kiss",
            "scorpions", "bon jovi", "guns n roses", "aerosmith", "pink floyd",
        ),
    ),
    GenreRule(
        "рэп и хип-хоп",
        listOf(
            "рэп", "rap", "хип-хоп", "hip-hop", "hip hop", "trap", "трэп", "drill",
            "дрилл", "freestyle", "oxxxymiron", "oxxxy", "моргенштерн", "morgen",
            "scryptonite", "скриптонит", "тимати", "basta", "баста", "kizaru",
            "кизару", "big baby tape", "kendrick lamar", "kendrick", "drake", "eminem",
            "kanye west", "kanye", "travis scott", "21 savage", "migos", "cardib", "cardi b",
            "50 cent", "2pac", "tupac", "notorious", "wu-tang", "public enemy", "run dmc",
            "хаски", "husky", "каспийский груз", "ак-47", "ак47", "kunteynir", "guf",
            "гуф", "centr", "25/17", "мирон", "лсп", "llsp",
        ),
    ),
    GenreRule(
        "электроника",
        listOf(
            "электрон", "electronic", "edm", "house", "хаус", "techno", "техно", "synth",
            "синт", "ambient", "эмбиент", "lo-fi", "lofi", "chillwave", "daft punk",
            "avicii", "marshmello", "alan walker", "kygo", "odesza", "flume", "aphex",
            "bonobo", "zedd", "deadmau5", "calvin harris", "david guetta", "tiesto",
            "armin van buuren", "martin garrix", "skrillex", "diplo",
            "fred again", "disclosure", "rufus du sol", "tame impala", "moderat",
            "кассета", "кассетная", "ретро-волна", "synthwave", "vaporwave",
            "фонк", "phonk", "drum and bass", "dnb", "dubstep", "trance", "транс",
            "house music", "deep house", "tech house", "chillout", "chill-out",
        ),
    ),
    GenreRule(
        "джаз и соул",
        listOf(
            "джаз", "jazz", "blues", "блюз", "swing", "свинг", "bossa", "soul", "соул",
            "funk", "фанк", "rnb", "r&b", "michael buble", "norah jones", "frank sinatra",
            "louis armstrong", "ray charles", "miles davis", "coltrane", "колтрейн",
            "ella fitzgerald", "billie holiday", "nina simone", "aretha franklin",
            "stevie wonder", "marvin gaye", "james brown", "earth wind", "bee gees",
            "chicago", "steely dan", "herbie hancock", "акапелла", "вокал",
            "smooth jazz", "bebop", "бибоп", "samba", "самба", "salsa", "сальса",
        ),
    ),
    GenreRule(
        "классика",
        listOf(
            "классик", "classic", "symphony", "симфон", "piano", "фортепиан", "сонат",
            "соната", "бетховен", "beethoven", "моцарт", "mozart", "бах", "bach",
            "шопен", "chopin", "vivaldi", "вивальди", "debussy", "дебюсси", "rachmaninoff",
            "рахманинов", "оркестр", "orchestra", "quartet", "квартет", "prelude",
            "прелюд", "ноктюрн", "nocturne", "этюд", "etude", "concerto", "концерт",
            "tchaikovsky", "чайковский", "strauss", "штраус", "grieg", "григ", "лист",
            "liszt", "brahms", "брамс", "hans zimmer", "ludovico", "эйнауди", "einaudi",
            "neoclassical", "неоклассик", "опера", "оперы",
        ),
    ),
    GenreRule(
        "инди и фолк",
        listOf(
            "indie", "инди", "фолк", "folk", "акустик", "acoustic", "singer-songwriter",
            "бард", "dream pop", "shoegaze", "americana", "country", "кантри", "кельт",
            "celtic", "bon iver", "fleet foxes", "the lumineers", "mumford",
            "hozier", "lana del rey", "cigarettes after sex", "beach house",
            "джипси", "gypsy", "цыган", "этно", "ethno", "folk rock",
            "увула", "кис-кис", "корни", "аффинаж", "аквариум",
        ),
    ),
    GenreRule(
        "латина",
        listOf(
            "латин", "latin", "salsa", "сальса", "reggaeton", "реггетон", "bossa nova",
            "tango", "танго", "bachata", "бачата", "merengue", "меренге",
            "cumbia", "кумбия", "flamenco", "фламенко", "enrique iglesias", "luis fonsi",
            "bad bunny", "j balvin", "shakira", "шакира", "ricky martin", "marc anthony",
            "jennifer lopez", "pitbull", "daddy yankee", "maluma", "ozuna", "karol g",
            "becky g", "rosalia", "росалия", "despacito",
        ),
    ),
)

private fun normalize(s: String): String {
    val out = StringBuilder(s.length)
    var pendingSpace = false
    for (ch in s) {
        var lower = ch.lowercaseChar()
        if (lower == 'ё') lower = 'е'
        val mapped = when (lower) {
            '«', '»', '“', '”', '"', '\'', '(', ')', '[', ']', ',', '.', '!', '?', ';', ':', '—', '–', '-' -> ' '
            else -> lower
        }
        if (mapped.isWhitespace()) {
            if (out.isNotEmpty()) pendingSpace = true
        } else {
            if (pendingSpace) {
                out.append(' ')
                pendingSpace = false
            }
            out.append(mapped)
        }
    }
    return out.toString()
}

private val KW_CACHE = ConcurrentHashMap<String, String>()

private fun normalizedKw(kw: String): String = KW_CACHE.getOrPut(kw) { normalize(kw) }

/** Короткие слова (до 2 символов) ищем только целиком, чтобы не ловить случайные совпадения. */
private fun containsKw(text: String, kw: String): Boolean {
    val k = normalizedKw(kw)
    return if (k.length <= 2) text.split(' ').any { it == k } else text.contains(k)
}

private fun albumKey(s: String): String = normalize(s).trim()

private fun artistKey(s: String): String = normalize(s.split(',', '&', '/').firstOrNull().orEmpty())

/** Жанр трека: явный (если пришёл из API) или определённый по словам в названии, исполнителе и альбоме. */
fun genreOf(track: Track): String? {
    val title = normalize(track.title)
    val artist = normalize(track.artist)
    val album = normalize(track.album)
    val explicit = normalize(track.genre.orEmpty())
    var bestName: String? = null
    var bestScore = 0.0
    for (rule in GENRE_RULES) {
        var score = 0.0
        for (w in rule.words) {
            // Составные названия («daft punk», «taylor swift») точнее одиночных слов.
            val mult = if (w.contains(' ')) 1.6 else 1.0
            if (explicit.isNotEmpty() && containsKw(explicit, w)) score += 8.0 * mult
            if (artist.isNotEmpty() && containsKw(artist, w)) score += 3.2 * mult
            if (title.isNotEmpty() && containsKw(title, w)) score += 2.4 * mult
            if (album.isNotEmpty() && containsKw(album, w)) score += 1.0 * mult
        }
        if (score > 0.0 && (bestName == null || score > bestScore)) {
            bestName = rule.name
            bestScore = score
        }
    }
    return bestName
}

private fun genreMatchesRussian(track: Track, genreId: String): Boolean {
    if (genreId == "any" || genreId.isEmpty()) return true
    val detected = genreOf(track).orEmpty()
    return when (genreId) {
        "pop" -> detected == "поп"
        "rock" -> detected == "рок"
        "rap" -> detected == "рэп и хип-хоп"
        "electronics" -> detected == "электроника"
        "jazz" -> detected == "джаз и соул"
        "classical" -> detected == "классика"
        "indie" -> detected == "инди и фолк"
        else -> true
    }
}

fun genreMatches(track: Track, genreId: String): Boolean = genreMatchesRussian(track, genreId)

fun filterGenre(tracks: List<Track>, genreId: String): List<Track> =
    tracks.filter { genreMatchesRussian(it, genreId) }

/** Совместимость со старыми вызовами: возвращает английский id жанра (или null). */
fun detectGenre(track: Track): String? = when (genreOf(track)) {
    "поп" -> "pop"
    "рок" -> "rock"
    "рэп и хип-хоп" -> "rap"
    "электроника" -> "electronics"
    "джаз и соул" -> "jazz"
    "классика" -> "classical"
    "инди и фолк" -> "indie"
    else -> null
}

// ------------------------------------------------------------------ Настроения и вкусы

private val MOOD_KEYWORDS: Map<Mood, List<String>> = mapOf(
    Mood.Calm to listOf(
        "спокойн", "тих", "нежн", "мягк", "акуст", "acoustic", "chill", "calm", "relax",
        "lo-fi", "lofi", "ambient", "эмбиент", "вечер", "закат", "рассвет", "дыш",
        "breath", "волн", "dream", "мечт", "уют", "cozy", "тепл", "soft", "slow",
        "медлен", "пиан", "piano", "лирич", "light", "sunset", "morning", "утр",
        "дожд", "rain", "ветер", "breeze", "берег", "мор", "чай", "кофе", "кофе",
        "дома", "home", "покой", "peace", "негромк", "лампов",
    ),
    Mood.Sad to listOf(
        "груст", "печал", "тоск", "слез", "плач", "одинок", "боль", "прощай", "разлук",
        "осен", "дожд", "меланхол", "sad", "cry", "tears", "lonely", "alone", "hurt",
        "pain", "broken", "lost", "miss", "fade", "goodbye", "without", "empty", "cold",
        "холод", "тишин", "не верн", "ушед", "потер", "sorrow", "blue", "night", "ноч",
        "забыть", "память", "воспомина", "дрож", "стен", "пепел", "пуст", "тиш",
        "дождь", "грусть", "слезы", "разбит", "далеко", "ждать", "одиноч",
    ),
    Mood.Happy to listOf(
        "весел", "счаст", "радост", "улыб", "солн", "лето", "праздн", "танц", "пляс",
        "шут", "happy", "joy", "smile", "sun", "summer", "dance", "party", "fun",
        "bright", "good", "love", "любов", "поцел", "свидан", "друз", "вместе",
        "хорош", "кайф", "легк", "ура", "позитив", "feeling", "celebrat", "shine",
        "побед", "утр", "день", "day", "смех", "смеш", "конфет", "морожен", "пляж",
        "beach", "light", "ярк", "искр", "звезд", "звёзд", "чудо", "сказк", "добр",
    ),
    Mood.Energetic to listOf(
        "бодр", "энерг", "бег", "спорт", "трениров", "вперед", "вперёд", "сильн", "огон",
        "драйв", "жара", "скорост", "быстр", "прыг", "fight", "power", "energy", "run",
        "workout", "hype", "fire", "burn", "strong", "fast", "jump", "rise", "win",
        "побед", "шторм", "гром", "thunder", "electric", "adrenalin", "адреналин",
        "движ", "танц", "бит", "bass", "бас", "рывок", "старт", "start", "взрыв",
        "boom", " louder", "громк", "удар", "beat", "рваный", "дикий", "wild", "launch",
    ),
    Mood.Sleep to listOf(
        "сон", "сны", "сне", "колыбел", "засып", "ноч", "луна", "звезд", "звёзд", "космос",
        "space", "sleep", "lullab", "dream", "dreamy", "ambient", "эмбиент", "медитац",
        "дыхан", "тишин", "штиль", "волна", "мор", "дожд", "rain", "white noise", "шум",
        "далеко", "невесом", "покой", "rest", "night", "moon", "starlight", "slow",
        "медлен", "soft", "нежн", "пиан", "piano", "music box", "шкатулк", "облак",
        "cloud", "тих", "спокойн", "без слов", "instrumental", "колыбель", "дрема",
    ),
    Mood.Drive to listOf(
        "дорог", "трасс", "шоссе", "drive", "driving", "road", "highway", "ride",
        "поездк", "путешеств", "travel", "trip", "speed", "скорост", "машин", "такси",
        "city", "город", "ночн", "night", "даль", "далек", "далёк", "ветер", "wind",
        "закат", "sunset", "free", "свобод", "вперед", "вперёд", "wheel", "руль",
        "miles", "километр", "route", "маршрут", "beats", "ритм", "мотор", "engine",
        "фара", "lights", "неон", "neon", "speedway", "гонк", "race", "перегон",
    ),
    Mood.Romantic to listOf(
        "любов", "любл", "любим", "сердц", "сердце", "поцел", "нежн", "романт", "свидан",
        "вдвоем", "вдвоём", "ты и я", "love", "romance", "romantic", "heart", "kiss",
        "darling", "baby", "honey", "rose", "роза", "цвет", "луна", "moon", "звезд",
        "звёзд", "вечер", "slow", "медлен", "танго", "tango", "вальс", "waltz", "soul",
        "соул", "r&b", "rnb", "sexy", "sweet", "мил", "дорог", "обним", "together",
        "вместе", "свидание", "флирт", "шёпот", "шепот", "рука", "глаз", "взгляд",
    ),
    Mood.Focus to listOf(
        "фокус", "focus", "концентрац", "работа", "work", "study", "учеб", "читат",
        "код", "coding", "office", "офис", "утр", "morning", "кофе", "coffee", "lo-fi",
        "lofi", "instrumental", "инструментал", "без слов", "ambient", "эмбиент",
        "piano", "пиан", "classic", "классик", "minimal", "минимал", "flow", "поток",
        "deep", "космос", "space", "atmospheric", "атмосфер", "soundtrack", "саундтрек",
        "neoclassical", "электрон", "тишин", "ровн", "steady", "puzzle", "задача",
        "проект", "дедлайн", "библиотек", "тетрад", "мысли",
    ),
)

private fun genreWeight(mood: Mood, genre: String): Double = when (mood) {
    Mood.Calm -> when (genre) {
        "инди и фолк" -> 0.9; "джаз и соул" -> 0.8; "классика" -> 0.7; "электроника" -> 0.5
        "поп" -> 0.35; "рок" -> 0.2; else -> 0.12
    }
    Mood.Sad -> when (genre) {
        "инди и фолк" -> 0.8; "классика" -> 0.6; "фолк" -> 0.6; "рок" -> 0.45
        "поп" -> 0.4; "джаз и соул" -> 0.4; else -> 0.12
    }
    Mood.Happy -> when (genre) {
        "поп" -> 1.0; "латина" -> 0.9; "джаз и соул" -> 0.7; "электроника" -> 0.6
        "инди и фолк" -> 0.4; "рок" -> 0.3; "рэп и хип-хоп" -> 0.3; else -> 0.12
    }
    Mood.Energetic -> when (genre) {
        "рок" -> 1.0; "рэп и хип-хоп" -> 0.9; "электроника" -> 1.0; "поп" -> 0.5
        "латина" -> 0.45; "инди и фолк" -> 0.2; else -> 0.12
    }
    Mood.Sleep -> when (genre) {
        "электроника" -> 0.9; "классика" -> 0.9; "инди и фолк" -> 0.6; "джаз и соул" -> 0.4
        "фолк" -> 0.4; "поп" -> 0.15; else -> 0.12
    }
    Mood.Drive -> when (genre) {
        "рок" -> 0.9; "поп" -> 0.8; "электроника" -> 0.9; "рэп и хип-хоп" -> 0.7
        "инди и фолк" -> 0.5; "латина" -> 0.3; else -> 0.12
    }
    Mood.Romantic -> when (genre) {
        "джаз и соул" -> 0.9; "поп" -> 0.8; "инди и фолк" -> 0.7; "классика" -> 0.5
        "латина" -> 0.6; "электроника" -> 0.4; "рок" -> 0.25; else -> 0.12
    }
    Mood.Focus -> when (genre) {
        "электроника" -> 1.0; "классика" -> 0.9; "джаз и соул" -> 0.6; "инди и фолк" -> 0.5
        "фолк" -> 0.3; else -> 0.12
    }
}

private fun durationBonus(mood: Mood, secs: Double): Double {
    if (secs <= 1.0) return 0.0
    return when (mood) {
        Mood.Sleep -> when {
            secs >= 240.0 -> 0.5
            secs >= 170.0 -> 0.25
            secs < 100.0 -> -0.5
            else -> 0.0
        }
        Mood.Focus, Mood.Calm -> when {
            secs >= 200.0 -> 0.35
            secs < 90.0 -> -0.25
            else -> 0.0
        }
        Mood.Energetic, Mood.Happy -> when {
            secs in 120.0..260.0 -> 0.3
            secs > 380.0 -> -0.2
            else -> 0.0
        }
        Mood.Drive -> if (secs in 150.0..290.0) 0.25 else 0.0
        else -> 0.0
    }
}

private fun moodKeywordScore(track: Track, mood: Mood): Double {
    val title = normalize(track.title)
    val artist = normalize(track.artist)
    val album = normalize(track.album)
    var score = 0.0
    for (kw in MOOD_KEYWORDS[mood].orEmpty()) {
        var hit = false
        if (containsKw(title, kw)) {
            score += 2.6
            hit = true
        }
        if (containsKw(artist, kw)) {
            score += 1.5
            hit = true
        }
        if (containsKw(album, kw)) {
            score += 1.1
            hit = true
        }
        if (hit) score += 0.25
    }
    return score
}

/** Вкусы для локальной волны: лайки (включая «Мне нравится» сервисов), история и любимые альбомы. */
private class Taste(
    val liked: Set<String>,
    val history: Map<String, Double>,
    val albumTaste: Map<String, Double>,
) {
    fun allows(t: Track): Boolean = t.id in liked || history.containsKey(t.id)

    companion object {
        fun build(store: Store): Taste {
            val liked = HashSet(store.state.liked)
            for (pl in store.allPlaylists()) {
                if (pl.id.endsWith(":pl:liked")) liked.addAll(pl.trackIds)
            }
            val history = HashMap<String, Double>()
            for ((i, id) in store.state.history.withIndex()) {
                if (id.isEmpty()) continue
                val w = (1.0 - i * 0.015).coerceAtLeast(0.25)
                history[id] = ((history[id] ?: 0.0) + w).coerceAtMost(2.0)
            }
            val albumTaste = HashMap<String, Double>()
            val counts = HashMap<String, Double>()
            for (t in store.allTracks()) {
                val key = albumKey(t.album)
                if (key.isEmpty()) continue
                var s = if (t.id in liked) 1.6 else 0.0
                history[t.id]?.let { s += 1.2 * it }
                if (s > 0.0) {
                    s += 0.08
                    albumTaste[key] = (albumTaste[key] ?: 0.0) + s
                    counts[key] = (counts[key] ?: 0.0) + 1.0
                }
            }
            for ((k, c) in counts) {
                albumTaste[k] = (albumTaste[k] ?: 0.0) + (c - 1.0).coerceAtLeast(0.0) * 0.06
            }
            return Taste(liked, history, albumTaste)
        }
    }
}

/** Можно ли включить трек в локальную волну (у Spotify без превью и локальных файлов без пути нет). */
private fun wavePlayable(t: Track): Boolean = when (t.provider) {
    "spotify" -> !t.src.isNullOrBlank()
    "local" -> !t.path.isNullOrBlank()
    "yandex", "vk" -> t.playable != false
    else -> t.playable != false
}

private fun hasCyrillic(text: String): Boolean = text.any { it in '\u0400'..'\u04FF' }

private fun fnv1a(s: String, seed: Long): Long {
    var h = 0xcbf29ce484222325uL.toLong() xor seed
    for (b in s.toByteArray(Charsets.UTF_8)) {
        h = h xor (b.toLong() and 0xFFL)
        h *= 0x00000100000001B3L
    }
    return h
}

private fun jitter(id: String, seed: Long, mood: String): Double {
    var h = fnv1a(id, seed xor fnv1a(mood, 0x9e3779b97f4a7c15uL.toLong()))
    h = h xor (h ushr 33)
    h *= 0xff51afd7ed558ccdUL.toLong()
    h = h xor (h ushr 33)
    h *= 0xc4ceb9fe1a85ec53UL.toLong()
    h = h xor (h ushr 33)
    return java.lang.Long.remainderUnsigned(h, 10_000L).toDouble() / 10_000.0
}

// ------------------------------------------------------------------ Локальная волна

data class LocalWaveResult(
    val tracks: List<Track>,
    val source: String,
    val poolSize: Int,
    /** Жанры, чаще всего встречающиеся в подобранных треках: (название, число треков). */
    val genres: List<Pair<String, Int>> = emptyList(),
)

private class WaveCandidate(
    val track: Track,
    val artist: String,
    val album: String,
    val genre: String?,
    val score: Double,
)

/**
 * Локальная «Моя волна» (запасной вариант, когда Яндекс Музыка не подключена).
 * Собирается только по вкусам: лайки, история, локальные файлы и рекомендации VK/Spotify.
 * Треки из обычных плейлистов не используются — как в desktop-версии (rust/src/wave.rs).
 */
fun buildLocalWave(
    store: Store,
    presetId: String,
    diversityId: String,
    languageId: String,
    genreId: String,
    seed: Long,
    remote: List<Track> = emptyList(),
): LocalWaveResult {
    val taste = Taste.build(store)
    val seen = HashSet<String>()
    val rawPool = ArrayList<Track>()
    for (t in store.allTracks()) {
        if (!taste.allows(t) || !wavePlayable(t)) continue
        if (seen.add(t.id)) rawPool.add(t)
    }
    for (t in remote) {
        if (!wavePlayable(t)) continue
        if (seen.add(t.id)) rawPool.add(t)
    }
    var pool: List<Track> = rawPool
    if (genreId != "any" && genreId.isNotEmpty()) {
        pool = pool.filter { genreMatches(it, genreId) }
    }
    pool = applyLanguageFilter(pool, languageId)
    val poolSize = pool.size
    if (pool.isEmpty()) return LocalWaveResult(emptyList(), "local", poolSize)
    val (picked, genres) = rankWavePoolInternal(taste, presetId, diversityId, seed, pool)
    return LocalWaveResult(picked, "local", poolSize, genres)
}

/**
 * Волна по готовому пулу треков (например, жанровому чарту VK Музыки): жанр уже гарантирован
 * источником, поэтому жёсткий фильтр по жанру не применяется. Настроение, разнообразие, язык
 * и вкусы (лайки/история) учитываются так же, как в локальной волне.
 */
fun rankWavePool(
    store: Store,
    presetId: String,
    diversityId: String,
    languageId: String,
    seed: Long,
    tracks: List<Track>,
    /** Сколько треков вернуть в начале порядка (остальные можно запросить для догрузки). */
    limit: Int = 32,
): LocalWaveResult {
    val taste = Taste.build(store)
    val seen = HashSet<String>()
    val rawPool = ArrayList<Track>()
    for (t in tracks) {
        if (!wavePlayable(t)) continue
        if (seen.add(t.id)) rawPool.add(t)
    }
    val pool = applyLanguageFilter(rawPool, languageId)
    val poolSize = pool.size
    if (pool.isEmpty()) return LocalWaveResult(emptyList(), "local", poolSize)
    val (picked, genres) = rankWavePoolInternal(taste, presetId, diversityId, seed, pool, limit)
    return LocalWaveResult(picked, "local", poolSize, genres)
}

// Языковой фильтр: если после фильтра остаётся слишком мало треков,
// лучше показать волну без фильтра, чем пустой список.
private fun applyLanguageFilter(pool: List<Track>, languageId: String): List<Track> {
    val lang = waveLanguage(languageId).id
    if (lang == "russian" || lang == "not-russian") {
        val wantRu = lang == "russian"
        val filtered = pool.filter { hasCyrillic("${it.title} ${it.artist}") == wantRu }
        if (filtered.size >= 3) return filtered
    }
    return pool
}

private fun rankWavePoolInternal(
    taste: Taste,
    presetId: String,
    diversityId: String,
    seed: Long,
    pool: List<Track>,
    maxTracks: Int = 32,
): Pair<List<Track>, List<Pair<String, Int>>> {
    val preset = wavePreset(presetId)
    val mood = preset.localMood
    val div = waveDiversity(diversityId).id
    val familiarWeight = when (div) {
        "favorite" -> 3.0
        "discover" -> 0.3
        else -> 1.0
    }
    val jitterWeight = when (div) {
        "favorite" -> 0.7
        "discover" -> 1.7
        "popular" -> 0.85
        else -> 1.15
    }
    val artistWeight = when (div) {
        "favorite" -> 0.25
        "discover" -> 0.35
        else -> 1.35
    }

    val candidates = ArrayList<WaveCandidate>(pool.size)
    for (t in pool) {
        val akey = artistKey(t.artist)
        val albKey = albumKey(t.album)
        val genre = genreOf(t)
        var score = 0.0
        // 1. Настроение: ключевые слова в названии, исполнителе, альбоме.
        score += moodKeywordScore(t, mood)
        // 2. Жанр трека.
        if (genre != null) score += genreWeight(mood, genre) * 1.7
        // 3. Вкусы: лайки и история прослушиваний (плейлисты не учитываются).
        val liked = t.id in taste.liked
        val hist = taste.history[t.id] ?: 0.0
        if (liked) score += 1.15 * familiarWeight
        if (hist > 0.0) score += 1.1 * minOf(hist, 1.6) * familiarWeight
        // «Незнакомое» поднимает треки, которых ещё нет в лайках и истории.
        if (div == "discover" && !liked && hist <= 0.0 && albKey.isNotEmpty()) {
            score += if (taste.albumTaste.containsKey(albKey)) 0.15 else 0.85
        }
        if (albKey.isNotEmpty()) {
            val at = taste.albumTaste[albKey] ?: 0.0
            score += minOf(at, 3.0) * 0.12 * familiarWeight
        }
        // 4. Длительность под настроение.
        score += durationBonus(mood, t.duration)
        // 5. Немного случайности, чтобы «Другая волна» давала новый порядок.
        score += jitter(t.id, seed, mood.id) * jitterWeight
        candidates.add(WaveCandidate(t, akey, albKey, genre, score))
    }

    val limit = minOf(candidates.size, maxTracks.coerceAtLeast(1))
    val artistCounts = HashMap<String, Int>()
    val genreCounts = HashMap<String, Int>()
    val albumCounts = HashMap<String, Int>()
    val picked = ArrayList<Track>(limit)
    repeat(limit) {
        var bestIndex = -1
        var bestValue = Double.NEGATIVE_INFINITY
        for (i in candidates.indices) {
            val c = candidates[i]
            val ac = (artistCounts[c.artist] ?: 0).toDouble()
            val penalty = if (ac <= 0.0) 0.0 else minOf(artistWeight * ac, 5.4)
            val genreCount = genreCounts[c.genre.orEmpty()] ?: 0
            val albumCount = albumCounts[c.album] ?: 0
            val value = c.score - penalty - genreCount * 0.12 - albumCount * 0.35
            if (value > bestValue) {
                bestValue = value
                bestIndex = i
            }
        }
        if (bestIndex < 0) return@repeat
        // Аналог swap_remove из Rust: на место выбранного встаёт последний элемент.
        val chosen = candidates[bestIndex]
        candidates[bestIndex] = candidates[candidates.lastIndex]
        candidates.removeAt(candidates.lastIndex)
        artistCounts[chosen.artist] = (artistCounts[chosen.artist] ?: 0) + 1
        genreCounts[chosen.genre.orEmpty()] = (genreCounts[chosen.genre.orEmpty()] ?: 0) + 1
        albumCounts[chosen.album] = (albumCounts[chosen.album] ?: 0) + 1
        picked.add(chosen.track)
    }

    val genres = genreCounts.entries
        .filter { it.key.isNotEmpty() }
        .map { it.key to it.value }
        .sortedWith(compareByDescending<Pair<String, Int>> { it.second }.thenBy { it.first })
    return picked to genres
}

// ------------------------------------------------------------------ Активный источник волны

fun Store.hasService(provider: String): Boolean = when (provider) {
    "yandex" -> providers.yandex.isConnected
    "vk" -> providers.vk.isConnected
    "spotify" -> providers.spotify.isConnected
    else -> false
}

/** Выбранный источник волны, если сервис подключён; иначе первый доступный (Яндекс → VK → Spotify → локально). */
fun Store.activeWaveProvider(): String = when (state.waveProvider) {
    "yandex" if hasService("yandex") -> "yandex"
    "vk" if hasService("vk") -> "vk"
    "spotify" if hasService("spotify") -> "spotify"
    else -> when {
        hasService("yandex") -> "yandex"
        hasService("vk") -> "vk"
        hasService("spotify") -> "spotify"
        else -> "local"
    }
}


