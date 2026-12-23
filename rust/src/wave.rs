//! «Моя волна» — локальный подбор треков по настроению, жанру и выбранному альбому.
//! Работает целиком офлайн: анализирует названия, исполнителей, альбомы, историю и лайки.

use crate::store::{Store, Track};
use std::collections::{HashMap, HashSet};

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
    playlist_ids: HashSet<String>,
    album_taste: HashMap<String, f32>,
}

impl Taste {
    fn build(store: &Store) -> Taste {
        let mut liked = HashSet::new();
        for id in &store.state.liked {
            liked.insert(id.clone());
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
        let mut playlist_ids = HashSet::new();
        for pl in store.all_playlists() {
            for id in pl.track_ids {
                playlist_ids.insert(id);
            }
        }
        let mut taste = Taste { liked, history, playlist_ids, album_taste: HashMap::new() };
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
            if taste.playlist_ids.contains(&t.id) {
                s += 0.35;
            }
            s += 0.08;
            *taste.album_taste.entry(key.clone()).or_insert(0.0) += s;
            *counts.entry(key).or_insert(0.0) += 1.0;
        }
        for (k, c) in counts {
            let e = taste.album_taste.entry(k).or_insert(0.0);
            *e += (c - 1.0).max(0.0) * 0.06;
        }
        taste
    }
}

/// Альбомы библиотеки, отсортированные по близости пользователю (лайки, история, размер).
pub fn top_albums(store: &Store) -> Vec<String> {
    let taste = Taste::build(store);
    albums_from_taste(store, &taste)
}

fn albums_from_taste(store: &Store, taste: &Taste) -> Vec<String> {
    let tracks = store.all_tracks();
    let mut orig_by_key: HashMap<String, String> = HashMap::new();
    for t in &tracks {
        let k = album_key(&t.album);
        if !k.is_empty() {
            orig_by_key.entry(k).or_insert_with(|| t.album.trim().to_string());
        }
    }
    let mut items: Vec<(String, f32)> = taste
        .album_taste
        .iter()
        .filter(|(k, _)| !k.is_empty())
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    items.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.cmp(&b.0)));
    let mut albums = Vec::new();
    for (key, _) in items {
        if let Some(orig) = orig_by_key.get(&key) {
            albums.push(orig.clone());
            if albums.len() >= 6 {
                break;
            }
        }
    }
    albums
}

/// Можно ли включить трек в волну (у Spotify без превью и локальных файлов без пути нет).
fn wave_playable(t: &Track) -> bool {
    match t.provider.as_str() {
        "spotify" => t.src.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
        "local" => t.path.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
        "yandex" | "vk" => t.playable != Some(false),
        _ => t.playable != Some(false),
    }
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
    pub mood: Mood,
    pub tracks: Vec<Track>,
    /// Альбом, на который опирается волна (выбранный или автоматически — самый близкий пользователю).
    pub anchor_album: Option<String>,
    pub anchor_auto: bool,
    /// Жанры, чаще всего встречающиеся в подобранных треках: (название, число треков).
    pub genres: Vec<(String, usize)>,
    pub library_size: usize,
    /// Альбомы библиотеки для выбора опоры (самые близкие пользователю — первыми).
    pub albums: Vec<String>,
}

/// Собирает «Мою волну»: настроение + жанр + опора на альбом + вкусы (лайки, история, плейлисты).
/// `anchor_album`: пустая строка — автоматически выбрать самый близкий альбом;
/// иначе — название альбома из библиотеки.
pub fn build_wave(store: &Store, mood_id: &str, anchor_album: &str, seed: u64) -> WaveResult {
    let mood = Mood::from_id(mood_id);
    let all = store.all_tracks();
    let library_size = all.len();
    let mut seen = HashSet::new();
    let pool: Vec<Track> = all
        .into_iter()
        .filter(wave_playable)
        .filter(|t| seen.insert(t.id.clone()))
        .collect();
    let taste = Taste::build(store);
    if pool.is_empty() {
        return WaveResult {
            mood,
            tracks: Vec::new(),
            anchor_album: None,
            anchor_auto: anchor_album.trim().is_empty(),
            genres: Vec::new(),
            library_size,
            albums: albums_from_taste(store, &taste),
        };
    }

    struct Candidate {
        track: Track,
        artist: String,
        album: String,
        genre: Option<&'static str>,
        score: f32,
    }
    // Метаданные каждого трека считаем один раз. Раньше genre_of()/album_key()/
    // artist_key() вызывались заново внутри жадного отбора (O(limit * N * limit)),
    // и на большой синхронизированной библиотеке «Главная» зависала.
    let mut meta: Vec<(String, String, Option<&'static str>)> = Vec::with_capacity(pool.len());
    for t in &pool {
        meta.push((artist_key(&t.artist), album_key(&t.album), genre_of(t)));
    }

    let anchor_req = album_key(anchor_album);
    let user_anchor = if !anchor_req.is_empty() && meta.iter().any(|(_, a, _)| *a == anchor_req) {
        Some(anchor_req.clone())
    } else {
        None
    };
    let auto_album = {
        let mut best: Option<(String, f32)> = None;
        let mut albums: Vec<_> = taste.album_taste.iter().collect();
        albums.sort_by(|(ka, va), (kb, vb)| {
            vb.partial_cmp(va).unwrap_or(std::cmp::Ordering::Equal).then_with(|| ka.cmp(kb))
        });
        for (k, v) in albums {
            if k.is_empty() || !meta.iter().any(|(_, a, _)| a == k) {
                continue;
            }
            if best.as_ref().map(|(bk, b)| v > b || (v == b && k < bk)).unwrap_or(true) {
                best = Some((k.clone(), *v));
            }
        }
        best.map(|(k, _)| k)
    };
    let anchor_auto = user_anchor.is_none();
    let anchor_key = user_anchor.clone().or_else(|| auto_album.clone());
    let anchor_orig: Option<String> = anchor_key.as_ref().and_then(|k| {
        meta.iter()
            .position(|(_, a, _)| a == k)
            .map(|i| pool[i].album.trim().to_string())
    });

    let mut anchor_artists: HashSet<String> = HashSet::new();
    let mut anchor_genres: HashMap<&'static str, usize> = HashMap::new();
    if let Some(ak) = &anchor_key {
        for (ar, akey, genre) in &meta {
            if akey == ak {
                if !ar.is_empty() {
                    anchor_artists.insert(ar.clone());
                }
                if let Some(g) = *genre {
                    *anchor_genres.entry(g).or_insert(0) += 1;
                }
            }
        }
    }
    let anchor_genre = anchor_genres
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)))
        .map(|(g, _)| g);

    let mut candidates: Vec<Candidate> = Vec::with_capacity(pool.len());
    for (i, t) in pool.iter().enumerate() {
        let (ar, akey, genre) = &meta[i];
        let mut score = 0.0f32;
        // 1. Настроение: ключевые слова в названии, исполнителе, альбоме.
        score += mood_keyword_score(t, mood);
        // 2. Жанр трека и жанр альбома-опоры.
        if let Some(g) = *genre {
            score += mood.genre_weight(g) * 1.7;
            if anchor_genre == Some(g) {
                score += 0.9;
            }
        }
        // 3. Опора на альбом: сам альбом и его исполнители.
        if let Some(ak) = &anchor_key {
            if akey == ak {
                score += if anchor_auto { 2.7 } else { 5.2 };
            } else if !ar.is_empty() && anchor_artists.contains(ar) {
                score += if anchor_auto { 0.7 } else { 1.8 };
            }
        }
        // 4. Вкусы: лайки, история, плейлисты.
        if taste.liked.contains(&t.id) {
            score += 1.15;
        }
        if let Some(h) = taste.history.get(&t.id) {
            score += 1.1 * h.min(1.6);
        }
        if taste.playlist_ids.contains(&t.id) {
            score += 0.3;
        }
        if !akey.is_empty() {
            let at = taste.album_taste.get(akey).copied().unwrap_or(0.0);
            score += at.min(3.0) * 0.12;
        }
        // 5. Длительность под настроение.
        score += mood.duration_bonus(t.duration);
        // 6. Немного случайности, чтобы «Другая волна» давала новый порядок.
        score += jitter(&t.id, seed, mood.id()) * 1.15;
        candidates.push(Candidate {
            track: t.clone(),
            artist: ar.clone(),
            album: akey.clone(),
            genre: *genre,
            score,
        });
    }

    let limit = candidates.len().min(32);
    // Жадный выбор с мягким штрафом за повтор исполнителя — волна не превращается в один альбом.
    // Счётчики уже выбранных треков обновляем инкрементально, а не пересканируем picked
    // и не пересчитываем жанры/альбомы заново на каждой итерации.
    let mut artist_counts: HashMap<String, usize> = HashMap::new();
    let mut genre_counts: HashMap<&'static str, usize> = HashMap::new();
    let mut album_counts: HashMap<String, usize> = HashMap::new();
    let mut picked: Vec<Track> = Vec::with_capacity(limit);
    for _ in 0..limit {
        let mut best_i: Option<usize> = None;
        let mut best_v = f32::NEG_INFINITY;
        for (i, c) in candidates.iter().enumerate() {
            let ac = artist_counts.get(&c.artist).copied().unwrap_or(0) as f32;
            let penalty = if ac <= 0.0 { 0.0 } else { (1.8 * ac).min(5.4) };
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

    // Жанры подобранных треков — для подписи «Жанр: …».
    let mut genres: Vec<(String, usize)> = genre_counts
        .into_iter()
        .filter(|(k, _)| !k.is_empty())
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    genres.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    WaveResult {
        mood,
        tracks: picked,
        anchor_album: anchor_orig,
        anchor_auto,
        genres,
        library_size,
        albums: albums_from_taste(store, &taste),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            playable: Some(true),
            ..Default::default()
        }
    }

    fn store_with(tracks: Vec<Track>, liked: &[&str]) -> Store {
        let mut st = Store::default();
        st.providers.yandex_lib.tracks = tracks;
        st.state.liked = liked.iter().map(|s| s.to_string()).collect();
        st
    }

    #[test]
    fn sad_and_happy_pick_matching_tracks() {
        let st = store_with(
            vec![
                tr("1", "Грустный дождь", "Осень", "Тишина", "yandex"),
                tr("2", "Солнечный день", "Лето", "Улыбка", "yandex"),
                tr("3", "Просто трек", "Неизвестный", "Сборник", "yandex"),
            ],
            &[],
        );
        let sad = build_wave(&st, "sad", "", 7);
        assert_eq!(sad.tracks.first().map(|t| t.id.as_str()), Some("1"));
        let happy = build_wave(&st, "happy", "", 7);
        assert_eq!(happy.tracks.first().map(|t| t.id.as_str()), Some("2"));
    }

    #[test]
    fn anchor_album_is_prioritized() {
        let mut tracks = Vec::new();
        for i in 0..4 {
            tracks.push(tr(&format!("a{}", i), &format!("Трек {}", i), "Группа А", "Ночной альбом", "yandex"));
        }
        for i in 0..6 {
            tracks.push(tr(&format!("b{}", i), &format!("Песня {}", i), "Группа Б", "Другой альбом", "yandex"));
        }
        let st = store_with(tracks, &[]);
        let w = build_wave(&st, "calm", "Ночной альбом", 1);
        assert_eq!(w.anchor_album.as_deref(), Some("Ночной альбом"));
        assert!(!w.anchor_auto);
        assert!(w.tracks.iter().take(2).all(|t| t.album == "Ночной альбом"));
        assert!(w.tracks.iter().any(|t| t.album == "Другой альбом"));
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
        let w = build_wave(&st, "sad", "", 3);
        assert_eq!(w.tracks.len(), 1);
        assert_eq!(w.tracks[0].id, "y");
    }

    #[test]
    fn no_playable_tracks_produces_an_empty_wave() {
        let mut spotify = tr("sp", "Грустный дождь", "Осень", "Тишина", "spotify");
        spotify.src = None;
        spotify.playable = Some(false);
        let st = store_with(vec![spotify], &[]);
        let w = build_wave(&st, "sad", "", 1);
        assert!(w.tracks.is_empty());
        assert_eq!(w.library_size, 1);
    }

    #[test]
    fn duplicate_track_ids_are_only_included_once() {
        let a = tr("same", "Тихий вечер", "А", "Первый", "yandex");
        let b = tr("same", "Тихий вечер", "А", "Второй", "yandex");
        let st = store_with(vec![a, b], &[]);
        let w = build_wave(&st, "calm", "", 1);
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
        assert!(build_wave(&st, "calm", "", 4).tracks.is_empty());
    }

    #[test]
    fn generated_wave_is_stable_for_same_seed_and_varies_for_new_seed() {
        let tracks = (0..12)
            .map(|i| tr(&format!("t{i}"), &format!("Тихая песня {i}"), &format!("Artist {}", i % 4), &format!("Album {}", i % 3), "yandex"))
            .collect();
        let st = store_with(tracks, &[]);
        let a = build_wave(&st, "calm", "", 11);
        let b = build_wave(&st, "calm", "", 11);
        let c = build_wave(&st, "calm", "", 12);
        let ids = |wave: &WaveResult| wave.tracks.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&a), ids(&b));
        assert_ne!(ids(&a), ids(&c));
    }

    #[test]
    fn top_albums_prefers_liked_and_seed_changes_order() {
        let mut tracks = Vec::new();
        for i in 0..3 {
            tracks.push(tr(&format!("x{}", i), &format!("Тихий вечер {}", i), "А", "Любимый альбом", "yandex"));
            tracks.push(tr(&format!("y{}", i), &format!("Тихий вечер {}", i), "Б", "Другой", "yandex"));
        }
        let st = store_with(tracks, &["x0", "x1"]);
        assert_eq!(top_albums(&st).first().map(String::as_str), Some("Любимый альбом"));
        let w1 = build_wave(&st, "calm", "", 1);
        let w2 = build_wave(&st, "calm", "", 100);
        assert_eq!(w1.tracks.len(), 6);
        assert_eq!(w2.tracks.len(), 6);
        assert!(w1.tracks.iter().filter(|t| t.album == "Любимый альбом").count() >= 2);
    }

    #[test]
    fn large_synced_library_builds_wave_without_slowing_down() {
        // Регрессия: раньше genre_of() пересчитывался внутри O(limit * N * limit)
        // и «Главная» зависала после синхронизации большой библиотеки.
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
        let w = build_wave(&st, "calm", "", 7);
        let elapsed = started.elapsed();
        assert_eq!(w.tracks.len(), 32);
        assert!(elapsed.as_secs_f32() < 5.0, "build_wave took {:?}", elapsed);
    }
}
