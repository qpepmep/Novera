//! Настройки «Моей волны» и локальный офлайн-подбор на случай, если Яндекс Музыка не подключена.
//!
//! Основная «Моя волна» строится сервером Яндекс Музыки (Rotor): настройки ниже превращаются
//! в сиды сессии (`user:onyourwave`, `settingMoodEnergy:*`, `activity:*`, `settingDiversity:*`,
//! `settingLanguage:*`). Локальный подбор используется только как запасной вариант и опирается
//! исключительно на вкусы пользователя — лайки, историю прослушиваний и локальные файлы;
//! треки из обычных плейлистов в нём не участвуют.

use crate::store::{Store, Track};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug)]
pub struct WavePreset {
    pub id: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    /// Сид Rotor для настроения или занятия; `None` — обычная «Моя волна».
    pub seed: Option<&'static str>,
    /// Ближайшее настроение для локального офлайн-подбора.
    pub local_mood: Mood,
    /// Условная энергия для анимации волны в интерфейсе.
    pub energy: f32,
}

/// Настроения и занятия — те же, что в настройках волны Яндекс Музыки.
pub const PRESETS: [WavePreset; 10] = [
    WavePreset {
        id: "auto",
        label: "Для вас",
        hint: "Персональная волна по вашим вкусам, истории и лайкам",
        seed: None,
        local_mood: Mood::Calm,
        energy: 0.6,
    },
    WavePreset {
        id: "calm",
        label: "Спокойное",
        hint: "Мягкие и неспешные треки для тихого вечера",
        seed: Some("settingMoodEnergy:calm"),
        local_mood: Mood::Calm,
        energy: 0.42,
    },
    WavePreset {
        id: "sad",
        label: "Грустное",
        hint: "Треки для тихой грусти и размышлений",
        seed: Some("settingMoodEnergy:sad"),
        local_mood: Mood::Sad,
        energy: 0.32,
    },
    WavePreset {
        id: "fun",
        label: "Весёлое",
        hint: "Светлые и тёплые мелодии, которые поднимают настроение",
        seed: Some("settingMoodEnergy:fun"),
        local_mood: Mood::Happy,
        energy: 0.82,
    },
    WavePreset {
        id: "active",
        label: "Бодрое",
        hint: "Драйв, ритм и максимум энергии",
        seed: Some("settingMoodEnergy:active"),
        local_mood: Mood::Energetic,
        energy: 1.0,
    },
    WavePreset {
        id: "wake-up",
        label: "Просыпаюсь",
        hint: "Бодрое начало дня",
        seed: Some("activity:wake-up"),
        local_mood: Mood::Happy,
        energy: 0.8,
    },
    WavePreset {
        id: "road-trip",
        label: "В дороге",
        hint: "Ритмичная музыка для дороги и поездок",
        seed: Some("activity:road-trip"),
        local_mood: Mood::Drive,
        energy: 0.85,
    },
    WavePreset {
        id: "work-background",
        label: "Работаю",
        hint: "Фоновая музыка для работы, учёбы и концентрации",
        seed: Some("activity:work-background"),
        local_mood: Mood::Focus,
        energy: 0.5,
    },
    WavePreset {
        id: "workout",
        label: "Тренируюсь",
        hint: "Энергия и ритм для тренировки",
        seed: Some("activity:workout"),
        local_mood: Mood::Energetic,
        energy: 1.0,
    },
    WavePreset {
        id: "fall-asleep",
        label: "Засыпаю",
        hint: "Тихие, ровные и спокойные треки для сна",
        seed: Some("activity:fall-asleep"),
        local_mood: Mood::Sleep,
        energy: 0.28,
    },
];

/// Ищет пресет по id; старые значения `waveMood` из прошлых версий тоже поддерживаются.
pub fn preset(id: &str) -> &'static WavePreset {
    let id = match id {
        "happy" => "fun",
        "energetic" => "active",
        "sleep" => "fall-asleep",
        "drive" => "road-trip",
        "focus" => "work-background",
        "romantic" => "auto",
        other => other,
    };
    PRESETS.iter().find(|p| p.id == id).unwrap_or(&PRESETS[0])
}

#[derive(Clone, Copy, Debug)]
pub struct WaveOption {
    pub id: &'static str,
    pub label: &'static str,
    pub seed: Option<&'static str>,
}

/// Характер волны (`settingDiversity`). `seed: None` — значение по умолчанию, серверу не отправляется.
pub const DIVERSITY: [WaveOption; 4] = [
    WaveOption { id: "default", label: "Любое", seed: None },
    WaveOption { id: "favorite", label: "Любимое", seed: Some("settingDiversity:favorite") },
    WaveOption { id: "discover", label: "Незнакомое", seed: Some("settingDiversity:discover") },
    WaveOption { id: "popular", label: "Популярное", seed: Some("settingDiversity:popular") },
];

/// Язык волны (`settingLanguage`). `seed: None` — «любой», серверу не отправляется.
pub const LANGUAGES: [WaveOption; 4] = [
    WaveOption { id: "default", label: "Любой", seed: None },
    WaveOption { id: "russian", label: "Русский", seed: Some("settingLanguage:russian") },
    WaveOption { id: "not-russian", label: "Иностранный", seed: Some("settingLanguage:not-russian") },
    WaveOption { id: "without-words", label: "Без слов", seed: Some("settingLanguage:without-words") },
];

#[derive(Clone, Copy, Debug)]
pub struct WaveGenre {
    pub id: &'static str,
    pub label: &'static str,
    /// Сид, который поддерживает Rotor; `None` означает «любой жанр».
    pub rotor_seed: Option<&'static str>,
}

/// Жанровые фильтры для обеих волн. У Яндекса это Rotor seed, у VK —
/// фильтрация его персональных рекомендаций по жанру трека/метаданным.
pub const GENRES: [WaveGenre; 8] = [
    WaveGenre { id: "any", label: "Любой жанр", rotor_seed: None },
    WaveGenre { id: "pop", label: "Поп", rotor_seed: Some("genre:pop") },
    WaveGenre { id: "rock", label: "Рок", rotor_seed: Some("genre:rock") },
    WaveGenre { id: "rap", label: "Рэп и хип-хоп", rotor_seed: Some("genre:rap") },
    WaveGenre { id: "electronics", label: "Электроника", rotor_seed: Some("genre:electronics") },
    WaveGenre { id: "jazz", label: "Джаз и соул", rotor_seed: Some("genre:jazz") },
    WaveGenre { id: "classical", label: "Классика", rotor_seed: Some("genre:classical") },
    WaveGenre { id: "indie", label: "Инди и фолк", rotor_seed: Some("genre:indie") },
];

pub fn diversity(id: &str) -> &'static WaveOption {
    DIVERSITY.iter().find(|o| o.id == id).unwrap_or(&DIVERSITY[0])
}

pub fn language(id: &str) -> &'static WaveOption {
    LANGUAGES.iter().find(|o| o.id == id).unwrap_or(&LANGUAGES[0])
}

pub fn genre(id: &str) -> &'static WaveGenre {
    GENRES.iter().find(|g| g.id == id).unwrap_or(&GENRES[0])
}

pub fn genre_matches(track: &Track, genre_id: &str) -> bool {
    if genre_id == "any" || genre_id.is_empty() {
        return true;
    }
    let detected = genre_of(track).unwrap_or("");
    match genre_id {
        "pop" => detected == "поп",
        "rock" => detected == "рок",
        "rap" => detected == "рэп и хип-хоп",
        "electronics" => detected == "электроника",
        "jazz" => detected == "джаз и соул",
        "classical" => detected == "классика",
        "indie" => detected == "инди и фолк",
        _ => true,
    }
}

pub fn filter_genre(tracks: &[Track], genre_id: &str) -> Vec<Track> {
    tracks
        .iter()
        .filter(|track| genre_matches(track, genre_id))
        .cloned()
        .collect()
}

/// Сиды для сессии Rotor: «Моя волна» + настроение/занятие + характер + язык + жанр.
pub fn rotor_seeds(
    preset_id: &str,
    diversity_id: &str,
    language_id: &str,
    genre_id: &str,
) -> Vec<String> {
    let mut seeds = vec!["user:onyourwave".to_string()];
    if let Some(s) = preset(preset_id).seed {
        seeds.push(s.to_string());
    }
    if let Some(s) = diversity(diversity_id).seed {
        seeds.push(s.to_string());
    }
    if let Some(s) = language(language_id).seed {
        seeds.push(s.to_string());
    }
    if let Some(s) = genre(genre_id).rotor_seed {
        seeds.push(s.to_string());
    }
    seeds
}

#[derive(Clone, Debug)]
pub struct WaveSettings {
    pub preset: String,
    pub diversity: String,
    pub language: String,
    pub genre: String,
    pub seed: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Calm,
    Sad,
    Happy,
    Energetic,
    Sleep,
    Drive,
    Romantic,
    Focus,
}

pub const MOODS: [Mood; 8] = [
    Mood::Calm,
    Mood::Sad,
    Mood::Happy,
    Mood::Energetic,
    Mood::Sleep,
    Mood::Drive,
    Mood::Romantic,
    Mood::Focus,
];

impl Mood {
    pub fn id(self) -> &'static str {
        match self {
            Mood::Calm => "calm",
            Mood::Sad => "sad",
            Mood::Happy => "happy",
            Mood::Energetic => "energetic",
            Mood::Sleep => "sleep",
            Mood::Drive => "drive",
            Mood::Romantic => "romantic",
            Mood::Focus => "focus",
        }
    }

    pub fn from_id(id: &str) -> Mood {
        MOODS.iter().copied().find(|m| m.id() == id).unwrap_or(Mood::Calm)
    }

    pub fn label(self) -> &'static str {
        match self {
            Mood::Calm => "Спокойная",
            Mood::Sad => "Грустная",
            Mood::Happy => "Весёлая",
            Mood::Energetic => "Бодрая",
            Mood::Sleep => "Для сна",
            Mood::Drive => "В дорогу",
            Mood::Romantic => "Романтичная",
            Mood::Focus => "Фокус",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Mood::Calm => "Мягкие и неспешные треки для тихого вечера",
            Mood::Sad => "Треки для тихой грусти и размышлений",
            Mood::Happy => "Светлые и тёплые мелодии, которые поднимают настроение",
            Mood::Energetic => "Драйв, ритм и максимум энергии",
            Mood::Sleep => "Тихие, ровные и спокойные треки для сна",
            Mood::Drive => "Ритмичная музыка для дороги и поездок",
            Mood::Romantic => "Нежные мелодии о любви и близости",
            Mood::Focus => "Фоновая музыка для работы, учёбы и концентрации",
        }
    }

    /// Ключевые слова (основы слов) для оценки текста трека.
    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Mood::Calm => &[
                "спокойн", "тих", "нежн", "мягк", "акуст", "acoustic", "chill", "calm", "relax",
                "lo-fi", "lofi", "ambient", "эмбиент", "вечер", "закат", "рассвет", "дыш",
                "breath", "волн", "dream", "мечт", "уют", "cozy", "тепл", "soft", "slow",
                "медлен", "пиан", "piano", "лирич", "light", "sunset", "morning", "утр",
                "дожд", "rain", "ветер", "breeze", "берег", "мор", "чай", "кофе", "кофе",
                "дома", "home", "покой", "peace", "негромк", "лампов",
            ],
            Mood::Sad => &[
                "груст", "печал", "тоск", "слез", "плач", "одинок", "боль", "прощай", "разлук",
                "осен", "дожд", "меланхол", "sad", "cry", "tears", "lonely", "alone", "hurt",
                "pain", "broken", "lost", "miss", "fade", "goodbye", "without", "empty", "cold",
                "холод", "тишин", "не верн", "ушед", "потер", "sorrow", "blue", "night", "ноч",
                "забыть", "память", "воспомина", "дрож", "стен", "пепел", "пуст", "тиш",
                "дождь", "грусть", "слезы", "разбит", "далеко", "ждать", "одиноч",
            ],
            Mood::Happy => &[
                "весел", "счаст", "радост", "улыб", "солн", "лето", "праздн", "танц", "пляс",
                "шут", "happy", "joy", "smile", "sun", "summer", "dance", "party", "fun",
                "bright", "good", "love", "любов", "поцел", "свидан", "друз", "вместе",
                "хорош", "кайф", "легк", "ура", "позитив", "feeling", "celebrat", "shine",
                "побед", "утр", "день", "day", "смех", "смеш", "конфет", "морожен", "пляж",
                "beach", "light", "ярк", "искр", "звезд", "звёзд", "чудо", "сказк", "добр",
            ],
            Mood::Energetic => &[
                "бодр", "энерг", "бег", "спорт", "трениров", "вперед", "вперёд", "сильн", "огон",
                "драйв", "жара", "скорост", "быстр", "прыг", "fight", "power", "energy", "run",
                "workout", "hype", "fire", "burn", "strong", "fast", "jump", "rise", "win",
                "побед", "шторм", "гром", "thunder", "electric", "adrenalin", "адреналин",
                "движ", "танц", "бит", "bass", "бас", "рывок", "старт", "start", "взрыв",
                "boom", " louder", "громк", "удар", "beat", "рваный", "дикий", "wild", "launch",
            ],
            Mood::Sleep => &[
                "сон", "сны", "сне", "колыбел", "засып", "ноч", "луна", "звезд", "звёзд", "космос",
                "space", "sleep", "lullab", "dream", "dreamy", "ambient", "эмбиент", "медитац",
                "дыхан", "тишин", "штиль", "волна", "мор", "дожд", "rain", "white noise", "шум",
                "далеко", "невесом", "покой", "rest", "night", "moon", "starlight", "slow",
                "медлен", "soft", "нежн", "пиан", "piano", "music box", "шкатулк", "облак",
                "cloud", "тих", "спокойн", "без слов", "instrumental", "колыбель", "дрема",
            ],
            Mood::Drive => &[
                "дорог", "трасс", "шоссе", "drive", "driving", "road", "highway", "ride",
                "поездк", "путешеств", "travel", "trip", "speed", "скорост", "машин", "такси",
                "city", "город", "ночн", "night", "даль", "далек", "далёк", "ветер", "wind",
                "закат", "sunset", "free", "свобод", "вперед", "вперёд", "wheel", "руль",
                "miles", "километр", "route", "маршрут", "beats", "ритм", "мотор", "engine",
                "фара", "lights", "неон", "neon", "speedway", "гонк", "race", "перегон",
            ],
            Mood::Romantic => &[
                "любов", "любл", "любим", "сердц", "сердце", "поцел", "нежн", "романт", "свидан",
                "вдвоем", "вдвоём", "ты и я", "love", "romance", "romantic", "heart", "kiss",
                "darling", "baby", "honey", "rose", "роза", "цвет", "луна", "moon", "звезд",
                "звёзд", "вечер", "slow", "медлен", "танго", "tango", "вальс", "waltz", "soul",
                "соул", "r&b", "rnb", "sexy", "sweet", "мил", "дорог", "обним", "together",
                "вместе", "свидание", "флирт", "шёпот", "шепот", "рука", "глаз", "взгляд",
            ],
            Mood::Focus => &[
                "фокус", "focus", "концентрац", "работа", "work", "study", "учеб", "читат",
                "код", "coding", "office", "офис", "утр", "morning", "кофе", "coffee", "lo-fi",
                "lofi", "instrumental", "инструментал", "без слов", "ambient", "эмбиент",
                "piano", "пиан", "classic", "классик", "minimal", "минимал", "flow", "поток",
                "deep", "космос", "space", "atmospheric", "атмосфер", "soundtrack", "саундтрек",
                "neoclassical", "электрон", "тишин", "ровн", "steady", "puzzle", "задача",
                "проект", "дедлайн", "библиотек", "тетрад", "мысли",
            ],
        }
    }

    fn genre_weight(self, genre: &str) -> f32 {
        match (self, genre) {
            (Mood::Calm, "инди и фолк") => 0.9,
            (Mood::Calm, "джаз и соул") => 0.8,
            (Mood::Calm, "классика") => 0.7,
            (Mood::Calm, "электроника") => 0.5,
            (Mood::Calm, "поп") => 0.35,
            (Mood::Calm, "рок") => 0.2,
            (Mood::Sad, "инди и фолк") => 0.8,
            (Mood::Sad, "классика") => 0.6,
            (Mood::Sad, "фолк") => 0.6,
            (Mood::Sad, "рок") => 0.45,
            (Mood::Sad, "поп") => 0.4,
            (Mood::Sad, "джаз и соул") => 0.4,
            (Mood::Happy, "поп") => 1.0,
            (Mood::Happy, "латина") => 0.9,
            (Mood::Happy, "джаз и соул") => 0.7,
            (Mood::Happy, "электроника") => 0.6,
            (Mood::Happy, "инди и фолк") => 0.4,
            (Mood::Happy, "рок") => 0.3,
            (Mood::Happy, "рэп и хип-хоп") => 0.3,
            (Mood::Energetic, "рок") => 1.0,
            (Mood::Energetic, "рэп и хип-хоп") => 0.9,
            (Mood::Energetic, "электроника") => 1.0,
            (Mood::Energetic, "поп") => 0.5,
            (Mood::Energetic, "латина") => 0.45,
            (Mood::Energetic, "инди и фолк") => 0.2,
            (Mood::Sleep, "электроника") => 0.9,
            (Mood::Sleep, "классика") => 0.9,
            (Mood::Sleep, "инди и фолк") => 0.6,
            (Mood::Sleep, "джаз и соул") => 0.4,
            (Mood::Sleep, "фолк") => 0.4,
            (Mood::Sleep, "поп") => 0.15,
            (Mood::Drive, "рок") => 0.9,
            (Mood::Drive, "поп") => 0.8,
            (Mood::Drive, "электроника") => 0.9,
            (Mood::Drive, "рэп и хип-хоп") => 0.7,
            (Mood::Drive, "инди и фолк") => 0.5,
            (Mood::Drive, "латина") => 0.3,
            (Mood::Romantic, "джаз и соул") => 0.9,
            (Mood::Romantic, "поп") => 0.8,
            (Mood::Romantic, "инди и фолк") => 0.7,
            (Mood::Romantic, "классика") => 0.5,
            (Mood::Romantic, "латина") => 0.6,
            (Mood::Romantic, "электроника") => 0.4,
            (Mood::Romantic, "рок") => 0.25,
            (Mood::Focus, "электроника") => 1.0,
            (Mood::Focus, "классика") => 0.9,
            (Mood::Focus, "джаз и соул") => 0.6,
            (Mood::Focus, "инди и фолк") => 0.5,
            (Mood::Focus, "фолк") => 0.3,
            _ => 0.12,
        }
    }

    fn duration_bonus(self, secs: f64) -> f32 {
        if secs <= 1.0 {
            return 0.0;
        }
        match self {
            Mood::Sleep => {
                if secs >= 240.0 {
                    0.5
                } else if secs >= 170.0 {
                    0.25
                } else if secs < 100.0 {
                    -0.5
                } else {
                    0.0
                }
            }
            Mood::Focus | Mood::Calm => {
                if secs >= 200.0 {
                    0.35
                } else if secs < 90.0 {
                    -0.25
                } else {
                    0.0
                }
            }
            Mood::Energetic | Mood::Happy => {
                if (120.0..=260.0).contains(&secs) {
                    0.3
                } else if secs > 380.0 {
                    -0.2
                } else {
                    0.0
                }
            }
            Mood::Drive => {
                if (150.0..=290.0).contains(&secs) {
                    0.25
                } else {
                    0.0
                }
            }
            _ => 0.0,
        }
    }
}

struct GenreRule {
    name: &'static str,
    words: &'static [&'static str],
}

const GENRE_RULES: &[GenreRule] = &[
    GenreRule {
        name: "поп",
        words: &[
            "поп", "pop", "хит", "hit", "эстрад", "радио", "диско", "disco", "taylor swift",
            "taylor", "swift", "adele", "адель", "dua lipa", "the weeknd", "weeknd",
            "billie eilish", "billie", "ariana grande", "ariana", "beyonce", "rihanna",
            "bruno mars", "maroon 5", "harry styles", "selena gomez", "miley cyrus",
            "camila cabello", "shawn mendes", "ed sheeran", "justin bieber", "bieber",
            "zivert", "зебра", "руки вверх", "мачете", "моя мишель", "винтаж",
            "olga buzova", "ольга бузова", "klava koka", "клава кока", "artik", "артик",
            "burito", "елка", "niletto", "нилетто", "gayazov", "hammali", "хаммали",
            "navai", "наваи", "imagine dragons", "one direction",
        ],
    },
    GenreRule {
        name: "рок",
        words: &[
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
        ],
    },
    GenreRule {
        name: "рэп и хип-хоп",
        words: &[
            "рэп", "rap", "хип-хоп", "hip-hop", "hip hop", "trap", "трэп", "drill",
            "дрилл", "freestyle", "oxxxymiron", "oxxxy", "моргенштерн", "morgen",
            "scryptonite", "скриптонит", "тимати", "basta", "баста", "kizaru",
            "кизару", "big baby tape", "kendrick lamar", "kendrick", "drake", "eminem",
            "kanye west", "kanye", "travis scott", "21 savage", "migos", "cardib", "cardi b",
            "50 cent", "2pac", "tupac", "notorious", "wu-tang", "public enemy", "run dmc",
            "хаски", "husky", "каспийский груз", "ак-47", "ак47", "kunteynir", "guf",
            "гуф", "centr", "25/17", "мирон", "лсп", "llsp",
        ],
    },
    GenreRule {
        name: "электроника",
        words: &[
            "электрон", "electronic", "edm", "house", "хаус", "techno", "техно", "synth",
            "синт", "ambient", "эмбиент", "lo-fi", "lofi", "chillwave", "daft punk",
            "avicii", "marshmello", "alan walker", "kygo", "odesza", "flume", "aphex",
            "bonobo", "zedd", "deadmau5", "calvin harris", "david guetta", "tiesto",
            "armin van buuren", "martin garrix", "skrillex", "diplo",
            "fred again", "disclosure", "rufus du sol", "tame impala", "moderat",
            "кассета", "кассетная", "ретро-волна", "synthwave", "vaporwave",
            "фонк", "phonk", "drum and bass", "dnb", "dubstep", "trance", "транс",
            "house music", "deep house", "tech house", "chillout", "chill-out",
        ],
    },
    GenreRule {
        name: "джаз и соул",
        words: &[
            "джаз", "jazz", "blues", "блюз", "swing", "свинг", "bossa", "soul", "соул",
            "funk", "фанк", "rnb", "r&b", "michael buble", "norah jones", "frank sinatra",
            "louis armstrong", "ray charles", "miles davis", "coltrane", "колтрейн",
            "ella fitzgerald", "billie holiday", "nina simone", "aretha franklin",
            "stevie wonder", "marvin gaye", "james brown", "earth wind", "bee gees",
            "chicago", "steely dan", "herbie hancock", "акапелла", "вокал",
            "smooth jazz", "bebop", "бибоп", "samba", "самба", "salsa", "сальса",
        ],
    },
    GenreRule {
        name: "классика",
        words: &[
            "классик", "classic", "symphony", "симфон", "piano", "фортепиан", "сонат",
            "соната", "бетховен", "beethoven", "моцарт", "mozart", "бах", "bach",
            "шопен", "chopin", "vivaldi", "вивальди", "debussy", "дебюсси", "rachmaninoff",
            "рахманинов", "оркестр", "orchestra", "quartet", "квартет", "prelude",
            "прелюд", "ноктюрн", "nocturne", "этюд", "etude", "concerto", "концерт",
            "tchaikovsky", "чайковский", "strauss", "штраус", "grieg", "григ", "лист",
            "liszt", "brahms", "брамс", "hans zimmer", "ludovico", "эйнауди", "einaudi",
            "neoclassical", "неоклассик", "опера", "оперы",
        ],
    },
    GenreRule {
        name: "инди и фолк",
        words: &[
            "indie", "инди", "фолк", "folk", "акустик", "acoustic", "singer-songwriter",
            "бард", "dream pop", "shoegaze", "americana", "country", "кантри", "кельт",
            "celtic", "bon iver", "fleet foxes", "the lumineers", "mumford",
            "hozier", "lana del rey", "cigarettes after sex", "beach house",
            "джипси", "gypsy", "цыган", "этно", "ethno", "folk rock",
            "увула", "кис-кис", "корни", "аффинаж", "аквариум",
        ],
    },
    GenreRule {
        name: "латина",
        words: &[
            "латин", "latin", "salsa", "сальса", "reggaeton", "реггетон", "bossa nova",
            "tango", "танго", "bachata", "бачата", "merengue", "меренге",
            "cumbia", "кумбия", "flamenco", "фламенко", "enrique iglesias", "luis fonsi",
            "bad bunny", "j balvin", "shakira", "шакира", "ricky martin", "marc anthony",
            "jennifer lopez", "pitbull", "daddy yankee", "maluma", "ozuna", "karol g",
            "becky g", "rosalia", "росалия", "despacito",
        ],
    },
];

fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending_space = false;
    for ch in s.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let mapped = match if lower == 'ё' { 'е' } else { lower } {
            '«' | '»' | '“' | '”' | '"' | '\'' | '(' | ')' | '[' | ']' | ',' | '.' | '!' | '?'
            | ';' | ':' | '—' | '–' | '-' => ' ',
            other => other,
        };
        if mapped.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(mapped);
        }
    }
    out
}

/// Нормализованный вид ключевого слова. Словарей много, а треков — тысячи,
/// поэтому нормализуем каждое слово один раз, а не для каждого поля каждого трека.
fn normalized_kw(kw: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(found) = cache.lock().unwrap().get(kw).copied() {
        return found;
    }
    let norm: &'static str = Box::leak(normalize(kw).into_boxed_str());
    cache.lock().unwrap().insert(kw, norm);
    norm
}

fn contains_kw(text: &str, kw: &'static str) -> bool {
    let kw = normalized_kw(kw);
    if kw.chars().count() <= 2 {
        // Короткие слова ищем только целиком, чтобы не ловить случайные совпадения.
        text.split_whitespace().any(|w| w == kw)
    } else {
        text.contains(kw)
    }
}

fn album_key(s: &str) -> String {
    normalize(s).trim().to_string()
}

fn artist_key(s: &str) -> String {
    // «Исполнитель A, Исполнитель B» — берём первого, чтобы не плодить сущности.
    normalize(s.split(&[',', '&', '/'][..]).next().unwrap_or(""))
}

/// Жанр трека: явный (если пришёл из API) или определённый по словам в названии, исполнителе и альбоме.
pub fn genre_of(track: &Track) -> Option<&'static str> {
    let title = normalize(&track.title);
    let artist = normalize(&track.artist);
    let album = normalize(&track.album);
    let explicit = track.genre.as_deref().map(normalize).unwrap_or_default();

    let mut best: Option<(&'static str, f32)> = None;
    for rule in GENRE_RULES {
        let mut score = 0.0f32;
        for w in rule.words {
            // Составные названия («daft punk», «taylor swift») точнее одиночных слов.
            let mult = if w.contains(' ') { 1.6 } else { 1.0 };
            if !explicit.is_empty() && contains_kw(&explicit, w) {
                score += 8.0 * mult;
            }
            if !artist.is_empty() && contains_kw(&artist, w) {
                score += 3.2 * mult;
            }
            if !title.is_empty() && contains_kw(&title, w) {
                score += 2.4 * mult;
            }
            if !album.is_empty() && contains_kw(&album, w) {
                score += 1.0 * mult;
            }
        }
        if score > 0.0 && best.map(|(_, b)| score > b).unwrap_or(true) {
            best = Some((rule.name, score));
        }
    }
    best.map(|(name, _)| name)
}

fn mood_keyword_score(track: &Track, mood: Mood) -> f32 {
    let title = normalize(&track.title);
    let artist = normalize(&track.artist);
    let album = normalize(&track.album);
    let mut score = 0.0f32;
    for kw in mood.keywords() {
        let mut hit = false;
        if contains_kw(&title, kw) {
            score += 2.6;
            hit = true;
        }
        if contains_kw(&artist, kw) {
            score += 1.5;
            hit = true;
        }
        if contains_kw(&album, kw) {
            score += 1.1;
            hit = true;
        }
        if hit {
            score += 0.25;
        }
    }
    score
}

struct Taste {
    liked: HashSet<String>,
    history: HashMap<String, f32>,
    album_taste: HashMap<String, f32>,
}

impl Taste {
    fn build(store: &Store) -> Taste {
        // «Мне нравится» у сервисов — отдельная коллекция (id вида `provider:pl:liked`),
        // а не пользовательский плейлист. Такие треки — часть вкуса, как и локальные лайки.
        let mut liked: HashSet<String> = store.state.liked.iter().cloned().collect();
        for pl in store.all_playlists() {
            if pl.id.ends_with(":pl:liked") {
                liked.extend(pl.track_ids.iter().cloned());
            }
        }
        let mut history = HashMap::new();
        for (i, v) in store.state.history.iter().enumerate() {
            let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if id.is_empty() {
                continue;
            }
            let w = (1.0 - i as f32 * 0.015).max(0.25);
            let entry = history.entry(id.to_string()).or_insert(0.0);
            *entry = (*entry + w).min(2.0);
        }
        let mut taste = Taste { liked, history, album_taste: HashMap::new() };
        let mut counts: HashMap<String, f32> = HashMap::new();
        for t in store.all_tracks() {
            let key = album_key(&t.album);
            if key.is_empty() {
                continue;
            }
            let mut s = if taste.liked.contains(&t.id) { 1.6 } else { 0.0 };
            if let Some(h) = taste.history.get(&t.id) {
                s += 1.2 * h;
            }
            if s > 0.0 {
                s += 0.08;
                *taste.album_taste.entry(key.clone()).or_insert(0.0) += s;
                *counts.entry(key).or_insert(0.0) += 1.0;
            }
        }
        for (k, c) in counts {
            let e = taste.album_taste.entry(k).or_insert(0.0);
            *e += (c - 1.0).max(0.0) * 0.06;
        }
        taste
    }

    fn allows(&self, t: &Track) -> bool {
        self.liked.contains(&t.id) || self.history.contains_key(&t.id)
    }
}

/// Можно ли включить трек в локальную волну (у Spotify без превью и локальных файлов без пути нет).
fn wave_playable(t: &Track) -> bool {
    match t.provider.as_str() {
        "spotify" => t.src.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
        "local" => t.path.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
        "yandex" | "vk" => t.playable != Some(false),
        _ => t.playable != Some(false),
    }
}

fn has_cyrillic(s: &str) -> bool {
    s.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

fn fnv1a(s: &str, seed: u64) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ seed;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn jitter(id: &str, seed: u64, mood: &str) -> f32 {
    let mut h = fnv1a(id, seed ^ fnv1a(mood, 0x9e37_79b9_7f4a_7c15));
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    (h % 10_000) as f32 / 10_000.0
}

#[derive(Clone, Debug)]
pub struct WaveResult {
    pub tracks: Vec<Track>,
    /// Жанры, чаще всего встречающиеся в подобранных треках: (название, число треков).
    pub genres: Vec<(String, usize)>,
    /// Размер пула, из которого собиралась локальная волна.
    pub pool_size: usize,
    pub library_size: usize,
}

/// Локальная «Моя волна» (запасной вариант, когда Яндекс Музыка не подключена).
/// Собирается только по вкусам: лайки, история, локальные файлы и рекомендации VK/Spotify.
/// Треки из обычных плейлистов и альбомы-опоры не используются.
pub fn build_wave(store: &Store, settings: &WaveSettings, remote: &[Track]) -> WaveResult {
    let preset = preset(&settings.preset);
    let mood = preset.local_mood;
    let div = diversity(&settings.diversity).id;
    let taste = Taste::build(store);
    let mut seen = HashSet::new();
    let mut pool: Vec<Track> = Vec::new();
    for t in store.all_tracks() {
        if !taste.allows(&t) || !wave_playable(&t) {
            continue;
        }
        if seen.insert(t.id.clone()) {
            pool.push(t);
        }
    }
    for t in remote {
        if !wave_playable(t) {
            continue;
        }
        if seen.insert(t.id.clone()) {
            pool.push(t.clone());
        }
    }
    if settings.genre != "any" && !settings.genre.is_empty() {
        pool.retain(|track| genre_matches(track, &settings.genre));
    }
    // Языковой фильтр локального подбора: если после фильтра остаётся слишком мало треков,
    // лучше показать волну без фильтра, чем пустой список.
    let lang = language(&settings.language).id;
    if lang == "russian" || lang == "not-russian" {
        let want_ru = lang == "russian";
        let filtered: Vec<Track> = pool
            .iter()
            .filter(|t| has_cyrillic(&format!("{} {}", t.title, t.artist)) == want_ru)
            .cloned()
            .collect();
        if filtered.len() >= 3 {
            pool = filtered;
        }
    }
    let pool_size = pool.len();
    if pool.is_empty() {
        return WaveResult {
            tracks: Vec::new(),
            genres: Vec::new(),
            pool_size,
            library_size: 0,
        };
    }

    struct Candidate {
        track: Track,
        artist: String,
        album: String,
        genre: Option<&'static str>,
        score: f32,
    }
    let mut meta: Vec<(String, String, Option<&'static str>)> = Vec::with_capacity(pool.len());
    for t in &pool {
        meta.push((artist_key(&t.artist), album_key(&t.album), genre_of(t)));
    }

    let familiar_weight = match div {
        "favorite" => 3.0,
        "discover" => 0.3,
        _ => 1.0,
    };
    let jitter_weight = match div {
        "favorite" => 0.7,
        "discover" => 1.7,
        "popular" => 0.85,
        _ => 1.15,
    };

    let mut candidates: Vec<Candidate> = Vec::with_capacity(pool.len());
    for (i, t) in pool.iter().enumerate() {
        let (ar, akey, genre) = &meta[i];
        let mut score = 0.0f32;
        // 1. Настроение: ключевые слова в названии, исполнителе, альбоме.
        score += mood_keyword_score(t, mood);
        // 2. Жанр трека.
        if let Some(g) = *genre {
            score += mood.genre_weight(g) * 1.7;
        }
        // 3. Вкусы: лайки и история прослушиваний (плейлисты не учитываются).
        let liked = taste.liked.contains(&t.id);
        let hist = taste.history.get(&t.id).copied().unwrap_or(0.0);
        if liked {
            score += 1.15 * familiar_weight;
        }
        if hist > 0.0 {
            score += 1.1 * hist.min(1.6) * familiar_weight;
        }
        // «Незнакомое» поднимает треки, которых ещё нет в лайках и истории.
        if div == "discover" && !liked && hist <= 0.0 && !akey.is_empty() {
            score += if taste.album_taste.contains_key(akey) { 0.15 } else { 0.85 };
        }
        if !akey.is_empty() {
            let at = taste.album_taste.get(akey).copied().unwrap_or(0.0);
            score += at.min(3.0) * 0.12 * familiar_weight;
        }
        // 4. Длительность под настроение.
        score += mood.duration_bonus(t.duration);
        // 5. Немного случайности, чтобы «Другая волна» давала новый порядок.
        score += jitter(&t.id, settings.seed, mood.id()) * jitter_weight;
        candidates.push(Candidate {
            track: t.clone(),
            artist: ar.clone(),
            album: akey.clone(),
            genre: *genre,
            score,
        });
    }

    let limit = candidates.len().min(32);
    let mut artist_counts: HashMap<String, usize> = HashMap::new();
    let mut genre_counts: HashMap<&'static str, usize> = HashMap::new();
    let mut album_counts: HashMap<String, usize> = HashMap::new();
    let mut picked: Vec<Track> = Vec::with_capacity(limit);
    for _ in 0..limit {
        let mut best_i: Option<usize> = None;
        let mut best_v = f32::NEG_INFINITY;
        for (i, c) in candidates.iter().enumerate() {
            let ac = artist_counts.get(&c.artist).copied().unwrap_or(0) as f32;
            let artist_weight = match div {
                "favorite" => 0.25,
                "discover" => 0.35,
                _ => 1.35,
            };
            let penalty = if ac <= 0.0 {
                0.0
            } else {
                (artist_weight * ac).min(5.4)
            };
            let g = c.genre.unwrap_or("");
            let genre_count = genre_counts.get(g).copied().unwrap_or(0);
            let album_count = album_counts.get(&c.album).copied().unwrap_or(0);
            let diversity_penalty = genre_count as f32 * 0.12 + album_count as f32 * 0.35;
            let v = c.score - penalty - diversity_penalty;
            if v > best_v {
                best_v = v;
                best_i = Some(i);
            }
        }
        let Some(i) = best_i else { break };
        let chosen = candidates.swap_remove(i);
        *artist_counts.entry(chosen.artist).or_insert(0) += 1;
        *genre_counts.entry(chosen.genre.unwrap_or("")).or_insert(0) += 1;
        *album_counts.entry(chosen.album).or_insert(0) += 1;
        picked.push(chosen.track);
    }

    let mut genres: Vec<(String, usize)> = genre_counts
        .into_iter()
        .filter(|(k, _)| !k.is_empty())
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    genres.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    WaveResult {
        tracks: picked,
        genres,
        pool_size,
        library_size: pool_size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Playlist;

    fn tr(id: &str, title: &str, artist: &str, album: &str, provider: &str) -> Track {
        Track {
            id: id.into(),
            provider: provider.into(),
            provider_id: id.into(),
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            duration: 200.0,
            src: if provider == "spotify" { Some("https://example.com/a.mp3".into()) } else { None },
            path: if provider == "local" { Some("C:\\music\\a.mp3".into()) } else { None },
            playable: Some(true),
            ..Default::default()
        }
    }

    fn settings(preset: &str, diversity: &str, language: &str, seed: u64) -> WaveSettings {
        WaveSettings {
            preset: preset.into(),
            diversity: diversity.into(),
            language: language.into(),
            genre: "any".into(),
            seed,
        }
    }

    fn store_with(tracks: Vec<Track>, liked: &[&str]) -> Store {
        let mut st = Store::default();
        st.state.history = tracks
            .iter()
            .map(|track| serde_json::json!({ "id": track.id }))
            .collect();
        st.providers.yandex_lib.tracks = tracks;
        st.state.liked = liked.iter().map(|s| s.to_string()).collect();
        st
    }

    fn playlist(id: &str, track_ids: &[&str]) -> Playlist {
        Playlist {
            id: id.into(),
            provider: "yandex".into(),
            title: "Плейлист".into(),
            track_ids: track_ids.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn rotor_seeds_cover_wave_settings_and_legacy_ids() {
        assert_eq!(rotor_seeds("", "", "", ""), vec!["user:onyourwave".to_string()]);
        assert_eq!(
            rotor_seeds("road-trip", "discover", "russian", "rock"),
            vec![
                "user:onyourwave".to_string(),
                "activity:road-trip".to_string(),
                "settingDiversity:discover".to_string(),
                "settingLanguage:russian".to_string(),
                "genre:rock".to_string(),
            ],
        );
        assert_eq!(preset("happy").id, "fun");
        assert_eq!(preset("happy").seed, Some("settingMoodEnergy:fun"));
        assert_eq!(preset("sleep").id, "fall-asleep");
        assert_eq!(preset("drive").id, "road-trip");
        assert_eq!(preset("focus").id, "work-background");
        assert_eq!(preset("romantic").id, "auto");
        assert_eq!(preset("unknown").id, "auto");
        assert_eq!(diversity("favorite").seed, Some("settingDiversity:favorite"));
        assert_eq!(diversity("nope").id, "default");
        assert_eq!(language("without-words").seed, Some("settingLanguage:without-words"));
        assert_eq!(language("nope").id, "default");
        assert_eq!(genre("rap").rotor_seed, Some("genre:rap"));
        assert_eq!(genre("invalid").id, "any");
    }

    #[test]
    fn genre_filter_uses_track_genre_and_keeps_any_genre() {
        let mut rock = tr("rock", "Song", "Artist", "Album", "vk");
        rock.genre = Some("rock".into());
        let mut pop = tr("pop", "Song", "Artist", "Album", "vk");
        pop.genre = Some("pop".into());
        let tracks = vec![rock, pop];
        assert_eq!(filter_genre(&tracks, "rock").iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), vec!["rock"]);
        assert_eq!(filter_genre(&tracks, "any").len(), 2);
    }

    #[test]
    fn sad_and_happy_presets_pick_matching_tracks() {
        let st = store_with(
            vec![
                tr("1", "Грустный дождь", "Осень", "Тишина", "yandex"),
                tr("2", "Солнечный день", "Лето", "Улыбка", "yandex"),
                tr("3", "Просто трек", "Неизвестный", "Сборник", "yandex"),
            ],
            &[],
        );
        let sad = build_wave(&st, &settings("sad", "", "", 7), &[]);
        assert_eq!(sad.tracks.first().map(|t| t.id.as_str()), Some("1"));
        let happy = build_wave(&st, &settings("fun", "", "", 7), &[]);
        assert_eq!(happy.tracks.first().map(|t| t.id.as_str()), Some("2"));
    }

    #[test]
    fn ordinary_playlist_tracks_never_reach_the_wave() {
        let mut st = store_with(
            vec![
                tr("y1", "Тихий вечер", "А", "Любимый альбом", "yandex"),
                tr("y2", "Тихий вечер 2", "Б", "Любимый альбом", "yandex"),
                tr("y3", "Тихий вечер 3", "В", "Другой альбом", "yandex"),
            ],
            &["y1"],
        );
        st.state.history.clear();
        st.providers.yandex_lib.playlists = vec![playlist("yandex:pl:42", &["y1", "y2", "y3"])];
        let w = build_wave(&st, &settings("calm", "", "", 1), &[]);
        // y2 и y3 есть только в плейлисте — в волну не попадают; лайкнутый y1 остаётся.
        assert_eq!(w.tracks.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), vec!["y1"]);
        assert_eq!(w.pool_size, 1);

        // Без лайков и истории обычный плейлист не даёт волне ни одного трека.
        st.state.liked.clear();
        let empty = build_wave(&st, &settings("calm", "", "", 1), &[]);
        assert!(empty.tracks.is_empty());
        assert_eq!(empty.pool_size, 0);
    }

    #[test]
    fn liked_collection_counts_as_taste() {
        let mut st = store_with(
            vec![
                tr("y1", "Тихий вечер", "А", "Любимый альбом", "yandex"),
                tr("y2", "Тихий вечер 2", "Б", "Любимый альбом", "yandex"),
            ],
            &[],
        );
        st.state.history.clear();
        st.providers.yandex_lib.playlists = vec![playlist("yandex:pl:liked", &["y1", "y2"])];
        let w = build_wave(&st, &settings("calm", "", "", 5), &[]);
        assert_eq!(w.pool_size, 2);
        assert_eq!(w.tracks.len(), 2);
    }

    #[test]
    fn history_tracks_are_allowed_even_if_they_are_in_a_playlist() {
        let mut st = store_with(vec![tr("y1", "Тихий вечер", "А", "Альбом", "yandex")], &[]);
        st.providers.yandex_lib.playlists = vec![playlist("yandex:pl:42", &["y1"])];
        st.state.history = vec![serde_json::json!({ "id": "y1" })];
        let w = build_wave(&st, &settings("calm", "", "", 5), &[]);
        assert_eq!(w.tracks.len(), 1);
    }

    #[test]
    fn local_files_participate_only_when_they_are_part_of_user_taste() {
        let st = store_with(vec![tr("loc", "Тихий вечер", "А", "Дом", "local")], &["loc"]);
        let remote = vec![tr("vk:1", "Тихий вечер 2", "Б", "Сеть", "vk")];
        let w = build_wave(&st, &settings("calm", "", "", 2), &remote);
        assert_eq!(w.pool_size, 2);
        assert!(w.tracks.iter().any(|t| t.id == "loc"));
        assert!(w.tracks.iter().any(|t| t.id == "vk:1"));
    }

    #[test]
    fn local_language_filter_is_applied_when_enough_tracks() {
        let tracks = vec![
            tr("ru1", "Тихий вечер", "А", "Альбом", "yandex"),
            tr("ru2", "Тихий вечер 2", "Б", "Альбом", "yandex"),
            tr("ru3", "Тихий вечер 3", "В", "Альбом", "yandex"),
            tr("en1", "Quiet evening", "A", "Album", "yandex"),
            tr("en2", "Quiet evening 2", "B", "Album", "yandex"),
            tr("en3", "Quiet evening 3", "C", "Album", "yandex"),
        ];
        let st = store_with(tracks, &[]);
        let ru = build_wave(&st, &settings("calm", "", "russian", 1), &[]);
        assert_eq!(ru.pool_size, 3);
        assert!(ru.tracks.iter().all(|t| has_cyrillic(&t.title)));
        let en = build_wave(&st, &settings("calm", "", "not-russian", 1), &[]);
        assert_eq!(en.pool_size, 3);
        assert!(en.tracks.iter().all(|t| !has_cyrillic(&t.title)));
        // «Без слов» не отсекает треки по языку.
        let any = build_wave(&st, &settings("calm", "", "without-words", 1), &[]);
        assert_eq!(any.pool_size, 6);
    }

    #[test]
    fn discover_mode_prefers_unfamiliar_tracks() {
        let tracks = (0..6)
            .map(|i| tr(&format!("known{}", i), &format!("Тихий вечер {}", i), "А", "Знакомый", "yandex"))
            .collect();
        let remote: Vec<Track> = (0..6)
            .map(|i| tr(&format!("new{}", i), &format!("Тихий вечер new {}", i), "Б", "Новый", "yandex"))
            .collect();
        let mut st = store_with(tracks, &["known0", "known1", "known2", "known3", "known4", "known5"]);
        st.state.history.clear();
        st.state.liked = (0..6).map(|i| format!("known{}", i)).collect();
        let fav = build_wave(&st, &settings("calm", "favorite", "", 3), &remote);
        assert!(fav.tracks.iter().take(4).all(|t| t.id.starts_with("known")));
        let disc = build_wave(&st, &settings("calm", "discover", "", 3), &remote);
        assert!(disc.tracks.iter().filter(|t| t.id.starts_with("new")).count() >= 4);
    }

    #[test]
    fn genres_are_detected() {
        let rock = tr("1", "Smells Like Teen Spirit", "Nirvana", "Nevermind", "spotify");
        let jazz = tr("2", "So What", "Miles Davis", "Kind of Blue", "spotify");
        let electro = tr("3", "One More Time", "Daft Punk", "Discovery", "spotify");
        let rap = tr("4", "Lose Yourself", "Eminem", "8 Mile", "spotify");
        assert_eq!(genre_of(&rock), Some("рок"));
        assert_eq!(genre_of(&jazz), Some("джаз и соул"));
        assert_eq!(genre_of(&electro), Some("электроника"));
        assert_eq!(genre_of(&rap), Some("рэп и хип-хоп"));
    }

    #[test]
    fn unplayable_spotify_tracks_are_skipped() {
        let mut bad = tr("sp", "Грустный дождь", "Осень", "Тишина", "spotify");
        bad.src = None;
        bad.playable = Some(false);
        let good = tr("y", "Обычный трек", "Кто-то", "Альбом", "yandex");
        let st = store_with(vec![bad, good], &[]);
        let w = build_wave(&st, &settings("sad", "", "", 3), &[]);
        assert_eq!(w.tracks.len(), 1);
        assert_eq!(w.tracks[0].id, "y");
    }

    #[test]
    fn no_playable_tracks_produces_an_empty_wave() {
        let mut spotify = tr("sp", "Грустный дождь", "Осень", "Тишина", "spotify");
        spotify.src = None;
        spotify.playable = Some(false);
        let st = store_with(vec![spotify], &[]);
        let w = build_wave(&st, &settings("sad", "", "", 1), &[]);
        assert!(w.tracks.is_empty());
        assert_eq!(w.pool_size, 0);
    }

    #[test]
    fn duplicate_track_ids_are_only_included_once() {
        let a = tr("same", "Тихий вечер", "А", "Первый", "yandex");
        let b = tr("same", "Тихий вечер", "А", "Второй", "yandex");
        let st = store_with(vec![a, b], &[]);
        let w = build_wave(&st, &settings("calm", "", "", 1), &[]);
        assert_eq!(w.tracks.len(), 1);
    }

    #[test]
    fn keyword_normalization_matches_hyphens_and_yo() {
        let lofi = tr("lofi", "lo-fi dreams", "Artist", "Album", "yandex");
        let star = tr("star", "Песня о звёздах", "Artist", "Album", "yandex");
        assert!(mood_keyword_score(&lofi, Mood::Calm) > 0.0);
        assert!(mood_keyword_score(&star, Mood::Sleep) > 0.0);
    }

    #[test]
    fn artist_key_uses_first_credit_before_normalizing() {
        assert_eq!(artist_key("First Artist, Second Artist"), "first artist");
        assert_eq!(artist_key("First Artist & Second Artist"), "first artist");
    }

    #[test]
    fn explicitly_unplayable_unknown_provider_is_excluded() {
        let mut track = tr("unknown", "Обычный трек", "Artist", "Album", "other");
        track.playable = Some(false);
        let st = store_with(vec![track], &[]);
        assert!(build_wave(&st, &settings("calm", "", "", 4), &[]).tracks.is_empty());
    }

    #[test]
    fn generated_wave_is_stable_for_same_seed_and_varies_for_new_seed() {
        let tracks = (0..12)
            .map(|i| tr(&format!("t{i}"), &format!("Тихая песня {i}"), &format!("Artist {}", i % 4), &format!("Album {}", i % 3), "yandex"))
            .collect();
        let st = store_with(tracks, &[]);
        let a = build_wave(&st, &settings("calm", "", "", 11), &[]);
        let b = build_wave(&st, &settings("calm", "", "", 11), &[]);
        let c = build_wave(&st, &settings("calm", "", "", 12), &[]);
        let ids = |wave: &WaveResult| wave.tracks.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&a), ids(&b));
        assert_ne!(ids(&a), ids(&c));
    }

    #[test]
    fn large_synced_library_builds_wave_without_slowing_down() {
        let tracks = (0..400)
            .map(|i| {
                tr(
                    &format!("big{i}"),
                    &format!("Ночной город и звёзды {}", i),
                    &format!("Исполнитель {}", i % 37),
                    &format!("Альбом {}", i % 53),
                    "yandex",
                )
            })
            .collect();
        let st = store_with(tracks, &[]);
        let started = std::time::Instant::now();
        let w = build_wave(&st, &settings("calm", "", "", 7), &[]);
        let elapsed = started.elapsed();
        assert_eq!(w.tracks.len(), 32);
        assert!(elapsed.as_secs_f32() < 5.0, "build_wave took {:?}", elapsed);
    }
}
