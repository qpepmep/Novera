//! Интерфейс Tishora на egui/eframe — нативное окно без WebView.
//! Оформление повторяет Minimal-интерфейс веб-версии: те же палитры, отступы, карточки и плеер.

use crate::api;
use crate::discord;
use crate::player::{AudioCmd, AudioHandle, Playback, State as PlayState};
use crate::store::*;
use crate::theme::{self, alpha, hex, mix, opaque, Palette};
use crate::wave;
use eframe::egui;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Id, Key, Label, Layout, Margin, Order, Pos2, ProgressBar, Rect, Response, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui, ViewportCommand,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const PROV_IDS: [&str; 3] = ["yandex", "vk", "spotify"];

fn prov_name(id: &str) -> &'static str {
    match id {
        "yandex" => "Яндекс Музыка",
        "vk" => "VK Музыка",
        "spotify" => "Spotify",
        _ => "Сервис",
    }
}

fn prov_desc(id: &str) -> &'static str {
    match id {
        "yandex" => "Вход через Яндекс ID по коду. Треки играют по подписке Яндекс Плюс, без неё доступен предпросмотр.",
        "vk" => "Войдите через VK в браузере и вставьте ссылку после входа или токен. Каталог VK Музыки поддерживается современными токенами.",
        _ => "Личное приложение Spotify: укажите Client ID из Developer Dashboard и войдите в браузере. Играют 30-секундные превью.",
    }
}

const LOGO_YANDEX: &[u8] = include_bytes!("../../assets/logo-yandex.png");
const LOGO_VK: &[u8] = include_bytes!("../../assets/logo-vk.png");
const LOGO_SPOTIFY: &[u8] = include_bytes!("../../assets/logo-spotify.png");
const LOGO_APP: &[u8] = include_bytes!("../../icon.png");

pub struct Rel {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub changes: &'static [&'static str],
}

/// История версий в новом порядке: текущая 0.2.0, прежние выпуски — 0.1.x и 0.0.x с припиской «бета».
pub const CHANGELOG: &[Rel] = &[
    Rel {
        version: "0.2.0",
        date: "25 декабря 2026",
        title: "Единая версия для Windows и Android",
        summary: "Tishora выходит на Android, а Windows-версия получает тот же номер 0.2.0: оба приложения развиваются вместе, а каталоги сервисов, «Моя волна» и локальные файлы работают на обеих платформах.",
        changes: &[
            "Нативное приложение для Android (Kotlin, Jetpack Compose, Media3): Яндекс Музыка, VK Музыка, Spotify и локальные файлы в одном плеере.",
            "«Моя волна», поиск по сервисам и локальной библиотеке, медиатека, любимые треки, история и собственные плейлисты — на телефоне и на компьютере.",
            "В Android-версии: импорт аудиофайлов через системный диалог, уведомление с управлением воспроизведением, таймер сна и настройки внешнего вида.",
            "Windows-версия 0.2.0 сохраняет все возможности 0.1.8 (включая ВК Микс, Discord Rich Presence и Liquid Glass) и получает общий с Android номер версии.",
            "Автообновление Windows-версии предлагает 0.2.0 в один клик; в «Настройках» появилась кнопка перехода на сайт Tishora.",
        ],
    },
    Rel {
        version: "0.1.8",
        date: "25 декабря 2026",
        title: "ВК Микс: настоящий поток и свои настройки",
        summary: "«ВК Микс» загружает поток рекомендаций ВКонтакте и продолжает его по мере воспроизведения; настройки Яндекс-волны и ВК Микса не смешиваются.",
        changes: &[
            "Поток ВК Микса: стартовая подборка и следующие партии треков подгружаются автоматически, когда очередь подходит к концу.",
            "Настроение, узнаваемость и язык ВК Микса берутся из ВКонтакте; выбранные параметры сохраняются и применяются при запуске.",
            "ВК Микс фильтрует поток по выбранному жанру и не смешивает его с плейлистами.",
            "У Яндекс-волны свои жанр, характер и язык, у ВК Микса — настройки ВК и собственный жанр; при смене сервиса показываются только настройки выбранной волны.",
        ],
    },
    Rel {
        version: "0.1.7",
        date: "24 декабря 2026",
        title: "Значок Tishora вернулся",
        summary: "Исправлен логотип приложения и встроен новый серебристый значок Tishora для окна, Проводника и Диспетчера задач.",
        changes: &[
            "Исправлена загрузка логотипа: в 0.1.6 файл icon.png был SVG с расширением PNG, поэтому значок не отображался в программе.",
            "Новый серебристый логотип Tishora с эффектом жидкого стекла используется в интерфейсе, окне и значке приложения.",
            "Значок Tishora.exe встроен в исполняемый файл и отображается в Проводнике, на панели задач и в Диспетчере задач.",
            "Discord Rich Presence и остальные возможности версии 0.1.6 сохранены.",
        ],
    },
    Rel {
        version: "0.1.6",
        date: "24 декабря 2026",
        title: "Discord Rich Presence",
        summary: "Текущий трек, исполнитель, прогресс и кнопка «Открыть трек» теперь могут отображаться в статусе Discord.",
        changes: &[
            "Discord Rich Presence включается в настройках; по умолчанию используется встроенное приложение Tishora Media.",
            "Application ID можно оставить пустым или указать ID собственного приложения из Discord Developer Portal.",
            "Статус обновляется при смене трека, паузе и перемотке, показывает прогресс и кнопку «Открыть трек» для треков со ссылкой.",
            "При остановке воспроизведения статус очищается, а при запуске или перезапуске Discord подключение восстанавливается автоматически.",
            "Настройка выключена по умолчанию; существующие параметры Tishora сохраняются при обновлении.",
        ],
    },
    Rel {
        version: "0.1.5",
        date: "24 декабря 2026",
        title: "Liquid Glass и тёмная тема",
        summary: "Добавлены настраиваемое Liquid Glass, тёмная тема, рекомендации сервисов, поиск по типам каталога и сгруппированные плейлисты.",
        changes: &[
            "Liquid Glass: 10 цветов акцента и вариант «Стандарт», который использует акцент текущей темы.",
            "Матовость и сила размытия настраиваются отдельно и сохраняются в пользовательских настройках.",
            "Тёмная тема работает как с обычным непрозрачным оформлением, так и с Liquid Glass; тёмное стекло получает глубокие панели и мягкое синее свечение.",
            "Убраны светлая обводка стеклянных панелей и системная рамка Windows.",
            "Подбор треков «Моей волной» ускорен для больших синхронизированных библиотек.",
            "«Моя волна» получает рекомендации из API подключённых сервисов и может добавить треки вне локальной библиотеки.",
            "Поиск группирует треки, исполнителей, альбомы и плейлисты, кэшируя ответы.",
            "Синхронизация загружает плейлисты и их треки постранично; группы плейлистов сворачиваются, добавлены сервисные коллекции «Понравилось».",
            "Настройки сохраняются при обновлении и получают безопасные значения по умолчанию.",
        ],
    },
    Rel {
        version: "0.1.4",
        date: "23 декабря 2026",
        title: "Исправления поиска и «Моей волны»",
        summary: "Внешний поиск теперь можно запускать из каталога, алгоритм «Моей волны» лучше справляется с повторами и пустыми результатами, а уведомление об обновлении подсказывает новую версию.",
        changes: &[
            "Результаты поиска VK без готовой ссылки на поток больше не скрываются: ссылка запрашивается при запуске воспроизведения.",
            "Найденный во внешнем каталоге трек можно поставить в очередь и включить; устаревшие ответы на предыдущий поисковый запрос не подменяют новые результаты.",
            "«Моя волна» исключает дубликаты и непроигрываемые треки, стабильнее выбирает альбом-опору и лучше чередует исполнителей и альбомы.",
            "Вход VK использует актуальный OAuth-домен oauth.vk.ru.",
            "При выходе обновления появляется уведомление «Обновить до X.Y.Z» и постоянная кнопка в заголовке.",
        ],
    },
    Rel {
        version: "0.1.3",
        date: "23 декабря 2026",
        title: "Нативное приложение на Rust",
        summary: "Tishora переписана на Rust: то же окно без WebView, заметно меньше нагрузки на процессор и память, а сервисы, темы и любимые треки остались на месте. На главной появились анимации и «Моя волна», а темы теперь меняют палитру всего интерфейса.",
        changes: &[
            "Приложение для Windows теперь нативное: Rust и egui вместо WebView2 — окно открывается быстрее и почти не нагружает систему.",
            "«Моя волна» на главной: выберите настроение — спокойная, грустная, весёлая, бодрая, для сна, в дорогу, романтическая или фокус — и альбом-опору, а Tishora подберёт треки по жанрам и вашим вкусам.",
            "Анимации на главной и в плеере: парящая обложка с орбитами, живые линии «Волны», плавное появление блоков, а кнопки «Назад», «Play/Pause» и «Вперёд» отзываются на наведение, нажатие и загрузку.",
            "Логотипы Яндекс Музыки, VK Музыки и Spotify в карточках сервисов и на сайте — узнаваемые знаки вместо букв.",
            "Первый запуск сам переносит входы, плейлисты, лайки, историю и настройки из прошлой версии Tishora.",
            "Все 8 тем меняют не только акцент, но и фон, панели и границы, плавно перетекая друг в друга при переключении.",
            "Автообновление проверяет новые выпуски на GitHub и ставит их в один клик.",
        ],
    },
    Rel {
        version: "0.1.2-бета",
        date: "22 декабря 2026",
        title: "Новое имя и логотип — Tishora (бывшая 2.0.0)",
        summary: "Плеер сменил имя на Tishora и получил новый логотип: белая буква «T» с двумя орбитальными росчерками. Сохранённые данные переезжают автоматически.",
        changes: &[
            "Tishora — новое имя плеера и новый логотип на тёмном скруглённом квадрате.",
            "Входы в сервисы, плейлисты, лайки, история и настройки переносятся со старого имени автоматически.",
            "Файл приложения называется Tishora.exe, автообновление продолжает работать.",
            "Ошибки Spotify объясняются простыми словами: Premium у владельца приложения и User Management до 5 аккаунтов.",
        ],
    },
    Rel {
        version: "0.1.1-бета",
        date: "22 декабря 2026",
        title: "Spotify в отдельном окне (бывшая 1.3.0)",
        summary: "Spotify подключается в отдельном окне входа и импортирует библиотеку глубже, а SoundCloud убран: сервис закрыл сторонним плеерам доступ к API.",
        changes: &[
            "Вход через Spotify в отдельном окне, токен продлевается автоматически.",
            "До 300 любимых треков и до 200 треков из каждого плейлиста; играют 30-секундные превью.",
            "SoundCloud удалён — остались три сервиса, которые подключаются по-настоящему.",
        ],
    },
    Rel {
        version: "0.1.0-бета",
        date: "22 декабря 2026",
        title: "Обновление в один клик (бывшая 1.2.0)",
        summary: "Приложение само проверяет выход новых версий и показывает кнопку «Обновить до …».",
        changes: &[
            "Кнопка «Обновить до …» скачивает обновление, проверяет файл и перезапускает плеер.",
            "Проверка обновлений при запуске и раз в несколько часов.",
            "Страница «Что нового» и раздел обновлений в настройках.",
        ],
    },
    Rel {
        version: "0.0.4-бета",
        date: "22 декабря 2026",
        title: "Вход через VK снова работает (бывшая 1.1.2)",
        summary: "VK обновил страницу входа: Tishora научилась принимать ссылку после входа и токен.",
        changes: &[
            "Вход через VK в браузере и вставка ссылки после входа или токена.",
            "Современные токены VK открывают каталог VK Музыки.",
        ],
    },
    Rel {
        version: "0.0.3-бета",
        date: "22 декабря 2026",
        title: "Вход через VK в один клик (бывшая 1.1.1)",
        summary: "VK Музыка подключается кнопкой «Войти через VK».",
        changes: &["Кнопка входа через VK и импорт библиотеки VK Музыки."],
    },
    Rel {
        version: "0.0.2-бета",
        date: "22 декабря 2026",
        title: "Плеер без лишнего (бывшая 1.1.0)",
        summary: "Спокойный минималистичный интерфейс, 8 тем и визуализаторы.",
        changes: &["8 тем оформления, визуализаторы, эквалайзер и боковая панель."],
    },
    Rel {
        version: "0.0.1-бета",
        date: "21 декабря 2026",
        title: "Первый выпуск (бывшая 1.0.0)",
        summary: "Первый выпуск плеера: Яндекс Музыка, локальные файлы, темы.",
        changes: &["Яндекс Музыка по коду устройства, локальные файлы, поиск и очередь."],
    },
];

pub fn viewport_builder() -> egui::ViewportBuilder {
    let mut vb = egui::ViewportBuilder::default()
        .with_title("Tishora")
        .with_inner_size([1240.0, 800.0])
        .with_min_inner_size([980.0, 640.0])
        .with_decorations(false)
        .with_transparent(true);
    if let Ok(img) = image::load_from_memory(include_bytes!("../../icon.png")) {
        let img = img.to_rgba8();
        let (w, h) = img.dimensions();
        vb = vb.with_icon(egui::IconData { rgba: img.into_raw(), width: w, height: h });
    }
    vb
}

fn palette_for_state(state: &AppState) -> Palette {
    let mut base = theme::palette(&state.theme);
    if state.dark_mode {
        base = theme::dark_variant(base);
    }
    if state.liquid_glass {
        theme::liquid_glass(base, state.glass_color, state.glass_matte, state.glass_blur)
    } else {
        base
    }
}

fn palette_key(state: &AppState) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}",
        state.theme,
        u8::from(state.liquid_glass),
        u8::from(state.dark_mode),
        state.glass_color.min(10),
        state.glass_matte.min(100),
        state.glass_blur.min(100)
    )
}

fn glass_shadow(pal: &Palette) -> egui::Shadow {
    if pal.bg.a() < 255 {
        egui::Shadow {
            offset: [0, 7],
            blur: 22,
            spread: 1,
            color: alpha(Color32::BLACK, 0.30),
        }
    } else {
        egui::Shadow::NONE
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Home,
    Wave,
    Search,
    Library,
    Liked,
    Recent,
    Local,
    Services,
    Versions,
    Settings,
}

#[derive(Clone)]
enum Resolved {
    Url { cache_key: String, url: String, preview: bool },
    File { path: String },
}

enum SyncCfg {
    Yandex(YandexCfg),
    Spotify(SpotifyCfg),
}

enum Msg {
    Synced { provider: &'static str, result: Result<api::Imported, String>, cfg: Option<SyncCfg> },
    Search(String, &'static str, Result<api::CatalogSearch, String>),
    WaveLoaded(&'static str, Result<Vec<Track>, String>),
    VkMixStarted {
        result: Result<(Vec<api::VkMixCategory>, api::VkMixOptions, Vec<Track>), String>,
        cfg: VkCfg,
    },
    VkMixBatch {
        result: Result<Vec<Track>, String>,
        cfg: VkCfg,
    },
    RotorSession { result: Result<api::YandexWaveSession, String>, cfg: YandexCfg },
    RotorBatch { result: Result<api::YandexWaveBatch, String>, cfg: YandexCfg },
    RotorFeedback(YandexCfg),
    PlayReady(String, Result<Resolved, String>),
    Cover(String, Result<Vec<u8>, String>),
    YandexCode { user_code: String, url: String },
    YandexDone(Result<YandexCfg, String>),
    SpotifyDone(Result<SpotifyCfg, String>),
    UpdateChecked(Result<Option<api::UpdateInfo>, String>),
    UpdateDownloaded(Result<PathBuf, String>),
}

struct YandexLoginUi {
    user_code: String,
    url: String,
}

#[derive(Default)]
struct UpdateUi {
    checking: bool,
    info: Option<api::UpdateInfo>,
    error: Option<String>,
    downloading: bool,
    download_error: Option<String>,
    manual: bool,
    last_checked: Option<Instant>,
}

#[derive(Default)]
struct SearchUi {
    groups: Vec<(&'static str, api::CatalogSearch)>,
    errors: Vec<(&'static str, String)>,
    in_flight: usize,
    finished: bool,
}

type DiscordSig = (
    bool,
    String,
    Option<(String, String, String, String, Option<String>)>,
    PlayState,
    i64,
    i64,
);

pub struct TishoraApp {
    store: Store,
    pal: Palette,
    audio: AudioHandle,
    play: Playback,
    last_finished_seq: u64,
    view: View,
    open_playlist: Option<Playlist>,
    nav_back: Vec<(View, Option<Playlist>)>,
    nav_fwd: Vec<(View, Option<Playlist>)>,
    now_playing: bool,
    queue_open: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    logo: TextureHandle,
    logos: HashMap<&'static str, TextureHandle>,
    covers: HashMap<String, TextureHandle>,
    cover_pending: HashSet<String>,
    query: String,
    last_query: String,
    search_pending: Option<Instant>,
    search: SearchUi,
    search_cache: HashMap<String, (Instant, api::CatalogSearch)>,
    discord: discord::DiscordRpc,
    discord_sig: Option<DiscordSig>,
    catalog_tracks: HashMap<String, Track>,
    current_id: Option<String>,
    pending_play: Option<String>,
    queue: Vec<String>,
    queue_index: usize,
    yandex_login: Option<YandexLoginUi>,
    yandex_stop: Arc<AtomicBool>,
    spotify_stop: Arc<AtomicBool>,
    spotify_logging: bool,
    vk_input: String,
    spotify_input: String,
    syncing: HashSet<&'static str>,
    last_sync_msg: HashMap<&'static str, String>,
    update: UpdateUi,
    update_dialog: bool,
    update_progress: Arc<AtomicU64>,
    next_update_check: Instant,
    toast: Option<(String, Instant)>,
    startup_done: bool,
    /// Время входа на главную — для плавного появления блоков.
    home_enter: Instant,
    /// Плавная смена темы: откуда, куда и когда начали.
    theme_target: String,
    theme_from: Palette,
    theme_start: Option<Instant>,
    /// Кэш «Моей волны»: пересобирается при смене настроения, альбома, библиотеки или seed.
    wave: Option<wave::WaveResult>,
    wave_key: String,
    wave_seed: u64,
    /// Кэш рекомендаций сервисов (отдельно от локальной библиотеки).
    remote_wave: HashMap<&'static str, Vec<Track>>,
    wave_loading: HashSet<&'static str>,
    wave_errors: HashMap<&'static str, String>,
    rotor_session: Option<api::YandexWaveSession>,
    rotor_loading: bool,
    rotor_batch_loading: bool,
    rotor_seen: HashSet<String>,
    rotor_batches: HashMap<String, String>,
    vk_mix_settings: Vec<api::VkMixCategory>,
    vk_mix_seen: HashSet<String>,
    vk_mix_batch_loading: bool,
    vk_mix_exhausted: bool,
    wave_queue_active: bool,
    collapsed_playlist_groups: HashSet<&'static str>,
    /// Импульсы анимаций кнопок «назад», Play/Pause и «вперёд».
    pulse_prev: Option<Instant>,
    pulse_next: Option<Instant>,
    pulse_play: Option<Instant>,
}

fn tex_from_png(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
    Some(ctx.load_texture(name, ci, TextureOptions::LINEAR))
}

/// Настраивает системный материал и скругляет углы окна средствами Windows 11 (DWM).
fn enable_rounded_window(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if let Ok(handle) = cc.window_handle() {
        if let RawWindowHandle::Win32(w) = handle.as_raw() {
            let hwnd = w.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            let pref: i32 = windows_sys::Win32::Graphics::Dwm::DWMWCP_ROUND;
            unsafe {
                windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                    hwnd,
                    windows_sys::Win32::Graphics::Dwm::DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                    &pref as *const i32 as *const core::ffi::c_void,
                    core::mem::size_of::<i32>() as u32,
                );
                // Acrylic-подложка видна только там, где egui рисует полупрозрачные цвета.
                // В обычной теме палитра остаётся полностью непрозрачной.
                let backdrop: i32 = windows_sys::Win32::Graphics::Dwm::DWMSBT_TRANSIENTWINDOW;
                windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                    hwnd,
                    windows_sys::Win32::Graphics::Dwm::DWMWA_SYSTEMBACKDROP_TYPE as u32,
                    &backdrop as *const i32 as *const core::ffi::c_void,
                    core::mem::size_of::<i32>() as u32,
                );
                // Убираем светлую системную рамку вокруг окна: на тёмном стекле она
                // выглядела как белая обводка по краям и углам.
                let no_border: u32 = windows_sys::Win32::Graphics::Dwm::DWMWA_COLOR_NONE;
                windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                    hwnd,
                    windows_sys::Win32::Graphics::Dwm::DWMWA_BORDER_COLOR as u32,
                    &no_border as *const u32 as *const core::ffi::c_void,
                    core::mem::size_of::<u32>() as u32,
                );
            }
        }
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Прогресс импульса кнопки: 0 в момент нажатия → 1 через 0.45 с.
fn pulse_progress(p: Option<Instant>, secs: f32) -> f32 {
    match p {
        Some(t) => (t.elapsed().as_secs_f32() / secs).clamp(0.0, 1.0),
        None => 1.0,
    }
}

/// Анимированный эквалайзер из трёх полосок. Если музыка не играет — полоски замирают.
fn draw_eq_bars(p: &egui::Painter, center: Pos2, time: f64, active: bool, color: Color32, w: f32, h: f32) {
    let heights: [f32; 3] = if active {
        let t = time as f32;
        [
            0.42 + 0.36 * (t * 5.1).sin().abs(),
            0.55 + 0.45 * (t * 6.7 + 1.3).sin().abs(),
            0.38 + 0.40 * (t * 4.3 + 2.4).sin().abs(),
        ]
    } else {
        [0.55, 0.95, 0.65]
    };
    let bw = (w * 0.26).max(2.0);
    let gap = (w - bw * 3.0) / 2.0;
    let x0 = center.x - w * 0.5;
    for (i, k) in heights.iter().enumerate() {
        let bh = (h * k).max(2.0);
        let x = x0 + i as f32 * (bw + gap);
        p.rect_filled(
            Rect::from_min_max(pos2(x, center.y - bh * 0.5), pos2(x + bw, center.y + bh * 0.5)),
            CornerRadius::same(1),
            color,
        );
    }
}

/// Дуга окружности (для прогресса и спиннера загрузки).
fn stroke_arc(p: &egui::Painter, c: Pos2, radius: f32, start: f32, span: f32, stroke: Stroke) {
    let segs = ((span.abs() * radius) / 3.0).ceil().clamp(8.0, 96.0) as usize;
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let a = start + span * i as f32 / segs as f32;
        pts.push(pos2(c.x + radius * a.cos(), c.y + radius * a.sin()));
    }
    // Единая ломаная без стыков — кольцо прогресса выглядит гладким, а не «бусинами».
    p.add(egui::Shape::line(pts, stroke));
}

/// Анимированная волна из нескольких синусоид для карточки «Моя волна».
fn draw_wave_lines(p: &egui::Painter, rect: Rect, pal: &Palette, time: f64, energy: f32) {
    let phases = [0.0f32, 1.7, 3.4];
    let amps = [1.0f32, 0.72, 0.5];
    let cols = [
        alpha(pal.accent, 0.85),
        alpha(pal.accent2, 0.65),
        alpha(pal.accent, 0.40),
    ];
    let mid = rect.center().y;
    let n = 56usize;
    for k in 0..3 {
        let amp = rect.height() * 0.30 * amps[k] * (0.72 + 0.28 * energy);
        let freq = 1.0 + k as f32 * 0.35;
        let speed = 1.25 + k as f32 * 0.3;
        let phase = time as f32 * speed + phases[k];
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let f = i as f32 / n as f32;
            let x = rect.left() + rect.width() * f;
            let env = (f * std::f32::consts::PI).sin().powf(0.7);
            let y = mid
                + (f * std::f32::consts::TAU * freq + phase).sin() * amp * env
                + (f * std::f32::consts::TAU * 2.3 * freq - phase * 0.6).sin() * amp * 0.22 * env;
            pts.push(pos2(x, y));
        }
        p.add(egui::Shape::line(pts, Stroke::new(1.7 - k as f32 * 0.25, cols[k])));
    }
}

#[derive(Clone, Copy, PartialEq)]
enum TKind {
    Prev,
    Next,
    Play,
}

/// Кнопка управления воспроизведением с анимациями: плавное наведение, отклик на нажатие,
/// импульс-кольцо, перетекание Play↔Pause, вращающийся индикатор загрузки и дуга прогресса.
fn transport_button(
    ui: &mut Ui,
    pal: &Palette,
    id: Id,
    center: Pos2,
    radius: f32,
    kind: TKind,
    playing: bool,
    loading: bool,
    progress: f32,
    pulse: Option<Instant>,
) -> Response {
    let ctx = ui.ctx().clone();
    let hit_r = radius + 7.0;
    let hit = Rect::from_center_size(center, vec2(hit_r * 2.0, hit_r * 2.0));
    let resp = ui.interact(hit, id, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let time = ctx.input(|i| i.time) as f32;
    let hov = ctx.animate_bool_with_time(id.with("hv"), resp.hovered(), 0.18);
    let press = if resp.is_pointer_button_down_on() { 0.92 } else { 1.0 };
    let pa = pulse_progress(pulse, 0.45);
    let bounce = if pa < 1.0 { (std::f32::consts::PI * pa).sin() } else { 0.0 };

    // Импульс-кольцо после нажатия.
    if pa < 1.0 {
        let rr = radius * (1.05 + 0.55 * pa);
        let col = alpha(pal.accent, 0.42 * (1.0 - pa));
        stroke_arc(p, center, rr, 0.0, std::f32::consts::TAU - 0.001, Stroke::new(2.0 * (1.0 - pa) + 0.4, col));
    }

    match kind {
        TKind::Play => {
            let r = radius * (1.0 + 0.035 * hov) * press * (1.0 + 0.06 * bounce);
            if loading {
                p.circle_filled(center, r, alpha(pal.accent, 0.14));
                p.circle_stroke(center, r, Stroke::new(1.5, alpha(pal.accent, 0.25)));
                let start = time * 4.6;
                stroke_arc(p, center, r + 4.5, start, 1.9, Stroke::new(2.8, pal.accent));
                icon(p, center, r * 0.78, IC_PAUSE, pal.accent);
            } else {
                // Плавное перетекание Play ↔ Pause.
                let t = ctx.animate_bool_with_time(id.with("pp"), playing, 0.22);
                let morph = 4.0 * t * (1.0 - t); // 0 → 1 → 0
                // Иконка Play/Pause рисуется цветом, контрастным заливке (opaque, а не
                // полупрозрачный pal.bg из Liquid Glass — иначе значок исчезал на круге).
                let play_fg = opaque(pal.bg);
                let circle_fill = mix(pal.text, mix(pal.text, play_fg, 0.14), hov);
                // Мягкое свечение при наведении.
                if hov > 0.01 {
                    p.circle_filled(center, r + 5.0 + 2.0 * hov, alpha(pal.text, 0.07 * hov));
                }
                p.circle_filled(center, r, circle_fill);
                // Тонкая дуга прогресса вокруг кнопки во время воспроизведения.
                if playing && !loading {
                    let ring_r = radius + 6.0;
                    stroke_arc(p, center, ring_r, 0.0, std::f32::consts::TAU - 0.001, Stroke::new(2.0, alpha(pal.text, 0.10)));
                    if progress > 0.002 {
                        let start = -std::f32::consts::FRAC_PI_2;
                        stroke_arc(p, center, ring_r, start, std::f32::consts::TAU * progress.clamp(0.0, 1.0), Stroke::new(2.2, pal.accent));
                    }
                }
                let base_pause = radius * 0.80 * (1.0 + 0.13 * morph);
                let base_play = radius * 0.82 * (1.0 + 0.13 * morph);
                if t < 0.995 {
                    let col = alpha(play_fg, 1.0 - t);
                    let off = vec2(1.2 * radius / 19.0, 0.0);
                    icon(p, center + off, base_play, IC_PLAY, col);
                }
                if t > 0.005 {
                    let col = alpha(play_fg, t);
                    icon(p, center, base_pause, IC_PAUSE, col);
                }
            }
        }
        TKind::Prev | TKind::Next => {
            let r = radius * (1.0 + 0.06 * hov) * press * (1.0 + 0.08 * bounce);
            if hov > 0.01 {
                p.circle_filled(center, r, alpha(pal.surface2, 0.92 * hov));
                p.circle_stroke(center, r, Stroke::new(1.0, alpha(pal.border_strong, 0.9 * hov)));
            }
            let col = mix(pal.text2, pal.text, hov);
            let dir = if kind == TKind::Prev { -1.0 } else { 1.0 };
            let nudge = dir * (2.6 * radius / 18.0) * bounce;
            let gs = radius * 0.88 * (1.0 + 0.08 * bounce);
            icon(p, center + vec2(nudge, 0.0), gs, if kind == TKind::Prev { IC_PREV } else { IC_NEXT }, col);
        }
    }
    resp
}

/// Мягкое радиальное свечение (градиент через Mesh) — для подсветки обложки и «Волны».
fn radial_glow(p: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    if radius <= 0.5 || color.a() == 0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    let segs = 40usize;
    for i in 0..=segs {
        let a = i as f32 / segs as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(pos2(center.x + radius * a.cos(), center.y + radius * a.sin()), Color32::TRANSPARENT);
    }
    for i in 0..segs {
        mesh.add_triangle(0, 1 + i as u32, 2 + i as u32);
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Тёмная приглушающая подложка ПОД панелями Liquid Glass: не даёт светлому
/// рабочему столу/окну «выбеливать» тёмное стекло (Acrylic просвечивает сквозь неё).
/// Рисуется в фоновом слое до панелей, поэтому не затемняет текст и виджеты.
fn glass_backdrop(ctx: &egui::Context, pal: &Palette) {
    let rect = ctx.screen_rect();
    if rect.is_positive() && pal.dark {
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(4, 6, 13, 200));
    }
}

/// Цветные световые блики ПОВЕРХ полупрозрачных панелей Liquid Glass (под окнами
/// и тостами): синее свечение справа сверху, мягкое свечение слева снизу и
/// плавный вертикальный блик сверху. Белой обводки/кромки здесь нет.
fn glass_backdrop_overlay(ctx: &egui::Context, pal: &Palette) {
    let rect = ctx.screen_rect();
    if !rect.is_positive() {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(Order::Middle, Id::new("glass-glow")));
    // В тёмном стекле синий блик справа сверху — главный цветовой акцент
    // (как на эталоне): он ярче и шире, чем в светлой теме.
    let (center_shift, radius_k, glow) = if pal.dark {
        (0.06, 0.62, 0.30)
    } else {
        (0.12, 0.62, 0.22)
    };
    radial_glow(
        &painter,
        pos2(rect.right() - rect.width() * center_shift, rect.top() + rect.height() * 0.08),
        rect.width() * radius_k,
        alpha(pal.accent, glow),
    );
    radial_glow(
        &painter,
        pos2(rect.left() + rect.width() * 0.10, rect.bottom() - rect.height() * 0.08),
        rect.width() * 0.48,
        alpha(pal.accent2, if pal.dark { 0.12 } else { 0.13 }),
    );
    // Мягкий вертикальный блик без прямоугольной границы: верх ярче,
    // к низу цвет плавно сходит в прозрачность.
    let sheen_bottom = rect.top() + (rect.height() * 0.34).min(250.0);
    let mut sheen = egui::Mesh::default();
    let top = alpha(Color32::WHITE, 0.035);
    sheen.colored_vertex(rect.left_top(), top);
    sheen.colored_vertex(rect.right_top(), top);
    sheen.colored_vertex(pos2(rect.right(), sheen_bottom), Color32::TRANSPARENT);
    sheen.colored_vertex(pos2(rect.left(), sheen_bottom), Color32::TRANSPARENT);
    sheen.add_triangle(0, 1, 2);
    sheen.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(sheen));
}

/// Раскладывает элементы разной ширины по строкам (как flex-wrap): (индекс, ширина).
fn flow_rows(widths: &[f32], max_w: f32, gap: f32) -> Vec<Vec<(usize, f32)>> {
    let mut rows: Vec<Vec<(usize, f32)>> = Vec::new();
    let mut cur: Vec<(usize, f32)> = Vec::new();
    let mut x = 0.0f32;
    for (i, w) in widths.iter().enumerate() {
        let w = *w;
        if !cur.is_empty() && x + w > max_w + 0.5 {
            rows.push(std::mem::take(&mut cur));
            x = 0.0;
        }
        cur.push((i, w));
        x += w + gap;
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    rows
}

impl TishoraApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        load_ui_fonts(ctx);
        enable_rounded_window(cc);

        let store = Store::load_or_migrate();
        let pal = palette_for_state(&store.state);
        let (tx, rx) = mpsc::channel();
        let audio = AudioHandle::spawn();
        let logo = tex_from_png(ctx, "tishora-logo", LOGO_APP).unwrap_or_else(|| {
            ctx.load_texture("empty", egui::ColorImage::new([2, 2], Color32::TRANSPARENT), TextureOptions::LINEAR)
        });
        let mut logos = HashMap::new();
        for (id, bytes) in [("yandex", LOGO_YANDEX), ("vk", LOGO_VK), ("spotify", LOGO_SPOTIFY)] {
            if let Some(t) = tex_from_png(ctx, &format!("logo-{}", id), bytes) {
                logos.insert(id, t);
            }
        }
        let volume = if store.state.muted { 0.0 } else { store.state.volume };
        audio.send(AudioCmd::SetVolume(volume));
        let queue = store.state.queue_ids.clone();
        let spotify_input = store.providers.spotify.client_id.clone();
        let theme_target = palette_key(&store.state);
        TishoraApp {
            store,
            pal,
            audio,
            play: Playback::default(),
            last_finished_seq: 0,
            view: View::Home,
            open_playlist: None,
            nav_back: Vec::new(),
            nav_fwd: Vec::new(),
            now_playing: false,
            queue_open: false,
            tx,
            rx,
            logo,
            logos,
            covers: HashMap::new(),
            cover_pending: HashSet::new(),
            query: String::new(),
            last_query: String::new(),
            search_pending: None,
            search: SearchUi::default(),
            search_cache: HashMap::new(),
            discord: discord::DiscordRpc::spawn(),
            discord_sig: None,
            catalog_tracks: HashMap::new(),
            current_id: None,
            pending_play: None,
            queue,
            queue_index: 0,
            yandex_login: None,
            yandex_stop: Arc::new(AtomicBool::new(false)),
            spotify_stop: Arc::new(AtomicBool::new(false)),
            spotify_logging: false,
            vk_input: String::new(),
            spotify_input,
            syncing: HashSet::new(),
            last_sync_msg: HashMap::new(),
            update: UpdateUi::default(),
            update_dialog: false,
            update_progress: Arc::new(AtomicU64::new(0)),
            next_update_check: Instant::now() + Duration::from_secs(2),
            toast: None,
            startup_done: false,
            home_enter: Instant::now(),
            theme_target,
            theme_from: pal,
            theme_start: None,
            wave: None,
            wave_key: String::new(),
            wave_seed: (now_ms() % 100_000) as u64 + 1,
            remote_wave: HashMap::new(),
            wave_loading: HashSet::new(),
            wave_errors: HashMap::new(),
            rotor_session: None,
            rotor_loading: false,
            rotor_batch_loading: false,
            rotor_seen: HashSet::new(),
            rotor_batches: HashMap::new(),
            vk_mix_settings: Vec::new(),
            vk_mix_seen: HashSet::new(),
            vk_mix_batch_loading: false,
            vk_mix_exhausted: false,
            wave_queue_active: false,
            collapsed_playlist_groups: ["yandex", "vk", "spotify"].into_iter().collect(),
            pulse_prev: None,
            pulse_next: None,
            pulse_play: None,
        }
    }
}

impl Drop for TishoraApp {
    fn drop(&mut self) {
        self.yandex_stop.store(true, Ordering::Relaxed);
        self.spotify_stop.store(true, Ordering::Relaxed);
        self.store.save();
    }
}

// ------------------------------------------------------------------ действия

impl TishoraApp {
    fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn set_sync_error(&mut self, provider: &'static str, msg: &str) {
        self.last_sync_msg.insert(provider, msg.to_string());
        self.toast(format!("{}: {}", prov_name(provider), msg));
    }

    fn has_service(&self, p: &str) -> bool {
        match p {
            "yandex" => !self.store.providers.yandex.token.is_empty(),
            "vk" => !self.store.providers.vk.token.is_empty(),
            "spotify" => {
                !self.store.providers.spotify.access_token.is_empty()
                    || !self.store.providers.spotify.refresh_token.is_empty()
            }
            _ => false,
        }
    }

    fn start_sync(&mut self, provider: &'static str) {
        if self.syncing.contains(provider) {
            return;
        }
        if !self.has_service(provider) {
            self.toast(format!("Сначала подключите {}.", prov_name(provider)));
            return;
        }
        if provider == "spotify" && self.store.providers.spotify.client_id.trim().is_empty() {
            self.toast("Spotify: укажите Client ID приложения.");
            return;
        }
        self.syncing.insert(provider);
        self.last_sync_msg.remove(provider);
        let tx = self.tx.clone();
        let mut ycfg = self.store.providers.yandex.clone();
        let mut vcfg = self.store.providers.vk.clone();
        let mut scfg = self.store.providers.spotify.clone();
        thread::spawn(move || {
            let (result, cfg) = match provider {
                "yandex" => {
                    let r = api::sync_yandex(&mut ycfg);
                    (r, Some(SyncCfg::Yandex(ycfg)))
                }
                "vk" => (api::sync_vk(&vcfg), None),
                _ => {
                    let r = api::sync_spotify(&mut scfg);
                    (r, Some(SyncCfg::Spotify(scfg)))
                }
            };
            let _ = tx.send(Msg::Synced { provider, result, cfg });
        });
    }

    /// Fetch remote recommendations without blocking the UI. Results are held
    /// separately from the user's saved library and merged only for the wave.
    fn start_wave_fetch(&mut self, provider: &'static str) {
        if self.wave_loading.contains(provider) || !self.has_service(provider) {
            return;
        }
        self.wave_loading.insert(provider);
        let tx = self.tx.clone();
        let mut ycfg = self.store.providers.yandex.clone();
        let mut vcfg = self.store.providers.vk.clone();
        let mut scfg = self.store.providers.spotify.clone();
        let vk_genre = self.store.state.wave_vk_genre.clone();
        if provider == "vk" {
            if vcfg.device_id.len() != 16
                || !vcfg.device_id.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                vcfg.device_id = format!("{:016x}", rand::random::<u64>());
            }
            self.store.providers.vk.device_id = vcfg.device_id.clone();
            self.store.save();
            let device_id = vcfg.device_id.clone();
            let saved_options = self.store.state.wave_vk_options.clone();
            let tx = self.tx.clone();
            self.vk_mix_batch_loading = false;
            self.vk_mix_exhausted = false;
            self.vk_mix_seen.clear();
            self.vk_mix_settings.clear();
            thread::spawn(move || {
                let result = api::vk_mix_settings(&vcfg, &device_id, "common").and_then(|settings| {
                    let options = if saved_options.is_empty() {
                        api::vk_mix_selected_options(&settings)
                    } else {
                        saved_options
                    };
                    let tracks = api::vk_mix_tracks(
                        &vcfg,
                        "common",
                        &device_id,
                        false,
                        &options,
                        &vk_genre,
                    )?;
                    Ok((settings, options, tracks))
                });
                let _ = tx.send(Msg::VkMixStarted { result, cfg: vcfg });
            });
            return;
        }
        let mut seeds: Vec<String> = self.store.state.history.iter()
            .filter_map(|v| v.get("id").and_then(|x| x.as_str()).map(str::to_string))
            .filter(|id| id.starts_with("spotify:"))
            .take(5).collect();
        if seeds.is_empty() {
            seeds = self.store.providers.spotify_lib.tracks.iter()
                .take(5).map(|t| t.id.clone()).collect();
        }
        if provider == "yandex" {
            self.rotor_loading = true;
            let wave_seeds = wave::rotor_seeds(
                &self.store.state.wave_mood,
                &self.store.state.wave_diversity,
                &self.store.state.wave_language,
                &self.store.state.wave_yandex_genre,
            );
            thread::spawn(move || {
                let result = api::rotor_session_new(&mut ycfg, &wave_seeds);
                let _ = tx.send(Msg::RotorSession { result, cfg: ycfg });
            });
            return;
        }
        thread::spawn(move || {
            let result = match provider {
                "yandex" => unreachable!("Yandex uses Rotor sessions above"),
                "vk" => unreachable!("VK Mix uses its streaming endpoint above"),
                _ => api::spotify_wave(&mut scfg, &seeds),
            };
            let _ = tx.send(Msg::WaveLoaded(provider, result));
        });
    }

    fn fetch_more_rotor(&mut self) {
        if self.rotor_batch_loading {
            return;
        }
        let Some(session) = self.rotor_session.clone() else {
            return;
        };
        if session.terminated {
            return;
        }
        self.rotor_batch_loading = true;
        let mut cfg = self.store.providers.yandex.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = api::rotor_session_tracks(&mut cfg, &session);
            let _ = tx.send(Msg::RotorBatch { result, cfg });
        });
    }

    fn fetch_more_vk_mix(&mut self) {
        if self.vk_mix_batch_loading || self.vk_mix_exhausted {
            return;
        }
        self.vk_mix_batch_loading = true;
        let cfg = self.store.providers.vk.clone();
        let device_id = cfg.device_id.clone();
        let options = self.store.state.wave_vk_options.clone();
        let genre = self.store.state.wave_vk_genre.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = api::vk_mix_tracks(&cfg, "common", &device_id, true, &options, &genre);
            let _ = tx.send(Msg::VkMixBatch { result, cfg });
        });
    }

    fn fetch_more_wave(&mut self) {
        match self.active_wave_provider() {
            "yandex" => self.fetch_more_rotor(),
            "vk" => self.fetch_more_vk_mix(),
            _ => {}
        }
    }

    fn restart_rotor_wave(&mut self) {
        self.rotor_session = None;
        self.rotor_seen.clear();
        self.rotor_batches.clear();
        self.wave_queue_active = false;
        self.remote_wave.remove("yandex");
        self.wave_errors.remove("yandex");
        self.wave = None;
        self.wave_key.clear();
        if self.has_service("yandex") {
            self.wave_loading.remove("yandex");
            self.start_wave_fetch("yandex");
        }
    }

    fn active_wave_provider(&self) -> &'static str {
        match self.store.state.wave_provider.as_str() {
            "yandex" if self.has_service("yandex") => "yandex",
            "vk" if self.has_service("vk") => "vk",
            "spotify" if self.has_service("spotify") => "spotify",
            _ if self.has_service("yandex") => "yandex",
            _ if self.has_service("vk") => "vk",
            _ if self.has_service("spotify") => "spotify",
            _ => "local",
        }
    }

    fn restart_wave_provider(&mut self) {
        match self.active_wave_provider() {
            "yandex" => self.restart_rotor_wave(),
            provider @ ("vk" | "spotify") => {
                self.remote_wave.remove(provider);
                self.wave_errors.remove(provider);
                self.wave_loading.remove(provider);
                if provider == "vk" {
                    self.wave_queue_active = false;
                    self.vk_mix_seen.clear();
                    self.vk_mix_settings.clear();
                    self.vk_mix_batch_loading = false;
                    self.vk_mix_exhausted = false;
                }
                self.wave = None;
                self.wave_key.clear();
                self.start_wave_fetch(provider);
            }
            _ => {
                self.wave = None;
                self.wave_key.clear();
            }
        }
    }

    fn recover_rotor_wave(&mut self) {
        let keep_queue = self.wave_queue_active;
        self.restart_rotor_wave();
        self.wave_queue_active = keep_queue;
    }

    fn rotor_feedback(&self, event: &'static str, track_id: Option<String>, seconds: Option<f64>) {
        let (Some(session), Some(track_id)) = (self.rotor_session.as_ref(), track_id) else {
            return;
        };
        let session_id = session.radio_session_id.clone();
        let batch_id = self
            .rotor_batches
            .get(&track_id)
            .cloned()
            .unwrap_or_else(|| session.batch_id.clone());
        let mut cfg = self.store.providers.yandex.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = api::rotor_feedback(
                &mut cfg,
                &session_id,
                &batch_id,
                event,
                Some(&track_id),
                seconds,
            );
            let _ = tx.send(Msg::RotorFeedback(cfg));
        });
    }

    fn start_search(&mut self, q: String) {
        let q = q.trim().to_string();
        self.search = SearchUi::default();
        if q.chars().count() < 2 {
            return;
        }
        let providers: Vec<&'static str> = PROV_IDS.iter().copied().filter(|p| self.has_service(p)).collect();
        if providers.is_empty() {
            self.toast("Подключите хотя бы один сервис, чтобы искать музыку.");
            return;
        }
        let mut pending = Vec::new();
        for p in providers {
            let cache_key = format!("{}|{}", p, q.to_lowercase());
            if let Some((at, cached)) = self.search_cache.get(&cache_key) {
                if at.elapsed() < Duration::from_secs(300) {
                    if !cached.tracks.is_empty() || !cached.artists.is_empty() || !cached.albums.is_empty() || !cached.playlists.is_empty() {
                        self.search.groups.push((p, cached.clone()));
                    }
                    continue;
                }
            }
            pending.push((p, cache_key));
        }
        self.search.in_flight = pending.len();
        if pending.is_empty() { self.search.finished = true; }
        for (p, cache_key) in pending {
            let tx = self.tx.clone();
            let q = q.clone();
            let query = q.clone();
            let mut ycfg = self.store.providers.yandex.clone();
            let vcfg = self.store.providers.vk.clone();
            let mut scfg = self.store.providers.spotify.clone();
            thread::spawn(move || {
                let res = match p {
                    "yandex" => api::yandex_catalog_search(&mut ycfg, &q),
                    "vk" => api::vk_catalog_search(&vcfg, &q),
                    _ => api::spotify_catalog_search(&mut scfg, &q),
                };
                let _ = tx.send(Msg::Search(query, p, res));
            });
            let _ = cache_key;
        }
    }

    fn start_yandex_login(&mut self) {
        self.yandex_stop.store(true, Ordering::Relaxed);
        let stop = Arc::new(AtomicBool::new(false));
        self.yandex_stop = stop.clone();
        let tx = self.tx.clone();
        let device_id = self.store.yandex_device_id.clone();
        thread::spawn(move || {
            let start = match api::yandex_device_start(&device_id) {
                Ok(s) => s,
                Err(e) => {
                    let _ = tx.send(Msg::YandexDone(Err(e)));
                    return;
                }
            };
            let _ = webbrowser::open(&start.url);
            let _ = tx.send(Msg::YandexCode { user_code: start.user_code.clone(), url: start.url.clone() });
            let started = Instant::now();
            let mut interval = start.interval.max(1);
            loop {
                thread::sleep(Duration::from_secs(interval));
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                if started.elapsed().as_secs() > start.expires_in + 30 {
                    let _ = tx.send(Msg::YandexDone(Err("Код устарел — нажмите «Войти через Яндекс» ещё раз.".into())));
                    return;
                }
                match api::yandex_device_poll(&start.device_code) {
                    api::DevicePoll::Ok(cfg) => {
                        let _ = tx.send(Msg::YandexDone(Ok(cfg)));
                        return;
                    }
                    api::DevicePoll::Pending => {}
                    api::DevicePoll::SlowDown(n) => interval = n.max(interval + 1),
                    api::DevicePoll::Expired => {
                        let _ = tx.send(Msg::YandexDone(Err("Код устарел — нажмите «Войти через Яндекс» ещё раз.".into())));
                        return;
                    }
                    api::DevicePoll::Denied => {
                        let _ = tx.send(Msg::YandexDone(Err("Вход через Яндекс отменён.".into())));
                        return;
                    }
                    api::DevicePoll::Error(e) => {
                        let _ = tx.send(Msg::YandexDone(Err(e)));
                        return;
                    }
                }
            }
        });
    }

    fn start_spotify_login(&mut self) {
        let client_id = self.store.providers.spotify.client_id.trim().to_string();
        if client_id.is_empty() {
            self.toast("Spotify: укажите Client ID приложения из Developer Dashboard.");
            return;
        }
        self.store.providers.spotify.client_id = client_id.clone();
        self.store.save();
        self.spotify_stop.store(true, Ordering::Relaxed);
        let stop = Arc::new(AtomicBool::new(false));
        self.spotify_stop = stop.clone();
        self.spotify_logging = true;
        self.last_sync_msg.remove("spotify");
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res = api::spotify_login(&client_id, &stop);
            let _ = tx.send(Msg::SpotifyDone(res));
        });
    }

    fn check_update_async(&mut self, manual: bool) {
        if self.update.checking {
            return;
        }
        self.update.checking = true;
        self.update.manual = manual;
        if manual {
            self.update.error = None;
        }
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res = api::check_update(APP_VERSION);
            let _ = tx.send(Msg::UpdateChecked(res));
        });
    }

    /// Установка скачанного обновления: подменяем exe и перезапускаемся.
    fn install_update(&mut self, ctx: &egui::Context, new_exe: PathBuf) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| format!("Не удалось определить путь к Tishora.exe: {}", e))?;
        let pid = std::process::id().to_string();
        let old = exe.with_extension("exe.old");
        let _ = std::fs::remove_file(&old);
        if std::fs::rename(&exe, &old).is_ok() {
            if std::fs::copy(&new_exe, &exe).is_ok() {
                let _ = std::process::Command::new(&exe)
                    .args(["--after-update", "--wait-pid", &pid])
                    .spawn();
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return Ok(());
            }
            let _ = std::fs::rename(&old, &exe);
        }
        // Папка только для чтения или файл занят: новый exe заменит старый сам.
        let target = exe.to_string_lossy().into_owned();
        std::process::Command::new(&new_exe)
            .args(["--apply-update", &target, "--wait-pid", &pid])
            .spawn()
            .map_err(|e| format!("Не удалось запустить обновление: {}", e))?;
        ctx.send_viewport_cmd(ViewportCommand::Close);
        Ok(())
    }

    fn handle_msg(&mut self, ctx: &egui::Context, msg: Msg) {
        match msg {
            Msg::Synced { provider, result, cfg } => {
                self.syncing.remove(provider);
                match cfg {
                    Some(SyncCfg::Yandex(c)) => self.store.providers.yandex = c,
                    Some(SyncCfg::Spotify(c)) => self.store.providers.spotify = c,
                    None => {}
                }
                match result {
                    Ok(imp) => {
                        self.wave = None;
                        let (nt, np) = (imp.tracks.len(), imp.playlists.len());
                        let lib = self.store.lib_mut(provider);
                        lib.user = imp.user;
                        lib.tracks = imp.tracks;
                        lib.playlists = imp.playlists;
                        lib.synced = Some(now_ms());
                        lib.live = true;
                        self.last_sync_msg.remove(provider);
                        self.store.save();
                        self.toast(format!("{}: {} треков, {} плейлистов", prov_name(provider), nt, np));
                        self.start_wave_fetch(provider);
                    }
                    Err(e) => {
                        self.store.save();
                        self.set_sync_error(provider, &e);
                    }
                }
            }
            Msg::Search(query, p, res) => {
                if query != self.last_query {
                    return;
                }
                self.search.in_flight = self.search.in_flight.saturating_sub(1);
                if self.search.in_flight == 0 {
                    self.search.finished = true;
                }
                match res {
                    Ok(catalog) => {
                        self.search_cache.insert(
                            format!("{}|{}", p, query.to_lowercase()),
                            (Instant::now(), catalog.clone()),
                        );
                        for track in &catalog.tracks {
                            self.catalog_tracks.insert(track.id.clone(), track.clone());
                        }
                        if !catalog.tracks.is_empty() || !catalog.artists.is_empty() || !catalog.albums.is_empty() || !catalog.playlists.is_empty() {
                            self.search.groups.push((p, catalog));
                        }
                    }
                    Err(e) => self.search.errors.push((p, e)),
                }
            }
            Msg::WaveLoaded(provider, result) => {
                self.wave_loading.remove(provider);
                match result {
                    Ok(tracks) => {
                        self.wave_errors.remove(provider);
                        for track in &tracks {
                            self.catalog_tracks.insert(track.id.clone(), track.clone());
                        }
                        self.remote_wave.insert(provider, tracks);
                        self.wave = None;
                        self.wave_key.clear();
                    }
                    Err(err) => {
                        // Keep local wave available when an API does not expose
                        // recommendations or temporarily rate-limits the account.
                        self.wave_errors.insert(provider, err);
                    }
                }
            }
            Msg::VkMixStarted { result, cfg } => {
                self.store.providers.vk = cfg;
                self.wave_loading.remove("vk");
                match result {
                    Ok((settings, options, tracks)) => {
                        self.store.state.wave_vk_options = options;
                        self.vk_mix_settings = settings;
                        self.vk_mix_seen = tracks.iter().map(|track| track.id.clone()).collect();
                        for track in &tracks {
                            self.catalog_tracks.insert(track.id.clone(), track.clone());
                        }
                        self.remote_wave.insert("vk", tracks);
                        self.wave_errors.remove("vk");
                        self.wave = None;
                        self.wave_key.clear();
                    }
                    Err(error) => {
                        self.wave_errors.insert("vk", error);
                    }
                }
                self.store.save();
            }
            Msg::VkMixBatch { result, cfg } => {
                self.store.providers.vk = cfg;
                self.vk_mix_batch_loading = false;
                match result {
                    Ok(batch) if batch.is_empty() => {
                        self.vk_mix_exhausted = true;
                        self.wave_errors.insert("vk", "ВК Микс не вернул следующую партию.".into());
                    }
                    Ok(batch) => {
                        let mut added = Vec::new();
                        for track in batch {
                            if self.vk_mix_seen.insert(track.id.clone()) {
                                self.catalog_tracks.insert(track.id.clone(), track.clone());
                                if self.wave_queue_active {
                                    self.queue.push(track.id.clone());
                                }
                                added.push(track);
                            }
                        }
                        if let Some(existing) = self.remote_wave.get_mut("vk") {
                            existing.extend(added);
                        }
                        if self.wave_queue_active {
                            self.store.state.queue_ids = self.queue.clone();
                        }
                        self.wave_errors.remove("vk");
                        self.wave = None;
                        self.wave_key.clear();
                    }
                    Err(error) => {
                        self.wave_errors.insert("vk", error);
                    }
                }
                self.store.save();
            }
            Msg::RotorSession { result, cfg } => {
                self.store.providers.yandex = cfg;
                self.store.save();
                self.rotor_loading = false;
                self.wave_loading.remove("yandex");
                match result {
                    Ok(session) => {
                        self.wave_errors.remove("yandex");
                        self.rotor_seen = session
                            .tracks
                            .iter()
                            .map(|track| track.id.clone())
                            .collect();
                        self.rotor_batches.clear();
                        for track in &session.tracks {
                            self.catalog_tracks.insert(track.id.clone(), track.clone());
                            self.rotor_batches
                                .insert(track.id.clone(), session.batch_id.clone());
                            if self.wave_queue_active && !self.queue.contains(&track.id) {
                                self.queue.push(track.id.clone());
                            }
                        }
                        if self.wave_queue_active {
                            self.store.state.queue_ids = self.queue.clone();
                            self.store.save();
                        }
                        self.remote_wave.insert("yandex", session.tracks.clone());
                        let feedback_session = session.radio_session_id.clone();
                        let feedback_batch = session.batch_id.clone();
                        let mut cfg = self.store.providers.yandex.clone();
                        let tx = self.tx.clone();
                        thread::spawn(move || {
                            let _ = api::rotor_feedback(
                                &mut cfg,
                                &feedback_session,
                                &feedback_batch,
                                "radioStarted",
                                None,
                                None,
                            );
                            let _ = tx.send(Msg::RotorFeedback(cfg));
                        });
                        self.rotor_session = Some(session);
                        self.wave = None;
                        self.wave_key.clear();
                    }
                    Err(err) => {
                        self.rotor_session = None;
                        self.wave_errors.insert("yandex", err);
                    }
                }
            }
            Msg::RotorBatch { result, cfg } => {
                self.store.providers.yandex = cfg;
                self.store.save();
                self.rotor_batch_loading = false;
                match result {
                    Ok(batch) if batch.unknown_session => {
                        // Сервер сбросил временную сессию. Пересоздаём её по тем же настройкам.
                        self.recover_rotor_wave();
                    }
                    Ok(batch) => {
                        let batch_empty = batch.tracks.is_empty();
                        let batch_id = batch.batch_id.clone();
                        if let Some(session) = self.rotor_session.as_mut() {
                            session.batch_id = batch.batch_id;
                            session.terminated = batch.terminated || batch_empty;
                            session.queue.extend(batch.queue);
                        }
                        let mut added = Vec::new();
                        for track in batch.tracks {
                            if self.rotor_seen.insert(track.id.clone()) {
                                self.catalog_tracks.insert(track.id.clone(), track.clone());
                                self.rotor_batches
                                    .insert(track.id.clone(), batch_id.clone());
                                if self.wave_queue_active {
                                    self.queue.push(track.id.clone());
                                }
                                added.push(track);
                            }
                        }
                        if self.wave_queue_active {
                            self.store.state.queue_ids = self.queue.clone();
                            self.store.save();
                        }
                        if let Some(existing) = self.remote_wave.get_mut("yandex") {
                            existing.extend(added);
                        } else {
                            self.remote_wave.insert("yandex", added);
                        }
                        if batch_empty {
                            self.wave_errors.insert(
                                "yandex",
                                if batch.ads_only {
                                    "Rotor снова вернул только рекламу; рекомендации недоступны."
                                } else {
                                    "В этой сессии больше нет рекомендаций."
                                }
                                .into(),
                            );
                        } else {
                            self.wave_errors.remove("yandex");
                        }
                        self.wave = None;
                        self.wave_key.clear();
                    }
                    Err(err) => {
                        self.wave_errors.insert("yandex", err);
                    }
                }
            }
            Msg::RotorFeedback(cfg) => {
                self.store.providers.yandex = cfg;
                self.store.save();
            }
            Msg::PlayReady(id, res) => {
                if self.current_id.as_deref() != Some(id.as_str()) {
                    return;
                }
                self.pending_play = None;
                match res {
                    Ok(Resolved::Url { cache_key, url, preview }) => {
                        let Some(track) = self.find_track(&id) else { return };
                        if self.rotor_seen.contains(&id) {
                            self.rotor_feedback("trackStarted", Some(track.provider_id.clone()), None);
                        }
                        self.record_history(&id);
                        let volume = if self.store.state.muted { 0.0 } else { self.store.state.volume };
                        self.audio.send(AudioCmd::PlayUrl {
                            id: id.clone(),
                            cache_key,
                            url,
                            volume,
                            fallback_duration: track.duration,
                        });
                        if preview {
                            if track.provider == "spotify" {
                                self.toast("Spotify: играет 30-секундное превью. Полный трек — в приложении Spotify.");
                            } else {
                                self.toast("Яндекс Музыка: доступен только предпросмотр — полная версия с Яндекс Плюс.");
                            }
                        }
                    }
                    Ok(Resolved::File { path }) => {
                        let Some(track) = self.find_track(&id) else { return };
                        if self.rotor_seen.contains(&id) {
                            self.rotor_feedback("trackStarted", Some(track.provider_id.clone()), None);
                        }
                        self.record_history(&id);
                        let volume = if self.store.state.muted { 0.0 } else { self.store.state.volume };
                        self.audio.send(AudioCmd::PlayFile {
                            id: id.clone(),
                            path,
                            volume,
                            fallback_duration: track.duration,
                        });
                    }
                    Err(e) => {
                        self.current_id = None;
                        self.audio.send(AudioCmd::Stop);
                        self.toast(e);
                    }
                }
            }
            Msg::Cover(url, res) => {
                if let Ok(bytes) = res {
                    if let Ok(img) = image::load_from_memory(&bytes) {
                        let rgba = img.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        // Ограничиваем размер обложки, чтобы не тратить память, и сразу запекаем скруглённые углы.
                        let scale = (256.0 / w.max(h).max(1) as f32).min(1.0);
                        let resized = if scale < 1.0 {
                            let nw = ((w as f32 * scale).round() as u32).max(1);
                            let nh = ((h as f32 * scale).round() as u32).max(1);
                            image::imageops::resize(&rgba, nw, nh, image::imageops::FilterType::Triangle)
                        } else {
                            rgba
                        };
                        let (rw, rh) = resized.dimensions();
                        let mut raw = resized.into_raw();
                        let rad = rw.min(rh) as f32 * 0.09;
                        if rad > 2.0 {
                            for y in 0..rh {
                                for x in 0..rw {
                                    let px = x as f32 + 0.5;
                                    let py = y as f32 + 0.5;
                                    let dx = (rad - px).max(0.0) + (px - (rw as f32 - rad)).max(0.0);
                                    let dy = (rad - py).max(0.0) + (py - (rh as f32 - rad)).max(0.0);
                                    if dx > 0.0 && dy > 0.0 {
                                        let dist = (dx * dx + dy * dy).sqrt() - rad;
                                        let a = (0.5 - dist).clamp(0.0, 1.0);
                                        if a < 1.0 {
                                            let idx = ((y * rw + x) * 4 + 3) as usize;
                                            raw[idx] = (raw[idx] as f32 * a).round() as u8;
                                        }
                                    }
                                }
                            }
                        }
                        let ci = egui::ColorImage::from_rgba_unmultiplied([rw as usize, rh as usize], &raw);
                        let tex = ctx.load_texture(format!("cover-{}", url), ci, TextureOptions::LINEAR);
                        if self.covers.len() < 400 {
                            self.covers.insert(url, tex);
                        }
                    }
                }
            }
            Msg::YandexCode { user_code, url } => {
                self.yandex_login = Some(YandexLoginUi { user_code, url });
            }
            Msg::YandexDone(res) => {
                self.yandex_login = None;
                match res {
                    Ok(cfg) => {
                        self.store.providers.yandex = cfg;
                        self.store.save();
                        self.toast("Яндекс Музыка подключена");
                        self.start_sync("yandex");
                    }
                    Err(e) => self.set_sync_error("yandex", &e),
                }
            }
            Msg::SpotifyDone(res) => {
                self.spotify_logging = false;
                match res {
                    Ok(cfg) => {
                        self.store.providers.spotify = cfg;
                        self.store.save();
                        self.toast("Spotify подключён");
                        self.start_sync("spotify");
                    }
                    Err(e) => self.set_sync_error("spotify", &e),
                }
            }
            Msg::UpdateChecked(res) => {
                self.update.checking = false;
                self.update.last_checked = Some(Instant::now());
                self.next_update_check = Instant::now() + Duration::from_secs(4 * 3600);
                match res {
                    Ok(Some(info)) => {
                        self.toast(format!("Обновить до {}", info.version));
                        self.update.info = Some(info);
                        self.update.error = None;
                    }
                    Ok(None) => {
                        self.update.info = None;
                        self.update.error = None;
                        if self.update.manual {
                            self.toast(format!("У вас последняя версия — {}", APP_VERSION));
                        }
                    }
                    Err(e) => {
                        self.update.error = Some(e);
                        if self.update.manual {
                            if let Some(err) = self.update.error.clone() {
                                self.toast(err);
                            }
                        }
                    }
                }
                self.update.manual = false;
            }
            Msg::UpdateDownloaded(res) => {
                self.update.downloading = false;
                match res {
                    Ok(path) => {
                        if let Err(e) = self.install_update(ctx, path) {
                            self.update.download_error = Some(e);
                        }
                    }
                    Err(e) => self.update.download_error = Some(e),
                }
            }
        }
    }

    fn drain_messages(&mut self, ctx: &egui::Context) {
        loop {
            let msg = match self.rx.try_recv() {
                Ok(m) => m,
                Err(_) => break,
            };
            self.handle_msg(ctx, msg);
        }
    }

    fn poll_audio(&mut self) {
        let snap = self.audio.snapshot();
        if snap.finished_seq != self.last_finished_seq {
            self.last_finished_seq = snap.finished_seq;
            if snap.finished_seq > 0 {
                self.on_track_finished();
            }
        }
        self.play = snap;
    }

    /// Передаёт Discord RPC только изменившийся снимок плеера, чтобы не
    /// клонировать трек и не дёргать мьютекс фонового потока каждый кадр.
    fn sync_discord(&mut self) {
        let enabled = self.store.state.discord_rpc;
        let client_id = self.store.state.discord_client_id.trim().to_string();
        let state = self.play.state;
        let active = matches!(state, PlayState::Playing | PlayState::Paused);
        let track = if active { self.now_track() } else { None };
        let pos_sig = (self.play.pos * 10.0).round() as i64;
        let dur_sig = (self.play.duration * 10.0).round() as i64;
        let track_sig = track.as_ref().map(|t| {
            (
                t.id.clone(),
                t.title.clone(),
                t.artist.clone(),
                t.album.clone(),
                t.external_url.clone(),
            )
        });
        let sig: DiscordSig = (enabled, client_id.clone(), track_sig, state, pos_sig, dur_sig);
        if self.discord_sig.as_ref() == Some(&sig) {
            return;
        }
        self.discord_sig = Some(sig);
        self.discord.set(discord::Shared {
            enabled,
            client_id,
            track,
            state,
            pos: self.play.pos,
            duration: self.play.duration,
        });
    }

    fn find_track(&self, id: &str) -> Option<Track> {
        self.store.find_track(id).or_else(|| self.catalog_tracks.get(id).cloned())
    }

    fn record_history(&mut self, id: &str) {
        self.store.state.history.retain(|entry| {
            entry.get("id").and_then(|value| value.as_str()) != Some(id)
        });
        self.store
            .state
            .history
            .insert(0, serde_json::json!({ "id": id, "playedAt": now_ms() }));
        self.store.state.history.truncate(500);
        self.store.save();
    }

    fn now_track(&self) -> Option<Track> {
        self.current_id.as_ref().and_then(|id| self.find_track(id))
    }

    fn on_track_finished(&mut self) {
        let Some(cur) = self.current_id.clone() else { return };
        if self.rotor_seen.contains(&cur) {
            if let Some(track) = self.find_track(&cur) {
                self.rotor_feedback("trackFinished", Some(track.provider_id), Some(track.duration));
            }
        }
        if self.store.state.repeat == "one" {
            self.start_play_id(cur);
            return;
        }
        self.next_track(true);
    }

    fn play_context(&mut self, tracks: &[Track], index: usize) {
        if tracks.is_empty() || index >= tracks.len() {
            return;
        }
        self.queue = tracks.iter().map(|t| t.id.clone()).collect();
        self.wave_queue_active = !tracks.is_empty()
            && tracks.iter().all(|t| {
                self.rotor_seen.contains(&t.id) || self.vk_mix_seen.contains(&t.id)
            });
        self.queue_index = index;
        self.store.state.queue_ids = self.queue.clone();
        self.store.save();
        if self.wave_queue_active && index + 2 >= self.queue.len() {
            self.fetch_more_wave();
        }
        let id = tracks[index].id.clone();
        self.start_play_id(id);
    }

    fn start_play_id(&mut self, id: String) {
        let Some(track) = self.find_track(&id) else {
            self.toast("Трек больше недоступен. Повторите поиск или синхронизируйте сервис.");
            return;
        };
        if track.provider == "spotify" && track.src.as_deref().unwrap_or("").is_empty() {
            if let Some(url) = track.external_url.clone() {
                let _ = webbrowser::open(&url);
            }
            self.toast("Spotify: полный трек доступен в приложении Spotify — открыли его в браузере.");
            return;
        }
        self.audio.send(AudioCmd::Stop);
        self.current_id = Some(id.clone());
        self.pending_play = Some(id.clone());
        let tx = self.tx.clone();
        let ycfg = self.store.providers.yandex.clone();
        let vcfg = self.store.providers.vk.clone();
        thread::spawn(move || {
            let res: Result<Resolved, String> = match track.provider.as_str() {
                "local" => match track.path.clone() {
                    Some(p) => Ok(Resolved::File { path: p }),
                    None => Err("Локальный файл не найден. Добавьте его заново на странице «Локальные файлы».".into()),
                },
                "yandex" => match api::resolve_yandex_stream(&mut ycfg.clone(), &track.provider_id) {
                    Ok((url, preview)) => Ok(Resolved::Url {
                        cache_key: format!("yandex:{}:{}", track.provider_id, if preview { "p" } else { "f" }),
                        url,
                        preview,
                    }),
                    Err(e) => Err(e),
                },
                "vk" => match api::resolve_vk_stream(&vcfg, &track) {
                    Ok(url) => Ok(Resolved::Url {
                        cache_key: format!("vk:{}", track.provider_id),
                        url,
                        preview: false,
                    }),
                    Err(e) => Err(e),
                },
                "spotify" => match track.src.clone() {
                    Some(u) if !u.is_empty() => Ok(Resolved::Url {
                        cache_key: format!("spotify:{}", track.provider_id),
                        url: u,
                        preview: true,
                    }),
                    _ => Err("Spotify: полный трек доступен в приложении Spotify.".into()),
                },
                _ => Err("Неизвестный сервис трека.".into()),
            };
            let _ = tx.send(Msg::PlayReady(id, res));
        });
    }

    fn toggle_play(&mut self) {
        match self.play.state {
            PlayState::Playing => self.audio.send(AudioCmd::Pause),
            PlayState::Paused => self.audio.send(AudioCmd::Resume),
            PlayState::Loading => {}
            PlayState::Stopped => {
                if let Some(id) = self.current_id.clone() {
                    self.start_play_id(id);
                } else if let Some(id) = self.queue.first().cloned() {
                    self.queue_index = 0;
                    self.start_play_id(id);
                } else {
                    let all = self.store.all_tracks();
                    if !all.is_empty() {
                        self.play_context(&all, 0);
                    } else {
                        self.toast("Нет треков для воспроизведения: подключите сервис или добавьте локальные файлы.");
                    }
                }
            }
        }
    }

    fn next_track(&mut self, auto: bool) {
        if self.queue.is_empty() {
            if auto {
                self.current_id = None;
            }
            return;
        }
        let len = self.queue.len();
        let cur = self.queue_index.min(len - 1);
        if !auto && self.wave_queue_active {
            if let Some(id) = self.queue.get(cur) {
                if self.rotor_seen.contains(id) {
                    if let Some(track) = self.find_track(id) {
                        self.rotor_feedback("skip", Some(track.provider_id), Some(self.play.pos));
                    }
                }
            }
        }
        let mut next = if self.store.state.shuffle && len > 1 {
            let mut r = cur;
            while r == cur {
                r = rand::random::<usize>() % len;
            }
            r
        } else {
            cur + 1
        };
        if next >= len {
            if self.store.state.repeat == "all" {
                next = 0;
            } else {
                if auto {
                    self.audio.send(AudioCmd::Stop);
                    self.current_id = None;
                }
                return;
            }
        }
        self.queue_index = next;
        if self.wave_queue_active && next + 2 >= len {
            self.fetch_more_wave();
        }
        let id = self.queue[next].clone();
        self.start_play_id(id);
    }

    fn prev_track(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        if self.play.pos > 3.0 && self.play.state != PlayState::Stopped {
            self.audio.send(AudioCmd::Seek(0.0));
            return;
        }
        let len = self.queue.len();
        let cur = self.queue_index.min(len - 1);
        if self.wave_queue_active {
            if let Some(id) = self.queue.get(cur) {
                if self.rotor_seen.contains(id) {
                    if let Some(track) = self.find_track(id) {
                        self.rotor_feedback("skip", Some(track.provider_id), Some(self.play.pos));
                    }
                }
            }
        }
        let prev = if cur == 0 { len - 1 } else { cur - 1 };
        self.queue_index = prev;
        let id = self.queue[prev].clone();
        self.start_play_id(id);
    }

    fn toggle_like(&mut self, id: &str) {
        let liked = self.store.toggle_liked(id);
        if self.rotor_seen.contains(id) {
            if let Some(track) = self.find_track(id) {
                self.rotor_feedback(
                    if liked { "like" } else { "unlike" },
                    Some(track.provider_id),
                    None,
                );
            }
        }
        self.wave = None;
        self.store.save();
        self.toast(if liked { "Добавлено в «Мне нравится»" } else { "Убрано из «Мне нравится»" });
    }

    fn add_local_files(&mut self) {
        let Some(paths) = rfd::FileDialog::new()
            .set_title("Добавить аудиофайлы")
            .add_filter("Аудио", &["mp3", "wav", "flac", "ogg", "oga", "m4a", "aac", "opus"])
            .pick_files()
        else {
            return;
        };
        let mut added = 0usize;
        for path in paths {
            let p = path.to_string_lossy().into_owned();
            let id = format!("local:{}", {
                use md5::{Digest, Md5};
                let mut h = Md5::new();
                h.update(p.as_bytes());
                h.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>()
            });
            if self.store.local.iter().any(|t| t.id == id) {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Аудиофайл").to_string();
            let (title, artist) = match stem.split_once(" - ") {
                Some((a, t)) => (t.trim().to_string(), a.trim().to_string()),
                None => (stem, "Локальный файл".to_string()),
            };
            self.store.local.push(Track {
                id,
                provider: "local".into(),
                provider_id: p.clone(),
                title,
                artist,
                album: "Локальные файлы".into(),
                duration: 0.0,
                path: Some(p),
                playable: Some(true),
                ..Default::default()
            });
            added += 1;
        }
        if added > 0 {
            self.store.save();
            self.toast(format!("Добавлено файлов: {}", added));
        }
    }
}

// ------------------------------------------------------------------ интерфейс в стиле веб-версии

const SIDEBAR_W: f32 = 256.0;
const TOPBAR_H: f32 = 62.0;
const PLAYER_H: f32 = 94.0;

// Глифы Segoe Fluent Icons / Segoe MDL2 Assets (есть в Windows 10 и 11).
const IC_HOME: &str = "\u{E80F}";
const IC_SEARCH: &str = "\u{E721}";
const IC_LIBRARY: &str = "\u{E8F1}";
const IC_HEART: &str = "\u{EB51}";
const IC_HEART_O: &str = "\u{EB52}";
const IC_FOLDER: &str = "\u{E8B7}";
const IC_PLUS: &str = "\u{E710}";
const IC_SPARKLES: &str = "\u{E734}";
const IC_PALETTE: &str = "\u{E790}";
const IC_CHEV_R: &str = "\u{E76C}";
const IC_CHEV_L: &str = "\u{E76B}";
const IC_CHEV_D: &str = "\u{E70D}";
const IC_CHEV_U: &str = "\u{E70E}";
const IC_PLUG: &str = "\u{E83E}";
const IC_CHECK: &str = "\u{E73E}";
const IC_PLAY: &str = "\u{E768}";
const IC_PAUSE: &str = "\u{E769}";
const IC_PREV: &str = "\u{E892}";
const IC_NEXT: &str = "\u{E893}";
const IC_SHUFFLE: &str = "\u{E8B1}";
const IC_REPEAT: &str = "\u{E8EE}";
const IC_VOLUME: &str = "\u{E767}";
const IC_MUTE: &str = "\u{E74F}";
const IC_MIC: &str = "\u{E720}";
const IC_QUEUE: &str = "\u{E8FD}";
const IC_SETTINGS: &str = "\u{E713}";
const IC_FULLSCREEN: &str = "\u{E740}";
const IC_DOWNLOAD: &str = "\u{E896}";
const IC_CLOSE: &str = "\u{E711}";
const IC_UPLOAD: &str = "\u{E898}";
const IC_CLOCK: &str = "\u{E823}";
const IC_EXTERNAL: &str = "\u{E8A7}";
const IC_TRASH: &str = "\u{E74D}";
const IC_INFO: &str = "\u{E946}";
const IC_CLOUD: &str = "\u{E753}";
const IC_EDIT: &str = "\u{E70F}";
const IC_SYNC: &str = "\u{E895}";
const IC_NOTE: &str = "\u{E8D6}";
const IC_ALBUM: &str = "\u{E958}";
const IC_LIST: &str = "\u{EA37}";

fn fam(name: &'static str) -> FontFamily {
    FontFamily::Name(name.into())
}

fn f_rg(size: f32) -> FontId {
    FontId::proportional(size)
}

fn f_sb(size: f32) -> FontId {
    FontId::new(size, fam("sb"))
}

fn f_bold(size: f32) -> FontId {
    FontId::new(size, fam("bold"))
}

fn f_ic(size: f32) -> FontId {
    FontId::new(size, fam("ic"))
}

fn load_ui_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Ok(b) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), Arc::new(FontData::from_owned(b)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
        fonts.families.entry(FontFamily::Monospace).or_default().push("segoe".into());
    }
    let base = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Ok(b) = std::fs::read("C:\\Windows\\Fonts\\seguisb.ttf") {
        fonts.font_data.insert("segoe-sb".into(), Arc::new(FontData::from_owned(b)));
        let mut list = vec!["segoe-sb".to_string()];
        list.extend(base.iter().cloned());
        fonts.families.insert(fam("sb"), list);
    } else {
        fonts.families.insert(fam("sb"), base.clone());
    }
    if let Ok(b) = std::fs::read("C:\\Windows\\Fonts\\segoeuib.ttf") {
        fonts.font_data.insert("segoe-bold".into(), Arc::new(FontData::from_owned(b)));
        let mut list = vec!["segoe-bold".to_string()];
        list.extend(base.iter().cloned());
        fonts.families.insert(fam("bold"), list);
    } else {
        let sb = fonts.families.get(&fam("sb")).cloned().unwrap_or_default();
        fonts.families.insert(fam("bold"), sb);
    }
    let icons = std::fs::read("C:\\Windows\\Fonts\\SegoeIcons.ttf")
        .ok()
        .or_else(|| std::fs::read("C:\\Windows\\Fonts\\segmdl2.ttf").ok());
    if let Some(b) = icons {
        fonts.font_data.insert("win-icons".into(), Arc::new(FontData::from_owned(b)));
        fonts.families.insert(fam("ic"), vec!["win-icons".into()]);
    } else {
        fonts.families.insert(fam("ic"), base.clone());
    }
    ctx.set_fonts(fonts);
}

fn text3(pal: &Palette) -> Color32 {
    alpha(pal.text, 0.42)
}

fn track_col(pal: &Palette) -> Color32 {
    alpha(pal.text, 0.14)
}

fn heart_col() -> Color32 {
    Color32::from_rgb(0xe5, 0x8b, 0x9b)
}

fn green_on() -> Color32 {
    Color32::from_rgb(0x6f, 0xbf, 0x95)
}

fn prov_tint(id: &str) -> Color32 {
    match id {
        "yandex" => hex(0x2a3b6e),
        "vk" => hex(0x6a2c4a),
        "spotify" => hex(0x1f6f4a),
        "local" => hex(0x2f5a6e),
        _ => hex(0x3a3f5c),
    }
}

fn prov_short_name(id: &str) -> &'static str {
    match id {
        "yandex" => "Яндекс",
        "vk" => "VK",
        "spotify" => "Spotify",
        _ => "Сервис",
    }
}

fn prov_tag(id: &str) -> &'static str {
    match id {
        "yandex" => "Вход через Яндекс ID",
        "vk" => "Вход через VK",
        _ => "Вход через Spotify",
    }
}

fn first_letter(s: &str) -> String {
    s.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "T".into())
}

fn text_w(ui: &Ui, s: &str, font: FontId) -> f32 {
    ui.fonts(|f| f.layout_no_wrap(s.to_string(), font, Color32::WHITE).size().x)
}

fn ellipsize(ui: &Ui, s: &str, font: &FontId, max_w: f32) -> String {
    if max_w <= 4.0 {
        return String::new();
    }
    let width = |t: &str| ui.fonts(|f| f.layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x);
    if width(s) <= max_w {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut t: String = chars[..mid].iter().collect();
        t.push('…');
        if width(&t) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut t: String = chars[..lo.min(chars.len())].iter().collect();
    t.push('…');
    t
}

fn paragraph(ui: &mut Ui, pos: Pos2, max_w: f32, s: &str, font: FontId, color: Color32) -> f32 {
    let gal = ui.painter().layout(s.to_string(), font, color, max_w);
    let h = gal.size().y;
    ui.painter().galley(pos, gal, color);
    h
}

fn rrect(p: &egui::Painter, r: Rect, rad: u8, fill: Color32, stroke: Color32) {
    if stroke == Color32::TRANSPARENT {
        if fill != Color32::TRANSPARENT {
            p.rect_filled(r, CornerRadius::same(rad), fill);
        }
    } else {
        p.rect(r, CornerRadius::same(rad), fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }
}

fn icon(p: &egui::Painter, c: Pos2, size: f32, glyph: &str, color: Color32) {
    p.text(c, Align2::CENTER_CENTER, glyph, f_ic(size), color);
}

fn paint_tex(p: &egui::Painter, tex: &TextureHandle, rect: Rect) {
    p.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

fn fmt_time(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".into();
    }
    let s = secs.round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn hex_red() -> Color32 {
    Color32::from_rgb(0xff, 0x5f, 0x6d)
}

fn hex_amber() -> Color32 {
    Color32::from_rgb(0xff, 0xc8, 0x6b)
}

#[repr(C)]
struct WinSystemTime {
    year: u16,
    month: u16,
    dow: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    ms: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(st: *mut WinSystemTime);
}

fn local_time() -> WinSystemTime {
    let mut st = WinSystemTime { year: 2026, month: 12, dow: 3, day: 23, hour: 12, minute: 0, second: 0, ms: 0 };
    unsafe {
        GetLocalTime(&mut st);
    }
    st
}

fn greeting_date_line() -> String {
    let st = local_time();
    let greet = if st.hour < 5 {
        "Доброй ночи"
    } else if st.hour < 12 {
        "Доброе утро"
    } else if st.hour < 18 {
        "Добрый день"
    } else {
        "Добрый вечер"
    };
    let wd = ["воскресенье", "понедельник", "вторник", "среда", "четверг", "пятница", "суббота"];
    let mo = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
    let w = wd[(st.dow as usize).min(6)];
    let m = mo[((st.month as usize).saturating_sub(1)).min(11)];
    format!("{} · {}, {} {}", greet, w, st.day, m)
}

#[derive(Clone, Copy, PartialEq)]
enum BK {
    Primary,
    Glass,
    Ghost,
    Soft,
    Danger,
    Yellow,
    VkBlue,
    SpotifyGreen,
}

fn paint_btn(
    ui: &mut Ui,
    pal: &Palette,
    id: Id,
    rect: Rect,
    label: &str,
    glyph: Option<&str>,
    kind: BK,
    enabled: bool,
    fs: f32,
    rad: u8,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, id, sense);
    let hov = resp.hovered() && enabled;
    let hk = ui.ctx().animate_bool_with_time(id.with("hov"), hov, 0.16);
    let mix_h = |a: Color32, b: Color32| mix(a, b, hk);
    let (fill, fg, stroke) = if !enabled {
        (alpha(pal.text, 0.05), alpha(pal.text, 0.35), pal.border)
    } else {
        match kind {
            BK::Primary => {
                // Фон кнопки — почти белый (в тёмной теме) или почти чёрный (в светлой),
                // поэтому текст обязан быть НЕПРОЗРАЧНЫМ цветом фона: в Liquid Glass
                // pal.bg полупрозрачный, и надпись сливалась с кнопкой.
                let fg = opaque(pal.bg);
                (mix_h(pal.text, mix(pal.text, fg, 0.14)), fg, Color32::TRANSPARENT)
            }
            BK::Glass => (mix_h(pal.surface, pal.surface2), pal.text, mix_h(pal.border, pal.border_strong)),
            BK::Ghost => (
                alpha(pal.surface, hk),
                mix_h(pal.text2, pal.text),
                Color32::TRANSPARENT,
            ),
            BK::Soft => (mix_h(pal.surface2, mix(pal.surface2, pal.accent, 0.14)), pal.text, Color32::TRANSPARENT),
            BK::Danger => (mix_h(hex(0xb95760), hex(0xc4666e)), Color32::WHITE, Color32::TRANSPARENT),
            BK::Yellow => (mix_h(hex(0xe8cd5a), hex(0xeed46a)), hex(0x1a1402), Color32::TRANSPARENT),
            BK::VkBlue => (mix_h(hex(0x5b8def), hex(0x4a7ee3)), Color32::WHITE, Color32::TRANSPARENT),
            BK::SpotifyGreen => (mix_h(hex(0x1f9d55), hex(0x1b8a4b)), Color32::WHITE, Color32::TRANSPARENT),
        }
    };
    let corner = CornerRadius::same(rad);
    {
        let p = ui.painter();
        if fill != Color32::TRANSPARENT {
            p.rect_filled(rect, corner, fill);
        }
        if stroke != Color32::TRANSPARENT {
            p.rect(rect, corner, Color32::TRANSPARENT, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
    }
    let font = f_sb(fs);
    let tw = text_w(ui, label, font.clone());
    let (iw, gap) = if glyph.is_some() { (15.0, 7.0) } else { (0.0, 0.0) };
    let total = iw + gap + tw;
    let x0 = rect.center().x - total * 0.5;
    let p = ui.painter();
    if let Some(g) = glyph {
        icon(p, pos2(x0 + iw * 0.5, rect.center().y), 13.5, g, fg);
    }
    p.text(pos2(x0 + iw + gap, rect.center().y), Align2::LEFT_CENTER, label, font, fg);
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn inline_btn(
    ui: &mut Ui,
    pal: &Palette,
    id: Id,
    label: &str,
    glyph: Option<&str>,
    kind: BK,
    enabled: bool,
) -> bool {
    let font = f_sb(13.0);
    let w = text_w(ui, label, font) + if glyph.is_some() { 23.0 } else { 0.0 } + 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
    paint_btn(ui, pal, id, rect, label, glyph, kind, enabled, 13.0, 9).clicked()
}

fn icon_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    glyph: &str,
    glyph_size: f32,
    pal: &Palette,
    active: bool,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, id, sense);
    let hov = resp.hovered() && enabled;
    let hv = ui.ctx().animate_bool_with_time(id.with("hv"), hov, 0.15);
    let p = ui.painter();
    if active {
        p.rect_filled(rect, CornerRadius::same(8), alpha(pal.accent, 0.14 + 0.05 * hv));
        if hv > 0.01 {
            p.rect_filled(rect, CornerRadius::same(8), alpha(pal.accent, 0.08 * hv));
        }
    } else if hv > 0.01 {
        p.rect_filled(rect, CornerRadius::same(8), alpha(pal.surface2, 0.95 * hv));
    }
    let col = if !enabled {
        alpha(pal.text, 0.25)
    } else if active {
        mix(pal.accent, pal.text, 0.12 * hv)
    } else {
        mix(pal.text2, pal.text, hv)
    };
    let gs = glyph_size * (1.0 + 0.07 * hv);
    icon(p, rect.center(), gs, glyph, col);
    if hov {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn inline_pill(ui: &mut Ui, pal: &Palette, text: &str, on: bool, glyph: Option<&str>) {
    let font = f_sb(11.5);
    let tw = text_w(ui, text, font.clone());
    let gw = if glyph.is_some() { 14.0 } else { 0.0 };
    let w = tw + gw + 18.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let p = ui.painter();
    let (fill, col) = if on {
        (alpha(pal.accent, 0.14), mix(pal.accent, pal.text, 0.25))
    } else {
        (pal.surface2, pal.text2)
    };
    p.rect_filled(rect, CornerRadius::same(7), fill);
    let mut x = rect.left() + 9.0;
    if let Some(g) = glyph {
        icon(p, pos2(x + 5.0, rect.center().y), 11.0, g, col);
        x += 14.0;
    }
    p.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, text, font, col);
}

fn draw_slider(ui: &mut Ui, pal: &Palette, id: Id, rect: Rect, frac: f32, show_thumb: bool) -> (Response, f32) {
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    let f = frac.clamp(0.0, 1.0);
    let cy = rect.center().y;
    let bar = Rect::from_min_max(pos2(rect.left(), cy - 2.0), pos2(rect.right(), cy + 2.0));
    let p = ui.painter();
    p.rect_filled(bar, CornerRadius::same(2), track_col(pal));
    if f > 0.001 {
        p.rect_filled(
            Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * f, bar.bottom())),
            CornerRadius::same(2),
            pal.accent,
        );
    }
    let active = resp.clicked() || resp.dragged() || resp.drag_stopped();
    let new_f = if active {
        ui.ctx()
            .input(|i| i.pointer.interact_pos())
            .map(|m| ((m.x - bar.left()) / bar.width()).clamp(0.0, 1.0))
            .unwrap_or(f)
    } else {
        f
    };
    if show_thumb && (resp.hovered() || resp.dragged() || resp.drag_stopped()) {
        p.circle_filled(pos2(bar.left() + bar.width() * new_f, cy), 5.0, pal.text);
    }
    (resp, new_f)
}

fn input_field(ui: &mut Ui, pal: &Palette, text: &mut String, hint: &str, width: f32, password: bool) -> Response {
    Frame::new()
        .fill(mix(pal.surface2, pal.bg, 0.25))
        .corner_radius(CornerRadius::same(8))
        .stroke(Stroke::new(1.0, pal.border))
        .shadow(glass_shadow(pal))
        .inner_margin(Margin::symmetric(10, 2))
        .show(ui, |ui| {
            let mut te = TextEdit::singleline(text)
                .frame(false)
                .hint_text(RichText::new(hint).color(text3(pal)))
                .font(f_rg(13.0))
                .desired_width(width)
                .margin(Margin::symmetric(2, 8));
            if password {
                te = te.password(true);
            }
            ui.add(te)
        })
        .inner
}

fn corner_mask(p: &egui::Painter, corner: Pos2, center: Pos2, a0: f32, a1: f32, rad: f32, color: Color32) {
    let n = 5;
    let mut prev = pos2(center.x + rad * a0.cos(), center.y + rad * a0.sin());
    for i in 1..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        let cur = pos2(center.x + rad * a.cos(), center.y + rad * a.sin());
        p.add(egui::Shape::convex_polygon(vec![corner, prev, cur], color, Stroke::NONE));
        prev = cur;
    }
}

/// Закрашивает уголки-«уши» снаружи скругления цветом фона, чтобы градиентная обложка была скруглённой.
fn mask_corners(p: &egui::Painter, r: Rect, rad: f32, under: Color32) {
    if rad <= 0.5 || under == Color32::TRANSPARENT {
        return;
    }
    let pi = std::f32::consts::PI;
    corner_mask(p, r.left_top(), pos2(r.left() + rad, r.top() + rad), pi, 1.5 * pi, rad, under);
    corner_mask(p, r.right_top(), pos2(r.right() - rad, r.top() + rad), 1.5 * pi, 2.0 * pi, rad, under);
    corner_mask(p, r.right_bottom(), pos2(r.right() - rad, r.bottom() - rad), 0.0, 0.5 * pi, rad, under);
    corner_mask(p, r.left_bottom(), pos2(r.left() + rad, r.bottom() - rad), 0.5 * pi, pi, rad, under);
}

fn plural_ru(n: usize, one: &str, few: &str, many: &str) -> String {
    let n100 = n % 100;
    let n10 = n % 10;
    let word = if (11..=14).contains(&n100) {
        many
    } else if n10 == 1 {
        one
    } else if (2..=4).contains(&n10) {
        few
    } else {
        many
    };
    format!("{} {}", n, word)
}

fn tracks_word(n: usize) -> String {
    plural_ru(n, "трек", "трека", "треков")
}

fn duration_text(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0 мин".into();
    }
    let total_min = (secs / 60.0).round() as u64;
    let h = total_min / 60;
    let m = total_min % 60;
    if h > 0 {
        format!("{} ч {} мин", h, m)
    } else {
        format!("{} мин", m.max(1))
    }
}

fn total_duration(tracks: &[Track]) -> f64 {
    tracks.iter().map(|t| t.duration.max(0.0)).sum()
}

fn measure_h(ui: &Ui, text: &str, font: FontId, max_w: f32) -> f32 {
    ui.fonts(|f| f.layout(text.to_string(), font, Color32::WHITE, max_w).size().y)
}

fn recent_tracks(store: &Store) -> Vec<Track> {
    let mut out: Vec<Track> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for v in &store.state.history {
        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
        if id.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        if let Some(t) = store.find_track(id) {
            out.push(t);
        }
        if out.len() >= 12 {
            break;
        }
    }
    out
}

fn section_head(ui: &mut Ui, pal: &Palette, title: &str, sub: Option<&str>, more: Option<&str>) -> bool {
    let w = ui.available_width();
    let h = if sub.is_some() { 48.0 } else { 32.0 };
    ui.add_space(24.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter().clone();
    let ty = if sub.is_some() { rect.top() + 12.0 } else { rect.center().y };
    p.text(pos2(rect.left() + 2.0, ty), Align2::LEFT_CENTER, title, f_bold(18.0), pal.text);
    if let Some(s) = sub {
        p.text(pos2(rect.left() + 2.0, rect.top() + 34.0), Align2::LEFT_CENTER, s, f_rg(12.5), pal.text2);
    }
    let mut clicked = false;
    if let Some(m) = more {
        let font = f_sb(12.5);
        let tw = text_w(ui, m, font.clone());
        let r = Rect::from_min_size(pos2(rect.right() - tw - 26.0 - 4.0, rect.top() + 3.0), vec2(tw + 30.0, 28.0));
        let resp = ui.interact(r, Id::new(("more", title)), Sense::click());
        if resp.hovered() {
            p.rect_filled(r, CornerRadius::same(6), pal.surface);
        }
        p.text(pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, m, font, if resp.hovered() { pal.text } else { pal.text2 });
        icon(&p, pos2(r.right() - 10.0, r.center().y), 10.0, IC_CHEV_R, if resp.hovered() { pal.text } else { pal.text2 });
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        clicked = resp.clicked();
    }
    ui.add_space(12.0);
    clicked
}

fn page_head(ui: &mut Ui, pal: &Palette, eyebrow: &str, title: &str, sub: &str) -> Rect {
    ui.add_space(10.0);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 118.0), Sense::hover());
    let p = ui.painter().clone();
    p.circle_filled(pos2(rect.left() + 6.0, rect.top() + 11.0), 3.0, pal.accent);
    p.text(pos2(rect.left() + 15.0, rect.top() + 11.0), Align2::LEFT_CENTER, eyebrow, f_sb(12.5), pal.text2);
    p.text(pos2(rect.left() + 1.0, rect.top() + 26.0), Align2::LEFT_TOP, title, f_bold(30.0), pal.text);
    paragraph(ui, pos2(rect.left() + 2.0, rect.top() + 70.0), (w - 8.0).max(120.0), sub, f_rg(13.0), pal.text2);
    ui.add_space(8.0);
    rect
}

fn grid_cols(avail: f32, min_w: f32, gap: f32) -> usize {
    (((avail + gap) / (min_w + gap)).floor() as usize).max(1)
}

impl TishoraApp {
    fn go(&mut self, v: View) {
        if self.open_playlist.is_some() || self.view != v {
            self.nav_back.push((self.view, self.open_playlist.clone()));
            self.nav_fwd.clear();
        }
        if v == View::Home && (self.view != View::Home || self.open_playlist.is_some()) {
            self.home_enter = Instant::now();
        }
        self.view = v;
        self.open_playlist = None;
    }

    fn open_playlist_nav(&mut self, pl: Playlist) {
        self.nav_back.push((self.view, self.open_playlist.clone()));
        self.nav_fwd.clear();
        self.open_playlist = Some(pl);
    }

    fn back(&mut self) {
        if let Some((v, pl)) = self.nav_back.pop() {
            self.nav_fwd.push((self.view, self.open_playlist.clone()));
            self.view = v;
            self.open_playlist = pl;
            if self.view == View::Home && self.open_playlist.is_none() {
                self.home_enter = Instant::now();
            }
        }
    }

    fn forward(&mut self) {
        if let Some((v, pl)) = self.nav_fwd.pop() {
            self.nav_back.push((self.view, self.open_playlist.clone()));
            self.view = v;
            self.open_playlist = pl;
            if self.view == View::Home && self.open_playlist.is_none() {
                self.home_enter = Instant::now();
            }
        }
    }

    fn draw_cover(&mut self, p: &egui::Painter, rect: Rect, radius: u8, url: &str, tint: Color32, label: &str, under: Color32) {
        if !url.is_empty() {
            if let Some(tex) = self.covers.get(url) {
                p.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                return;
            }
            if !self.cover_pending.contains(url) && self.cover_pending.len() < 200 {
                self.cover_pending.insert(url.to_string());
                let tx = self.tx.clone();
                let u = url.to_string();
                thread::spawn(move || {
                    let res = api::http_bytes(&u, 12);
                    let _ = tx.send(Msg::Cover(u, res));
                });
            }
        }
        let base = if tint == Color32::TRANSPARENT { mix(self.pal.surface2, self.pal.bg, 0.2) } else { tint };
        let p2 = p.with_clip_rect(rect);
        p2.rect_filled(rect, CornerRadius::same(radius), base);
        if tint != Color32::TRANSPARENT {
            let w = rect.width();
            let h = rect.height();
            p2.circle_filled(pos2(rect.right() - w * 0.20, rect.top() + h * 0.26), w * 0.40, alpha(Color32::WHITE, 0.08));
            p2.circle_filled(pos2(rect.left() + w * 0.18, rect.bottom() - h * 0.14), w * 0.44, alpha(Color32::BLACK, 0.16));
            p2.circle_filled(pos2(rect.left() + w * 0.60, rect.bottom() - h * 0.36), w * 0.26, alpha(Color32::WHITE, 0.05));
            mask_corners(p, rect, radius as f32, under);
        }
        if label == "@logo" {
            let s = rect.width().min(rect.height()) * 0.52;
            let lr = Rect::from_center_size(rect.center(), vec2(s, s));
            let logo = self.logo.clone();
            paint_tex(&p2, &logo, lr);
        } else if let Some(pid) = label.strip_prefix("@pl:") {
            // Плейлист без обложки: логотип сервиса по центру градиентной плитки.
            let s = rect.width().min(rect.height()) * 0.34;
            let lr = Rect::from_center_size(rect.center(), vec2(s, s));
            if let Some(tex) = self.logos.get(pid).cloned() {
                paint_tex(&p2, &tex, lr);
            } else {
                let logo = self.logo.clone();
                paint_tex(&p2, &logo, lr);
            }
        } else if !label.is_empty() {
            let fs = (rect.width().min(rect.height()) * 0.22).clamp(10.0, 34.0);
            let lp = pos2(rect.left() + rect.width() * 0.085, rect.bottom() - rect.height() * 0.085);
            p2.text(lp, Align2::LEFT_BOTTOM, label, f_bold(fs), alpha(Color32::WHITE, 0.88));
        }
    }

    fn apply_style(&self, ctx: &egui::Context) {
        let pal = self.pal;
        let mut style = (*ctx.style()).clone();
        let mut v = if pal.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = pal.bg;
        v.window_fill = mix(pal.surface2, pal.bg, 0.25);
        v.window_stroke = Stroke::new(1.0, pal.border);
        v.window_corner_radius = CornerRadius::same(16);
        if pal.bg.a() < 255 {
            v.window_shadow = egui::Shadow {
                offset: [0, 9],
                blur: 28,
                spread: 1,
                color: alpha(Color32::BLACK, 0.36),
            };
        }
        v.extreme_bg_color = mix(pal.surface2, pal.bg, 0.25);
        v.override_text_color = Some(pal.text);
        v.hyperlink_color = pal.accent2;
        v.widgets.noninteractive.bg_fill = pal.surface;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.text);
        v.widgets.inactive.bg_fill = alpha(pal.text, 0.16);
        v.widgets.inactive.weak_bg_fill = pal.surface2;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text2);
        v.widgets.hovered.bg_fill = alpha(pal.text, 0.28);
        v.widgets.hovered.weak_bg_fill = pal.surface2;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, alpha(pal.accent, 0.5));
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
        v.widgets.active.bg_fill = pal.accent;
        v.widgets.active.weak_bg_fill = pal.accent;
        v.widgets.active.bg_stroke = Stroke::new(1.0, pal.accent);
        // На залитой акцентом кнопке (в т.ч. выбранной вкладке) текст должен
        // контрастировать с акцентом, а не совпадать с ним по яркости.
        v.widgets.active.fg_stroke = Stroke::new(1.0, pal.on_accent);
        v.selection.bg_fill = alpha(pal.accent, 0.35);
        v.selection.stroke = Stroke::new(1.0, pal.accent);
        style.visuals = v;
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 7.0);
        let mut scroll = egui::style::ScrollStyle::floating();
        scroll.bar_width = 7.0;
        scroll.floating_width = 4.0;
        scroll.floating_allocated_width = 0.0;
        scroll.bar_inner_margin = 4.0;
        scroll.dormant_handle_opacity = 0.0;
        scroll.active_handle_opacity = 0.55;
        scroll.interact_handle_opacity = 0.85;
        scroll.dormant_background_opacity = 0.0;
        scroll.active_background_opacity = 0.0;
        scroll.interact_background_opacity = 0.0;
        scroll.foreground_color = false;
        style.spacing.scroll = scroll;
        ctx.set_style(style);
    }

    fn titlebar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let mut goto_update = false;
        egui::TopBottomPanel::top("titlebar")
            .exact_height(36.0)
            .frame(Frame::new().fill(mix(pal.bg, pal.bg2, 0.35)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, alpha(pal.text, 0.05)));
                let lr = Rect::from_min_size(pos2(rect.left() + 12.0, rect.center().y - 10.0), vec2(20.0, 20.0));
                paint_tex(&p, &self.logo, lr);
                p.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, "Tishora", f_sb(13.5), pal.text);
                p.text(
                    pos2(rect.left() + 96.0, rect.center().y + 0.5),
                    Align2::LEFT_CENTER,
                    format!("v{}", APP_VERSION),
                    f_rg(11.5),
                    text3(&pal),
                );
                let drag = Rect::from_min_max(pos2(rect.left() + 150.0, rect.top()), pos2(rect.right() - 138.0, rect.bottom()));
                let resp = ui.interact(drag, Id::new("titlebar-drag"), Sense::click_and_drag());
                if resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if resp.double_clicked() {
                    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
                }
                if let Some(info) = self.update.info.clone() {
                    let label = format!("Обновить до {}", info.version);
                    let font = f_sb(12.0);
                    let tw = text_w(ui, &label, font);
                    let w = tw + 54.0;
                    let r = Rect::from_center_size(pos2(rect.right() - 138.0 - 10.0 - w / 2.0, rect.center().y), vec2(w, 24.0));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
                    if paint_btn(&mut child, &pal, Id::new("titlebar-upd"), r, &label, Some(IC_DOWNLOAD), BK::Soft, true, 12.0, 8).clicked() {
                        goto_update = true;
                    }
                }
                for (i, kind) in ["min", "max", "close"].iter().enumerate() {
                    let bx = rect.right() - 46.0 * (3.0 - i as f32);
                    let r = Rect::from_min_max(pos2(bx, rect.top()), pos2(bx + 46.0, rect.bottom()));
                    let rr = ui.interact(r, Id::new(("winbtn", i)), Sense::click());
                    let hov = rr.hovered();
                    if hov {
                        p.rect_filled(
                            r,
                            CornerRadius::ZERO,
                            if *kind == "close" { Color32::from_rgb(0xd6, 0x3a, 0x45) } else { pal.surface2 },
                        );
                    }
                    let col = if hov && *kind == "close" { Color32::WHITE } else { pal.text2 };
                    let c = r.center();
                    match *kind {
                        "min" => {
                            p.line_segment([c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)], Stroke::new(1.3, col));
                        }
                        "max" => {
                            p.rect(
                                Rect::from_center_size(c, vec2(9.0, 9.0)),
                                CornerRadius::same(1),
                                Color32::TRANSPARENT,
                                Stroke::new(1.3, col),
                                StrokeKind::Inside,
                            );
                        }
                        _ => {
                            p.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], Stroke::new(1.3, col));
                            p.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], Stroke::new(1.3, col));
                        }
                    }
                    if rr.clicked() {
                        match *kind {
                            "min" => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                            "max" => {
                                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
                            }
                            _ => {
                                self.store.save();
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        }
                    }
                }
            });
        if goto_update {
            self.update_dialog = true;
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let mut go: Option<View> = None;
        let mut pl_open: Option<Playlist> = None;
        let pls = self.store.all_playlists();
        let connected: Vec<&'static str> = self.store.connected_ids();
        let liked_count = self.store.state.liked.len();
        let mut current_pl: Option<String> = self.open_playlist.as_ref().map(|p| p.id.clone());
        let nav = [
            (View::Home, IC_HOME, "Главная"),
            (View::Wave, IC_SPARKLES, "Моя волна"),
            (View::Search, IC_SEARCH, "Поиск"),
            (View::Library, IC_LIBRARY, "Библиотека"),
            (View::Liked, IC_HEART_O, "Мне нравится"),
            (View::Local, IC_FOLDER, "Локальные файлы"),
        ];
        egui::SidePanel::left("sidebar")
            .exact_width(SIDEBAR_W)
            .resizable(false)
            .frame(Frame::new().fill(pal.bg2))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                p.line_segment(
                    [pos2(rect.right() - 0.5, rect.top()), pos2(rect.right() - 0.5, rect.bottom())],
                    Stroke::new(1.0, pal.border),
                );
                let left = rect.left() + 14.0;
                let right = rect.right() - 14.0;
                let mut y = rect.top() + 18.0;

                // Бренд
                let brand_r = Rect::from_min_size(pos2(left, y), vec2(right - left, 34.0));
                let brand = ui.interact(brand_r, Id::new("side-brand"), Sense::click());
                paint_tex(&p, &self.logo, Rect::from_min_size(pos2(left + 6.0, y + 1.0), vec2(30.0, 30.0)));
                p.text(pos2(left + 46.0, y + 16.0), Align2::LEFT_CENTER, "Tishora", f_bold(20.0), pal.text);
                if brand.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if brand.clicked() {
                    go = Some(View::Home);
                }
                y += 34.0 + 20.0;

                // Навигация
                for (i, (v, ic, label)) in nav.iter().enumerate() {
                    let r = Rect::from_min_size(pos2(left, y), vec2(right - left, 38.0));
                    let resp = ui.interact(r, Id::new(("side-nav", i)), Sense::click());
                    let active = current_pl.is_none() && self.view == *v;
                    if active {
                        p.rect_filled(r, CornerRadius::same(8), pal.surface2);
                    } else if resp.hovered() {
                        p.rect_filled(r, CornerRadius::same(8), pal.surface);
                    }
                    icon(
                        &p,
                        pos2(r.left() + 19.0, r.center().y),
                        16.5,
                        ic,
                        if active { pal.accent } else if resp.hovered() { pal.text } else { pal.text2 },
                    );
                    p.text(
                        pos2(r.left() + 38.0, r.center().y),
                        Align2::LEFT_CENTER,
                        *label,
                        f_sb(13.5),
                        if active || resp.hovered() { pal.text } else { pal.text2 },
                    );
                    if *v == View::Liked && liked_count > 0 {
                        p.text(
                            pos2(r.right() - 10.0, r.center().y),
                            Align2::RIGHT_CENTER,
                            liked_count.to_string(),
                            f_rg(11.5),
                            text3(&pal),
                        );
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        go = Some(*v);
                    }
                    y += 40.0;
                }
                y += 6.0;

                // Нижние карточки
                let foot_y = rect.bottom() - 12.0 - 94.0;
                let mid_bottom = foot_y - 12.0;
                let mid_rect = Rect::from_min_max(pos2(rect.left() + 8.0, y), pos2(rect.right() - 8.0, mid_bottom));
                let mut scroll_ui = ui.new_child(egui::UiBuilder::new().max_rect(mid_rect));
                ScrollArea::vertical()
                    .id_salt("side-scroll")
                    .auto_shrink([false, false])
                    .show(&mut scroll_ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                        ui.set_width(ui.available_width());
                        // Compact provider accordions instead of one always-visible
                        // navigation row per playlist.
                        let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
                        let sp = ui.painter().clone();
                        sp.text(pos2(hr.left() + 8.0, hr.center().y + 1.0), Align2::LEFT_CENTER, "Плейлисты", f_sb(11.5), text3(&pal));
                        let plus_r = Rect::from_center_size(pos2(hr.right() - 17.0, hr.center().y), vec2(24.0, 24.0));
                        if icon_button(ui, Id::new("side-newpl"), plus_r, IC_PLUS, 12.5, &pal, false, true).clicked() {
                            go = Some(View::Library);
                        }
                        ui.add_space(3.0);
                        for (sid, title) in [("yandex", "Яндекс Плейлисты"), ("vk", "VK Плейлисты"), ("spotify", "Spotify Плейлисты")] {
                            let service_playlists: Vec<&Playlist> = pls.iter().filter(|pl| pl.provider == sid).collect();
                            if service_playlists.is_empty() && !self.has_service(sid) {
                                continue;
                            }
                            let open = !self.collapsed_playlist_groups.contains(sid);
                            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
                            if resp.hovered() { sp.rect_filled(r, CornerRadius::same(7), pal.surface); }
                            icon(&sp, pos2(r.left() + 16.0, r.center().y), 10.0, if open { IC_CHEV_D } else { IC_CHEV_R }, pal.text2);
                            if let Some(tex) = self.logos.get(sid) {
                                paint_tex(&sp, tex, Rect::from_center_size(pos2(r.left() + 34.0, r.center().y), vec2(17.0, 17.0)));
                            }
                            sp.text(pos2(r.left() + 48.0, r.center().y), Align2::LEFT_CENTER, title, f_sb(12.0), if resp.hovered() { pal.text } else { pal.text2 });
                            sp.text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, service_playlists.len().to_string(), f_rg(10.5), text3(&pal));
                            if resp.clicked() {
                                if open { self.collapsed_playlist_groups.insert(sid); }
                                else { self.collapsed_playlist_groups.remove(sid); }
                            }
                            if open {
                                for pl in service_playlists {
                                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
                                    if !ui.is_rect_visible(r) { continue; }
                                    let active = current_pl.as_deref() == Some(pl.id.as_str());
                                    if active { sp.rect_filled(r, CornerRadius::same(7), pal.surface2); }
                                    else if resp.hovered() { sp.rect_filled(r, CornerRadius::same(7), pal.surface); }
                                    let title = ellipsize(ui, &pl.title, &f_rg(12.5), r.width() - 54.0);
                                    sp.text(pos2(r.left() + 28.0, r.center().y), Align2::LEFT_CENTER, title, f_rg(12.5), if active || resp.hovered() { pal.text } else { pal.text2 });
                                    if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
                                    if resp.clicked() { pl_open = Some(pl.clone()); }
                                }
                            }
                        }
                        // Сервисы
                        ui.add_space(12.0);
                        let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                        let sp = ui.painter().clone();
                        sp.text(pos2(hr.left() + 8.0, hr.center().y), Align2::LEFT_CENTER, "Сервисы", f_sb(11.5), text3(&pal));
                        ui.add_space(3.0);
                        for (sid, sname) in [("spotify", "Spotify"), ("yandex", "Яндекс"), ("vk", "VK")] {
                            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 33.0), Sense::click());
                            if !ui.is_rect_visible(r) {
                                continue;
                            }
                            if resp.hovered() {
                                sp.rect_filled(r, CornerRadius::same(8), pal.surface);
                            }
                            let ir = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - 12.0), vec2(24.0, 24.0));
                            sp.rect_filled(ir, CornerRadius::same(7), mix(pal.surface2, prov_tint(sid), 0.22));
                            if let Some(tex) = self.logos.get(sid) {
                                paint_tex(&sp, tex, ir.shrink(4.0));
                            }
                            sp.text(
                                pos2(r.left() + 40.0, r.center().y),
                                Align2::LEFT_CENTER,
                                sname,
                                f_rg(13.0),
                                if resp.hovered() { pal.text } else { pal.text2 },
                            );
                            let on = connected.contains(&sid);
                            sp.circle_filled(
                                pos2(r.right() - 15.0, r.center().y),
                                3.0,
                                if on { green_on() } else { alpha(pal.text, 0.18) },
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                go = Some(View::Services);
                            }
                        }
                    });

                // Нижние ссылки
                p.line_segment([pos2(left, foot_y), pos2(right, foot_y)], Stroke::new(1.0, pal.border));
                let foot_items: [(View, &str, &str, String, &str); 2] = [
                    (View::Versions, IC_SPARKLES, "Что нового", format!("Версия {}", APP_VERSION), ""),
                    (View::Settings, IC_PALETTE, "Студия тем", "Цвет и оформление".into(), ""),
                ];
                for (i, (v, ic, title, small, _)) in foot_items.iter().enumerate() {
                    let r = Rect::from_min_size(pos2(left - 6.0, foot_y + 8.0 + i as f32 * 44.0), vec2(right - left + 12.0, 42.0));
                    let resp = ui.interact(r, Id::new(("side-foot", i)), Sense::click());
                    if resp.hovered() {
                        p.rect(r, CornerRadius::same(9), pal.surface, Stroke::new(1.0, pal.border), StrokeKind::Inside);
                    }
                    let ir = Rect::from_min_size(pos2(r.left() + 6.0, r.center().y - 15.0), vec2(30.0, 30.0));
                    p.rect_filled(ir, CornerRadius::same(7), pal.surface2);
                    icon(&p, ir.center(), 14.5, ic, pal.text2);
                    p.text(pos2(r.left() + 46.0, r.center().y - 8.0), Align2::LEFT_CENTER, *title, f_sb(12.5), pal.text);
                    p.text(pos2(r.left() + 46.0, r.center().y + 7.5), Align2::LEFT_CENTER, small, f_rg(11.0), text3(&pal));
                    icon(&p, pos2(r.right() - 14.0, r.center().y), 10.5, IC_CHEV_R, text3(&pal));
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        go = Some(*v);
                    }
                }
                let _ = &mut current_pl;
            });
        if let Some(pl) = pl_open {
            self.open_playlist_nav(pl);
        } else if let Some(v) = go {
            if v == View::Home && self.open_playlist.is_none() && self.view == View::Home {
                // уже на главной — просто закрываем плейлист
                self.open_playlist = None;
            } else {
                self.go(v);
            }
        }
    }

    fn topbar(&mut self, ui: &mut Ui, bar: Rect) {
        let pal = self.pal;
        let p = ui.painter().clone();
        let cy = bar.center().y;
        let left = bar.left() + 28.0;
        let right = bar.right() - 28.0;

        // Назад / вперёд
        let back_r = Rect::from_min_size(pos2(left, cy - 17.0), vec2(34.0, 34.0));
        if icon_button(ui, Id::new("tb-back"), back_r, IC_CHEV_L, 16.0, &pal, false, !self.nav_back.is_empty()).clicked() {
            self.back();
        }
        let fwd_r = Rect::from_min_size(pos2(left + 34.0, cy - 17.0), vec2(34.0, 34.0));
        if icon_button(ui, Id::new("tb-fwd"), fwd_r, IC_CHEV_R, 16.0, &pal, false, !self.nav_fwd.is_empty()).clicked() {
            self.forward();
        }

        // Правая группа — считаем ширину заранее, чтобы поиску осталось место
        let theme_idx = THEMES.iter().position(|(id, _)| *id == self.store.state.theme).unwrap_or(0);
        let theme_name = THEMES[theme_idx].1;
        let pill_w = 20.0 + 10.0 + 7.0 + text_w(ui, theme_name, f_sb(12.5));
        let update_w = self
            .update
            .info
            .as_ref()
            .map(|info| 18.0 + 16.0 + 6.0 + text_w(ui, &format!("Обновить до {}", info.version), f_sb(12.5)) + 8.0 + text_w(ui, &format!("v{}", info.version), f_sb(10.5)) + 18.0)
            .unwrap_or(0.0);
        let right_total = 32.0 + 4.0 + 34.0 + 2.0 + 34.0 + 2.0 + 34.0 + 2.0 + pill_w + 6.0 + if update_w > 0.0 { update_w + 8.0 } else { 0.0 };
        let search_left = left + 76.0;
        let search_w = (right - right_total - 16.0 - search_left).clamp(150.0, 340.0);
        let search_r = Rect::from_min_size(pos2(search_left, cy - 18.0), vec2(search_w, 36.0));
        rrect(&p, search_r, 8, pal.surface, pal.border);
        icon(&p, pos2(search_r.left() + 16.0, cy), 14.0, IC_SEARCH, text3(&pal));
        let edit_rect = Rect::from_min_max(pos2(search_r.left() + 32.0, search_r.top() + 1.0), pos2(search_r.right() - 56.0, search_r.bottom() - 1.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
        child.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let te = TextEdit::singleline(&mut self.query)
                .id(Id::new("top-search"))
                .frame(false)
                .hint_text(RichText::new("Что послушаем?").color(text3(&pal)))
                .font(f_rg(13.0))
                .desired_width(edit_rect.width())
                .vertical_align(Align::Center)
                .margin(Margin::symmetric(0, 8));
            let resp = ui.add(te);
            if resp.changed() && self.view != View::Search {
                self.go(View::Search);
            }
            if resp.gained_focus() && self.view != View::Search {
                self.go(View::Search);
            }
        });
        // Подсказка Ctrl K
        let kbd_font = f_sb(10.0);
        let kw = text_w(ui, "Ctrl K", kbd_font.clone()) + 12.0;
        let kbd_r = Rect::from_center_size(pos2(search_r.right() - 8.0 - kw / 2.0, cy), vec2(kw, 18.0));
        p.rect(kbd_r, CornerRadius::same(5), pal.surface2, Stroke::new(1.0, pal.border), StrokeKind::Inside);
        p.text(kbd_r.center(), Align2::CENTER_CENTER, "Ctrl K", kbd_font, text3(&pal));

        // Правая группа
        let mut rx = right;
        // Аватар
        rx -= 32.0;
        let av_r = Rect::from_min_size(pos2(rx, cy - 16.0), vec2(32.0, 32.0));
        let av = ui.interact(av_r, Id::new("tb-avatar"), Sense::click());
        rrect(&p, av_r, 8, if av.hovered() { mix(pal.surface2, pal.text, 0.06) } else { pal.surface2 }, pal.border);
        let av_letter = self
            .store
            .providers
            .yandex_lib
            .user
            .as_ref()
            .map(|u| if !u.name.is_empty() { u.name.clone() } else { u.login.clone() })
            .or_else(|| self.store.providers.vk_lib.user.as_ref().map(|u| u.name.clone()))
            .or_else(|| self.store.providers.spotify_lib.user.as_ref().map(|u| u.name.clone()))
            .filter(|s| !s.trim().is_empty())
            .map(|s| first_letter(&s))
            .unwrap_or_else(|| "T".into());
        p.text(av_r.center(), Align2::CENTER_CENTER, av_letter, f_sb(12.5), pal.text);
        if av.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if av.clicked() {
            self.go(View::Settings);
        }
        rx -= 4.0;
        // Настройки
        rx -= 34.0;
        if icon_button(ui, Id::new("tb-settings"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), IC_SETTINGS, 16.0, &pal, self.view == View::Settings && self.open_playlist.is_none(), true).clicked() {
            self.go(View::Settings);
        }
        rx -= 2.0;
        // Очередь → экран «Сейчас играет»
        rx -= 34.0;
        if icon_button(ui, Id::new("tb-queue"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), IC_QUEUE, 16.0, &pal, false, true).clicked() {
            self.now_playing = true;
        }
        rx -= 2.0;
        // Студия тем
        rx -= 34.0;
        if icon_button(ui, Id::new("tb-palette"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), IC_PALETTE, 16.0, &pal, false, true).clicked() {
            self.go(View::Settings);
        }
        rx -= 2.0;
        // Пилюля темы
        rx -= pill_w;
        let pill_r = Rect::from_min_size(pos2(rx, cy - 17.0), vec2(pill_w, 34.0));
        let pill = ui.interact(pill_r, Id::new("tb-theme-pill"), Sense::click());
        rrect(&p, pill_r, 8, if pill.hovered() { pal.surface2 } else { pal.surface }, pal.border);
        p.circle_filled(pos2(pill_r.left() + 15.0, cy), 5.0, pal.accent);
        p.text(pos2(pill_r.left() + 27.0, cy), Align2::LEFT_CENTER, theme_name, f_sb(12.5), pal.text);
        if pill.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if pill.clicked() {
            let next = THEMES[(theme_idx + 1) % THEMES.len()].0;
            self.store.state.theme = next.to_string();
            self.store.save();
        }
        rx -= 6.0;
        // Кнопка обновления (если есть)
        if let Some(info) = self.update.info.clone() {
            rx -= update_w;
            let ur = Rect::from_min_size(pos2(rx, cy - 17.0), vec2(update_w, 34.0));
            let label = format!("Обновить до {}", info.version);
            let mut total_w = 0.0;
            let f1 = f_sb(12.5);
            let f2 = f_sb(10.5);
            let ver = format!("v{}", info.version);
            total_w += 16.0 + 6.0 + text_w(ui, &label, f1.clone()) + 8.0 + text_w(ui, &ver, f2.clone());
            let x0 = ur.center().x - total_w / 2.0;
            let resp = ui.interact(ur, Id::new("tb-update"), Sense::click());
            p.rect_filled(ur, CornerRadius::same(8), if resp.hovered() { mix(pal.accent, pal.text, 0.12) } else { pal.accent });
            icon(&p, pos2(x0 + 8.0, cy), 14.0, IC_DOWNLOAD, pal.on_accent);
            let tx = x0 + 16.0 + 6.0;
            p.text(pos2(tx, cy), Align2::LEFT_CENTER, &label, f1, pal.on_accent);
            let vx = tx + text_w(ui, &label, f_sb(12.5)) + 8.0;
            p.text(pos2(vx, cy), Align2::LEFT_CENTER, &ver, f2, alpha(pal.on_accent, 0.7));
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                self.update_dialog = true;
            }
        }
    }

    fn player_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let track = self.now_track();
        let cbar = mix(pal.bg, pal.bg2, 0.82);
        egui::TopBottomPanel::bottom("player")
            .exact_height(PLAYER_H)
            .frame(Frame::new().fill(cbar))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, pal.border));
                let cy = rect.center().y;
                let cx = rect.center().x;

                // ---------------- слева: обложка, название, лайк
                let left_end = (cx - 216.0).max(rect.left() + 220.0);
                let cover_r = Rect::from_min_size(pos2(rect.left() + 24.0, cy - 23.0), vec2(46.0, 46.0));
                let (title, artist, cover_url, tint, letter) = match &track {
                    Some(t) => (
                        t.title.clone(),
                        t.artist.clone(),
                        t.cover.clone(),
                        prov_tint(&t.provider),
                        first_letter(&t.title),
                    ),
                    None => ("Tishora".to_string(), "Выберите трек".to_string(), String::new(), Color32::TRANSPARENT, "@logo".to_string()),
                };
                let cbar = cbar;
                self.draw_cover(&p, cover_r, 7, &cover_url, tint, &letter, cbar);
                let cov_resp = ui.interact(Rect::from_min_size(pos2(rect.left() + 16.0, cy - 31.0), vec2(62.0, 62.0)), Id::new("pb-cover"), Sense::click());
                if cov_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if cov_resp.clicked() {
                    self.now_playing = true;
                }
                let tx = cover_r.right() + 12.0;
                let text_max = (left_end - tx - 40.0).max(40.0);
                let title_font = f_sb(13.5);
                let title_fit = ellipsize(ui, &title, &title_font, text_max - 26.0);
                p.text(pos2(tx, cy - 9.0), Align2::LEFT_CENTER, &title_fit, title_font.clone(), pal.text);
                if track.is_some() {
                    let tw = text_w(ui, &title_fit, title_font) + 6.0;
                    if tw + 24.0 < text_max {
                        let hq = Rect::from_min_size(pos2(tx + tw, cy - 16.0), vec2(22.0, 13.0));
                        p.rect(hq, CornerRadius::same(4), Color32::TRANSPARENT, Stroke::new(1.0, alpha(pal.text, 0.25)), StrokeKind::Inside);
                        p.text(hq.center(), Align2::CENTER_CENTER, "HQ", f_sb(8.0), text3(&pal));
                    }
                }
                let artist_fit = ellipsize(ui, &artist, &f_rg(12.0), text_max);
                p.text(pos2(tx, cy + 10.0), Align2::LEFT_CENTER, artist_fit, f_rg(12.0), pal.text2);
                if let Some(t) = &track {
                    let liked = self.store.is_liked(&t.id);
                    let hr = Rect::from_center_size(pos2(left_end - 14.0, cy), vec2(32.0, 32.0));
                    let hresp = ui.interact(hr, Id::new("pb-like"), Sense::click());
                    if hresp.hovered() {
                        p.rect_filled(hr, CornerRadius::same(8), pal.surface2);
                    }
                    icon(&p, hr.center(), 16.0, if liked { IC_HEART } else { IC_HEART_O }, if liked { heart_col() } else if hresp.hovered() { pal.text } else { pal.text2 });
                    if hresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if hresp.clicked() {
                        self.toggle_like(&t.id);
                    }
                }

                // ---------------- центр: управление и таймлайн
                let dur = if self.play.duration > 0.0 {
                    self.play.duration
                } else {
                    track.as_ref().map(|t| t.duration).unwrap_or(0.0)
                };
                let frac = if dur > 0.0 { (self.play.pos / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
                let half = 200.0_f32.min((cx - rect.left() - 240.0).max(150.0)).min((rect.right() - cx - 240.0).max(150.0));
                let playing = self.play.state == PlayState::Playing;
                let loading = self.pending_play.is_some() || self.play.state == PlayState::Loading;
                let ctrl_y = cy - 14.0;

                // Шафл и повтор — по краям группы.
                let shuffle_on = self.store.state.shuffle;
                let repeat_on = self.store.state.repeat != "off";
                let shuf_r = Rect::from_center_size(pos2(cx - 78.0, ctrl_y), vec2(34.0, 34.0));
                if icon_button(ui, Id::new("pb-shuffle"), shuf_r, IC_SHUFFLE, 16.0, &pal, shuffle_on, true).clicked() {
                    self.store.state.shuffle = !self.store.state.shuffle;
                    self.store.save();
                }
                let rep_r = Rect::from_center_size(pos2(cx + 78.0, ctrl_y), vec2(34.0, 34.0));
                if icon_button(ui, Id::new("pb-repeat"), rep_r, IC_REPEAT, 16.0, &pal, repeat_on, true).clicked() {
                    self.store.state.repeat = match self.store.state.repeat.as_str() {
                        "off" => "all".into(),
                        "all" => "one".into(),
                        _ => "off".into(),
                    };
                    self.store.save();
                }
                if self.store.state.repeat == "one" {
                    p.circle_filled(pos2(rep_r.right() - 7.0, rep_r.top() + 7.0), 5.5, pal.accent);
                    p.text(pos2(rep_r.right() - 7.0, rep_r.top() + 7.0), Align2::CENTER_CENTER, "1", f_bold(7.5), pal.on_accent);
                }

                // Назад · Play/Pause · Вперёд — анимированные кнопки.
                if transport_button(ui, &pal, Id::new("pb-prev"), pos2(cx - 38.0, ctrl_y), 17.0, TKind::Prev, false, false, 0.0, self.pulse_prev).clicked() {
                    self.pulse_prev = Some(Instant::now());
                    self.prev_track();
                }
                if transport_button(ui, &pal, Id::new("pb-play"), pos2(cx, ctrl_y), 20.0, TKind::Play, playing, loading, frac, self.pulse_play).clicked() {
                    self.pulse_play = Some(Instant::now());
                    self.toggle_play();
                }
                if transport_button(ui, &pal, Id::new("pb-next"), pos2(cx + 38.0, ctrl_y), 17.0, TKind::Next, false, false, 0.0, self.pulse_next).clicked() {
                    self.pulse_next = Some(Instant::now());
                    self.next_track(false);
                }

                let mut seek_to: Option<f64> = None;
                let bar_left = cx - half + 26.0;
                let bar_right = cx + half - 26.0;
                let bar_rect = Rect::from_min_max(pos2(bar_left, cy + 20.0), pos2(bar_right, cy + 28.0));
                let prg = ui.interact(bar_rect, Id::new("pb-seek"), Sense::click_and_drag());
                let pcy = bar_rect.center().y;
                let track_bar = Rect::from_min_max(pos2(bar_left, pcy - 2.0), pos2(bar_right, pcy + 2.0));
                p.rect_filled(track_bar, CornerRadius::same(2), track_col(&pal));
                let active_seek = prg.clicked() || prg.dragged() || prg.drag_stopped();
                let nf = if active_seek {
                    ctx.input(|i| i.pointer.interact_pos()).map(|m| ((m.x - bar_left) / (bar_right - bar_left)).clamp(0.0, 1.0)).unwrap_or(frac)
                } else {
                    frac
                };
                if nf > 0.001 {
                    p.rect_filled(Rect::from_min_max(track_bar.min, pos2(bar_left + (bar_right - bar_left) * nf, track_bar.bottom())), CornerRadius::same(2), pal.accent);
                }
                if prg.hovered() || prg.dragged() || prg.drag_stopped() {
                    p.circle_filled(pos2(bar_left + (bar_right - bar_left) * nf, pcy), 5.0, pal.text);
                }
                if prg.drag_stopped() || prg.clicked() {
                    if dur > 0.0 {
                        seek_to = Some(nf as f64 * dur);
                    }
                }
                let shown_pos = if prg.dragged() && dur > 0.0 { nf as f64 * dur } else { self.play.pos };
                p.text(pos2(bar_left - 10.0, pcy), Align2::RIGHT_CENTER, fmt_time(shown_pos), f_sb(11.0), text3(&pal));
                p.text(pos2(bar_right + 10.0, pcy), Align2::LEFT_CENTER, fmt_time(dur), f_sb(11.0), text3(&pal));
                if let Some(t) = seek_to {
                    self.audio.send(AudioCmd::Seek(t));
                }

                // ---------------- справа: текст, очередь, громкость, полноэкранный режим
                let mut rx = rect.right() - 24.0;
                rx -= 34.0;
                if icon_button(ui, Id::new("pb-full"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), IC_FULLSCREEN, 15.5, &pal, false, true).clicked() {
                    self.now_playing = true;
                }
                // громкость
                let vol_w = 72.0_f32.min((rx - (cx + half + 12.0) - 90.0).max(36.0));
                let vol_r = Rect::from_min_size(pos2(rx - 8.0 - vol_w, cy - 14.0), vec2(vol_w, 28.0));
                let (vresp, nvf) = draw_slider(ui, &pal, Id::new("pb-vol"), vol_r, if self.store.state.muted { 0.0 } else { self.store.state.volume }, true);
                if vresp.dragged() || vresp.clicked() {
                    self.store.state.volume = nvf;
                    self.store.state.muted = false;
                    self.audio.send(AudioCmd::SetVolume(nvf));
                }
                if vresp.drag_stopped() || vresp.clicked() {
                    self.store.save();
                }
                rx -= 8.0 + vol_w + 2.0;
                rx -= 34.0;
                let muted = self.store.state.muted || self.store.state.volume <= 0.001;
                if icon_button(ui, Id::new("pb-mute"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), if muted { IC_MUTE } else { IC_VOLUME }, 16.0, &pal, false, true).clicked() {
                    self.store.state.muted = !self.store.state.muted;
                    let v = if self.store.state.muted { 0.0 } else { self.store.state.volume };
                    self.audio.send(AudioCmd::SetVolume(v));
                    self.store.save();
                }
                rx -= 2.0;
                rx -= 34.0;
                if icon_button(ui, Id::new("pb-queue"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), IC_QUEUE, 16.0, &pal, false, true).clicked() {
                    self.now_playing = true;
                }
                rx -= 2.0;
                rx -= 34.0;
                if icon_button(ui, Id::new("pb-lyrics"), Rect::from_min_size(pos2(rx, cy - 17.0), vec2(34.0, 34.0)), IC_MIC, 16.0, &pal, false, true).clicked() {
                    self.now_playing = true;
                }
            });
    }

    fn update_download(&mut self, info: &api::UpdateInfo) {
        self.update.downloading = true;
        self.update.download_error = None;
        self.update_progress.store(0, Ordering::Relaxed);
        let tx = self.tx.clone();
        let progress = self.update_progress.clone();
        let dest = update_dir().join("Tishora.exe");
        let info = info.clone();
        thread::spawn(move || {
            let res = api::download_update(&info, &dest, &progress);
            let _ = tx.send(Msg::UpdateDownloaded(res.map(|_| dest)));
        });
    }

    fn update_dialog_ui(&mut self, ctx: &egui::Context) {
        if !self.update_dialog {
            return;
        }
        let Some(info) = self.update.info.clone() else {
            self.update_dialog = false;
            return;
        };
        let pal = self.pal;
        let mut close = false;
        let mut start = false;
        let mut reopen_external = false;
        egui::Window::new("Обновление Tishora")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .min_width(540.0)
            .max_width(540.0)
            .frame(
                Frame::new()
                    .fill(mix(pal.surface2, pal.bg, 0.25))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(22))
                    .stroke(Stroke::new(1.0, pal.border)),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("Доступна версия {}", info.version)).font(f_bold(20.0)).color(pal.text));
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "Сейчас установлена {}. Обновление скачается с GitHub, проверится по размеру и sha256 и применится автоматически.",
                        APP_VERSION
                    ))
                    .font(f_rg(13.0))
                    .color(pal.text2),
                );
                ui.add_space(10.0);
                Frame::new()
                    .fill(mix(pal.bg, pal.surface2, 0.5))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ScrollArea::vertical().max_height(240.0).auto_shrink([false, true]).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let notes = info.notes.trim();
                            ui.label(RichText::new(if notes.is_empty() { "Список изменений не указан." } else { notes }).font(f_rg(13.0)).color(pal.text2));
                        });
                    });
                ui.add_space(12.0);
                if self.update.downloading {
                    let prog = self.update_progress.load(Ordering::Relaxed);
                    let frac = if info.size > 0 { (prog as f32 / info.size as f32).clamp(0.0, 1.0) } else { 0.0 };
                    ui.add(
                        ProgressBar::new(frac)
                            .desired_width(ui.available_width())
                            .fill(pal.accent)
                            .text(format!("Загрузка… {}%", (frac * 100.0).round() as u32)),
                    );
                } else if let Some(err) = self.update.download_error.clone() {
                    ui.label(RichText::new(err).font(f_rg(13.0)).color(hex_red()));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if inline_btn(ui, &pal, Id::new("upd-retry"), "Повторить", None, BK::Primary, true) {
                            start = true;
                        }
                        if inline_btn(ui, &pal, Id::new("upd-later1"), "Позже", None, BK::Ghost, true) {
                            close = true;
                        }
                        if inline_btn(ui, &pal, Id::new("upd-manual"), "Скачать вручную", None, BK::Ghost, true) {
                            reopen_external = true;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        if inline_btn(ui, &pal, Id::new("upd-start"), &format!("Обновить до {}", info.version), Some(IC_DOWNLOAD), BK::Primary, true) {
                            start = true;
                        }
                        if inline_btn(ui, &pal, Id::new("upd-later2"), "Позже", None, BK::Ghost, true) {
                            close = true;
                        }
                        if inline_btn(ui, &pal, Id::new("upd-page"), "Страница выпуска", None, BK::Ghost, true) {
                            reopen_external = true;
                        }
                    });
                }
            });
        if reopen_external {
            let _ = webbrowser::open(&info.page_url);
        }
        if start {
            self.update_download(&info);
        }
        if close {
            self.update_dialog = false;
            if !self.update.downloading {
                self.update.download_error = None;
            }
        }
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((msg, _)) = self.toast.clone() else { return };
        let pal = self.pal;
        egui::Area::new(Id::new("toast"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, -(PLAYER_H + 18.0)])
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(mix(pal.surface2, pal.bg, 0.2))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(16, 10))
                    .stroke(Stroke::new(1.0, pal.border))
                    .show(ui, |ui| {
                        ui.set_max_width(520.0);
                        ui.label(RichText::new(msg).font(f_rg(13.0)).color(pal.text));
                    });
            });
    }
}

// ------------------------------------------------------------------ экраны: главная, история, плейлист

fn prov_fg(id: &str) -> Color32 {
    match id {
        "yandex" => hex(0xdcc35a),
        "vk" => hex(0x7aa7f0),
        "spotify" => hex(0x73c08c),
        _ => hex(0x9ad1c3),
    }
}

fn prov_bg(id: &str) -> Color32 {
    match id {
        "yandex" => hex(0x242014),
        "vk" => hex(0x1b2740),
        "spotify" => hex(0x16231b),
        _ => hex(0x1a2226),
    }
}

impl TishoraApp {
    /// Плитка с логотипом сервиса: фирменный тёмный фон и белый знак по центру.
    fn logo_tile(&self, p: &egui::Painter, rect: Rect, id: &str, rad: u8, pad: f32) {
        rrect(p, rect, rad, prov_bg(id), Color32::TRANSPARENT);
        let s = rect.width().min(rect.height()) * (1.0 - 2.0 * pad);
        let lr = Rect::from_center_size(rect.center(), vec2(s, s));
        if let Some(tex) = self.logos.get(id) {
            paint_tex(p, tex, lr);
        } else {
            icon(p, rect.center(), s * 0.7, IC_NOTE, prov_fg(id));
        }
    }

    fn empty_note(&self, ui: &mut Ui, text: &str) {
        let pal = self.pal;
        let w = ui.available_width();
        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(1.0, pal.border))
            .shadow(glass_shadow(&pal))
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width((w - 36.0).max(100.0));
                ui.add(Label::new(RichText::new(text).font(f_rg(13.0)).color(pal.text2)).wrap());
            });
    }

    fn track_list(&mut self, ui: &mut Ui, tracks: &[Track], key: &str) {
        let pal = self.pal;
        let w = ui.available_width();
        for (i, t) in tracks.iter().enumerate() {
            let id = ui.make_persistent_id((key, i, &t.id));
            let (rect, resp) = ui.allocate_exact_size(vec2(w, 50.0), Sense::click());
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let current = self.current_id.as_deref() == Some(t.id.as_str());
            let liked = self.store.is_liked(&t.id);
            let heart_r = Rect::from_center_size(pos2(rect.right() - 23.0, rect.center().y), vec2(30.0, 30.0));
            let hr = ui.interact(heart_r, id.with("like"), Sense::click());
            let p = ui.painter().clone();
            let fill = if current {
                alpha(pal.accent, 0.08)
            } else if resp.hovered() || hr.hovered() {
                pal.surface
            } else {
                Color32::TRANSPARENT
            };
            if fill != Color32::TRANSPARENT {
                p.rect_filled(rect, CornerRadius::same(7), fill);
            }
            let cy = rect.center().y;
            // Номер или живой эквалайзер у текущего трека
            let ix = rect.left() + 8.0 + 16.0;
            if current {
                let t = ui.ctx().input(|i| i.time);
                let active = self.play.state == PlayState::Playing;
                draw_eq_bars(&p, pos2(ix, cy), t, active, pal.accent, 17.0, 15.0);
            } else {
                p.text(pos2(ix, cy), Align2::CENTER_CENTER, format!("{}", i + 1), f_sb(12.0), text3(&pal));
            }
            let cover_r = Rect::from_min_size(pos2(rect.left() + 50.0, cy - 20.0), vec2(40.0, 40.0));
            self.draw_cover(&p, cover_r, 6, &t.cover, prov_tint(&t.provider), &first_letter(&t.title), pal.bg);
            let tx = cover_r.right() + 10.0;
            let dur_r = heart_r.left() - 10.0;
            let show_album = w >= 760.0;
            let album_w = if show_album { (w * 0.2).clamp(110.0, 220.0) } else { 0.0 };
            let title_right = dur_r - 46.0 - if show_album { album_w + 16.0 } else { 0.0 } - 8.0;
            let title_max = (title_right - tx).max(40.0);
            let title_font = f_sb(13.0);
            let title_fit = ellipsize(ui, &t.title, &title_font, title_max);
            let title_col = if current { mix(pal.accent, pal.text, 0.15) } else { pal.text };
            p.text(pos2(tx, cy - 8.5), Align2::LEFT_CENTER, title_fit, title_font, title_col);
            let artist_fit = ellipsize(ui, &t.artist, &f_rg(11.5), title_max);
            p.text(pos2(tx, cy + 9.0), Align2::LEFT_CENTER, artist_fit, f_rg(11.5), pal.text2);
            if show_album {
                let ax = title_right + 8.0;
                let album = if t.album.trim().is_empty() { prov_name(&t.provider).to_string() } else { t.album.clone() };
                let album_fit = ellipsize(ui, &album, &f_rg(11.5), album_w);
                p.text(pos2(ax, cy), Align2::LEFT_CENTER, album_fit, f_rg(11.5), text3(&pal));
            }
            let dur_s = if t.duration > 0.0 { fmt_time(t.duration) } else { "—:—".to_string() };
            p.text(pos2(dur_r, cy), Align2::RIGHT_CENTER, dur_s, f_rg(11.5), text3(&pal));
            let hov = hr.hovered();
            if hov {
                p.rect_filled(heart_r, CornerRadius::same(7), pal.surface2);
            }
            let hcol = if liked { heart_col() } else if hov { pal.text } else { text3(&pal) };
            icon(&p, heart_r.center(), 15.5, if liked { IC_HEART } else { IC_HEART_O }, hcol);
            if hov {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if hr.clicked() {
                self.toggle_like(&t.id);
            } else if resp.clicked() {
                let list: Vec<Track> = tracks.to_vec();
                self.play_context(&list, i);
            } else if resp.hovered() && !hr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.add_space(2.0);
        }
    }

    fn tile_row(&mut self, ui: &mut Ui, tracks: &[Track], key: &str) -> Option<usize> {
        let pal = self.pal;
        let mut clicked = None;
        egui::scroll_area::ScrollBarVisibility::AlwaysHidden;
        ScrollArea::horizontal()
            .id_salt(key)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(18.0, 0.0);
                    for (i, t) in tracks.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(vec2(156.0, 204.0), Sense::click());
                        if !ui.is_rect_visible(rect) {
                            continue;
                        }
                        let art = Rect::from_min_size(rect.min, vec2(156.0, 156.0));
                        let p = ui.painter().clone();
                        self.draw_cover(&p, art, 10, &t.cover, prov_tint(&t.provider), &first_letter(&t.title), pal.bg);
                        let br = Rect::from_center_size(pos2(art.right() - 8.0 - 17.0, art.bottom() - 8.0 - 17.0), vec2(34.0, 34.0));
                        if resp.hovered() {
                            if !t.cover.is_empty() {
                                p.rect_filled(art, CornerRadius::same(10), alpha(Color32::BLACK, 0.16));
                            }
                            p.circle_filled(br.center(), 17.0, pal.text);
                            icon(&p, br.center(), 14.0, IC_PLAY, opaque(pal.bg));
                        }
                        let tf = f_sb(13.0);
                        p.text(
                            pos2(rect.left(), art.bottom() + 18.0),
                            Align2::LEFT_CENTER,
                            ellipsize(ui, &t.title, &tf, 152.0),
                            tf,
                            pal.text,
                        );
                        let sf = f_rg(12.0);
                        p.text(
                            pos2(rect.left(), art.bottom() + 37.0),
                            Align2::LEFT_CENTER,
                            ellipsize(ui, &t.artist, &sf, 152.0),
                            sf,
                            pal.text2,
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            clicked = Some(i);
                        }
                    }
                });
            });
        clicked
    }

    fn playlist_grid(&mut self, ui: &mut Ui, playlists: &[Playlist], key: &str) {
        let pal = self.pal;
        let avail = ui.available_width();
        let cols = grid_cols(avail, 158.0, 18.0);
        let gap = 18.0;
        let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(120.0);
        let card_h = card_w + 48.0;
        for (row_i, chunk) in playlists.chunks(cols).enumerate() {
            let (row_rect, _) = ui.allocate_exact_size(vec2(avail, card_h), Sense::hover());
            for (ci, pl) in chunk.iter().enumerate() {
                let rect = Rect::from_min_size(
                    pos2(row_rect.left() + ci as f32 * (card_w + gap), row_rect.top()),
                    vec2(card_w, card_h),
                );
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let cid = ui.make_persistent_id((key, row_i, ci, &pl.id));
                let resp = ui.interact(rect, cid, Sense::click());
                let art = Rect::from_min_size(rect.min, vec2(card_w, card_w));
                let p = ui.painter().clone();
                let cov = pl.cover.clone().unwrap_or_default();
                let label = format!("@pl:{}", pl.provider);
                self.draw_cover(&p, art, 10, &cov, prov_tint(&pl.provider), &label, pal.bg);
                let play_r = Rect::from_min_size(pos2(art.right() - 8.0 - 34.0, art.bottom() - 8.0 - 34.0), vec2(34.0, 34.0));
                let play_resp = ui.interact(play_r, cid.with("play"), Sense::click());
                if resp.hovered() || play_resp.hovered() {
                    if !cov.is_empty() {
                        p.rect_filled(art, CornerRadius::same(10), alpha(Color32::BLACK, 0.18));
                    }
                    p.circle_filled(play_r.center(), 17.0, pal.text);
                    icon(&p, play_r.center(), 14.0, IC_PLAY, opaque(pal.bg));
                }
                let tag = if pl.provider.is_empty() { "Плейлист" } else { prov_short_name(&pl.provider) };
                let tag_font = f_sb(10.5);
                let tw = text_w(ui, tag, tag_font.clone());
                let tag_r = Rect::from_min_size(pos2(art.left() + 8.0, art.top() + 8.0), vec2(tw + 14.0, 19.0));
                p.rect_filled(tag_r, CornerRadius::same(5), alpha(Color32::BLACK, 0.5));
                p.text(tag_r.center(), Align2::CENTER_CENTER, tag, tag_font, Color32::from_white_alpha(235));
                let tf = f_sb(13.0);
                let title = ellipsize(ui, &pl.title, &tf, (card_w - 2.0).max(40.0));
                p.text(pos2(rect.left(), art.bottom() + 17.0), Align2::LEFT_CENTER, title, tf, pal.text);
                let n = pl.track_ids.len().max(pl.count.unwrap_or(0) as usize);
                let sub = if n > 0 {
                    tracks_word(n)
                } else if !pl.description.trim().is_empty() {
                    ellipsize(ui, pl.description.trim(), &f_rg(12.0), (card_w - 2.0).max(40.0))
                } else {
                    "Пустой плейлист".to_string()
                };
                p.text(pos2(rect.left(), art.bottom() + 36.0), Align2::LEFT_CENTER, sub, f_rg(12.0), pal.text2);
                if resp.hovered() || play_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if play_resp.clicked() || (play_resp.hovered() && resp.clicked()) {
                    let tracks = self.store.playlist_tracks(pl);
                    if tracks.is_empty() {
                        self.toast("В плейлисте пока нет загруженных треков. Синхронизируйте сервис ещё раз.");
                    } else {
                        self.play_context(&tracks, 0);
                    }
                } else if resp.clicked() {
                    self.open_playlist_nav(pl.clone());
                }
            }
            ui.add_space(18.0);
        }
    }

    fn svc_tiles(&mut self, ui: &mut Ui) -> bool {
        let pal = self.pal;
        let w = ui.available_width();
        let gap = 10.0;
        let cols = if w >= 700.0 { 3 } else { 1 };
        let tile_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;
        let h = 66.0;
        let mut clicked = false;
        let connected: Vec<&'static str> = self.store.connected_ids();
        for chunk in PROV_IDS.chunks(cols) {
            let (row, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
            for (ci, id) in chunk.iter().enumerate() {
                let r = Rect::from_min_size(pos2(row.left() + ci as f32 * (tile_w + gap), row.top()), vec2(tile_w, h));
                let resp = ui.interact(r, Id::new(("svc-tile", *id)), Sense::click());
                let on = connected.contains(id);
                let p = ui.painter().clone();
                let fill = if resp.hovered() { mix(pal.surface, pal.text, 0.035) } else { pal.surface };
                let stroke = if resp.hovered() { pal.border_strong } else if on { alpha(pal.accent, 0.30) } else { pal.border };
                rrect(&p, r, 12, fill, stroke);
                let lr = Rect::from_min_size(pos2(r.left() + 13.0, r.center().y - 19.0), vec2(38.0, 38.0));
                self.logo_tile(&p, lr, id, 9, 0.20);
                let state_label = if on { "Подключён" } else { "Подключить" };
                let sfont = f_sb(11.0);
                let sw = text_w(ui, state_label, sfont.clone()) + 14.0 + 16.0;
                let sr = Rect::from_center_size(pos2(r.right() - 12.0 - sw * 0.5, r.center().y), vec2(sw, 24.0));
                let (sfill, scol) = if on { (alpha(green_on(), 0.13), green_on()) } else { (pal.surface2, pal.text2) };
                p.rect_filled(sr, CornerRadius::same(6), sfill);
                icon(&p, pos2(sr.left() + 8.0, sr.center().y), 11.0, if on { IC_CHECK } else { IC_PLUG }, scol);
                p.text(pos2(sr.left() + 17.0, sr.center().y), Align2::LEFT_CENTER, state_label, sfont, scol);
                let tx = lr.right() + 11.0;
                let max_tx = (sr.left() - 8.0 - tx).max(30.0);
                let nf = f_sb(13.0);
                p.text(pos2(tx, r.center().y - 9.0), Align2::LEFT_CENTER, ellipsize(ui, prov_name(id), &nf, max_tx), nf, pal.text);
                let tf = f_rg(11.5);
                p.text(pos2(tx, r.center().y + 9.0), Align2::LEFT_CENTER, ellipsize(ui, prov_tag(id), &tf, max_tx), tf, text3(&pal));
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    clicked = true;
                }
            }
            ui.add_space(gap);
        }
        clicked
    }

    // -------------------------------------------------------------- экран подключения

    fn view_gate(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let w = ui.available_width();
        let top = ((ui.available_height() - 560.0) * 0.36).clamp(10.0, 96.0);
        ui.add_space(top);
        let conn = self.store.connected_ids().len();
        let mut go_services = false;

        // Бренд
        let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
        let brand_font = f_bold(19.0);
        let tw = text_w(ui, "Tishora", brand_font.clone());
        let total = 28.0 + 9.0 + tw;
        let x0 = r.center().x - total / 2.0;
        {
            let p = ui.painter();
            paint_tex(p, &self.logo, Rect::from_min_size(pos2(x0, r.center().y - 14.0), vec2(28.0, 28.0)));
            p.text(pos2(x0 + 37.0, r.center().y), Align2::LEFT_CENTER, "Tishora", brand_font, pal.text);
        }
        ui.add_space(36.0);

        // Надзаголовок
        let (r, _) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, "Первый шаг", f_sb(12.5), pal.text2);
        ui.add_space(8.0);

        // Заголовок в две строки
        let (r, _) = ui.allocate_exact_size(vec2(w, 102.0), Sense::hover());
        {
            let p = ui.painter();
            p.text(pos2(r.center().x, r.top() + 23.0), Align2::CENTER_CENTER, "Подключите сервис,", f_bold(42.0), pal.text);
            p.text(pos2(r.center().x, r.top() + 75.0), Align2::CENTER_CENTER, "чтобы слушать музыку", f_bold(42.0), pal.text);
        }
        ui.add_space(4.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            "Подключите любой сервис — после этого плеер откроется.",
            f_rg(14.0),
            pal.text2,
        );
        ui.add_space(32.0);

        // Карточки сервисов
        let gw = w.min(720.0);
        let gap = 14.0;
        let card_w = (gw - gap) / 2.0;
        let x_start = (w - gw) / 2.0;
        for chunk in PROV_IDS.chunks(2) {
            let (row_r, _) = ui.allocate_exact_size(vec2(w, 76.0), Sense::hover());
            for (ci, id) in chunk.iter().enumerate() {
                let cr = Rect::from_min_size(
                    pos2(row_r.left() + x_start + ci as f32 * (card_w + gap), row_r.top()),
                    vec2(card_w, 76.0),
                );
                let resp = ui.interact(cr, Id::new(("gate-card", *id)), Sense::click());
                let on = self.has_service(id);
                let p = ui.painter().clone();
                let fill = if resp.hovered() { mix(pal.surface, pal.text, 0.04) } else { pal.surface };
                let stroke = if resp.hovered() { pal.border_strong } else { pal.border };
                p.rect(cr, CornerRadius::same(14), fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
                let lr = Rect::from_min_size(pos2(cr.left() + 16.0, cr.center().y - 21.0), vec2(42.0, 42.0));
                self.logo_tile(&p, lr, id, 10, 0.20);
                p.text(pos2(lr.right() + 14.0, cr.center().y - 10.0), Align2::LEFT_CENTER, prov_name(id), f_sb(13.5), pal.text);
                p.text(
                    pos2(lr.right() + 14.0, cr.center().y + 9.0),
                    Align2::LEFT_CENTER,
                    if on { "Подключён" } else { prov_tag(id) },
                    f_rg(11.5),
                    text3(&pal),
                );
                if on {
                    icon(&p, pos2(cr.right() - 22.0, cr.center().y), 14.0, IC_CHECK, green_on());
                } else {
                    icon(&p, pos2(cr.right() - 22.0, cr.center().y), 12.0, IC_CHEV_R, text3(&pal));
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    go_services = true;
                }
            }
            ui.add_space(gap);
        }
        ui.add_space(8.0);

        // Разделитель и сноска
        let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        {
            let p = ui.painter();
            p.line_segment(
                [pos2(r.center().x - gw / 2.0, r.center().y), pos2(r.center().x + gw / 2.0, r.center().y)],
                Stroke::new(1.0, pal.border),
            );
        }
        ui.add_space(18.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
        let pill_font = f_sb(11.5);
        let pill_text = format!("{} из 3", conn);
        let pw = text_w(ui, &pill_text, pill_font.clone()) + 18.0;
        let foot_font = f_rg(11.5);
        let foot = "Tishora не хранит пароли и играет только вашу музыку: из сервисов и локальных файлов.";
        let fw = text_w(ui, foot, foot_font.clone());
        let x0 = r.center().x - (pw + 14.0 + fw) / 2.0;
        let pr = Rect::from_center_size(pos2(x0 + pw / 2.0, r.center().y), vec2(pw, 22.0));
        {
            let p = ui.painter();
            p.rect_filled(pr, CornerRadius::same(6), pal.surface2);
            p.text(pr.center(), Align2::CENTER_CENTER, &pill_text, pill_font, pal.text2);
            p.text(pos2(pr.right() + 14.0, r.center().y), Align2::LEFT_CENTER, foot, foot_font, text3(&pal));
        }

        if go_services {
            self.go(View::Services);
        }
    }

    // -------------------------------------------------------------- главная

    fn view_wave(&mut self, ui: &mut Ui) {
        let tracks_len = self.store.all_tracks().len();
        self.ensure_wave(tracks_len);
        page_head(ui, &self.pal, "Персональная подборка", "Моя волна", "Rotor-рекомендации и офлайн-подбор только по лайкам и истории");
        if self.wave_loading.len() > 0 {
            self.muted_line(ui, "Загружаем рекомендации подключённых сервисов…");
            ui.add_space(8.0);
        }
        for (provider, error) in self.wave_errors.clone() {
            self.muted_line(ui, &format!("{}: {}", prov_name(provider), error));
            ui.add_space(4.0);
        }
        self.home_wave(ui);
    }

    /// Пересобирает офлайн-fallback при изменении настроек, вкусов или каталога.
    fn ensure_wave(&mut self, tracks_len: usize) {
        let provider = self.active_wave_provider();
        let genre_id = if provider == "vk" {
            self.store.state.wave_vk_genre.clone()
        } else {
            self.store.state.wave_yandex_genre.clone()
        };
        let mood_id = if self.store.state.wave_mood.is_empty() {
            "auto".to_string()
        } else {
            self.store.state.wave_mood.clone()
        };
        let key_prefix = format!(
            "{}|{}|{}|{}|{}|{}|{}|",
            provider,
            mood_id,
            self.store.state.wave_diversity,
            self.store.state.wave_language,
            genre_id,
            self.wave_seed,
            tracks_len
        );
        if self.wave.is_some() && self.wave_key.starts_with(&key_prefix) {
            return;
        }
        let mut fingerprint = 0xcbf2_9ce4_8422_2325u64;
        for track in self.store.providers.yandex_lib.tracks.iter()
            .chain(self.store.providers.vk_lib.tracks.iter())
            .chain(self.store.providers.spotify_lib.tracks.iter())
            .chain(self.store.local.iter())
        {
            for part in [
                track.id.as_str(),
                track.title.as_str(),
                track.artist.as_str(),
                track.album.as_str(),
                track.provider.as_str(),
                track.genre.as_deref().unwrap_or(""),
                track.src.as_deref().unwrap_or(""),
                track.path.as_deref().unwrap_or(""),
                track.cover.as_str(),
            ] {
                for byte in part.bytes().chain(std::iter::once(0)) {
                    fingerprint ^= byte as u64;
                    fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
            for byte in track.duration.to_bits().to_le_bytes()
                .into_iter()
                .chain([track.playable.map(|v| if v { 2 } else { 1 }).unwrap_or(0)])
            {
                fingerprint ^= byte as u64;
                fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        for id in &self.store.state.liked {
            for byte in id.bytes().chain(std::iter::once(0xff)) {
                fingerprint ^= byte as u64;
                fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        for entry in &self.store.state.history {
            let id = entry.get("id").and_then(|v| v.as_str()).unwrap_or("");
            for byte in id.bytes().chain(std::iter::once(0xfe)) {
                fingerprint ^= byte as u64;
                fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        for playlist in self.store.providers.yandex_lib.playlists.iter()
            .chain(self.store.providers.vk_lib.playlists.iter())
            .chain(self.store.providers.spotify_lib.playlists.iter())
        {
            for byte in playlist.id.bytes()
                .chain(std::iter::once(0xfd))
                .chain(playlist.track_ids.iter().flat_map(|id| id.bytes().chain(std::iter::once(0xfc))))
            {
                fingerprint ^= byte as u64;
                fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        for tracks in self.remote_wave.values() {
            for track in tracks {
                for byte in track.id.bytes().chain(std::iter::once(0xfb)) {
                    fingerprint ^= byte as u64;
                    fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            provider,
            mood_id,
            self.store.state.wave_diversity,
            self.store.state.wave_language,
            genre_id,
            self.wave_seed,
            tracks_len,
            fingerprint,
        );
        if self.wave.is_none() || self.wave_key != key {
            let settings = wave::WaveSettings {
                preset: mood_id.clone(),
                diversity: self.store.state.wave_diversity.clone(),
                language: self.store.state.wave_language.clone(),
                genre: genre_id,
                seed: self.wave_seed,
            };
            if let Some(tracks) = self.remote_wave.get(provider).filter(|v| !v.is_empty()) {
                self.wave = Some(wave::WaveResult {
                    tracks: tracks.clone(),
                    genres: Vec::new(),
                    pool_size: tracks.len(),
                    library_size: tracks.len(),
                });
            } else {
                self.wave = Some(wave::build_wave(&self.store, &settings, &[]));
            }
            self.wave_key = key;
        }
    }

    /// Карточка активной волны: Rotor «Моя волна» или отдельный «ВК Микс».
    fn home_wave(&mut self, ui: &mut Ui) {
        let current_source = self.active_wave_provider();
        let source_options = [
            ("yandex", "Яндекс · Моя волна", self.has_service("yandex")),
            ("vk", "ВК · ВК Микс", self.has_service("vk")),
        ];
        let mut source_pick = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Источник волны").font(f_sb(12.0)));
            for (provider, label, connected) in source_options {
                let response = ui.add_enabled(
                    connected,
                    egui::SelectableLabel::new(current_source == provider, label),
                );
                if response.clicked() {
                    source_pick = Some(provider);
                }
            }
        });
        if let Some(provider) = source_pick {
            self.store.state.wave_provider = provider.to_string();
            self.store.save();
            self.restart_wave_provider();
        }
        let pal = self.pal;
        let w = ui.available_width();
        let time = ui.ctx().input(|i| i.time);
        let (tracks, genres, library_size) = {
            let Some(wr) = self.wave.as_ref() else { return };
            (
                wr.tracks.clone(),
                wr.genres.clone(),
                wr.library_size,
            )
        };
        let current_preset = wave::preset(&self.store.state.wave_mood);
        let cur_id = self.current_id.clone();
        let playing = self.play.state == PlayState::Playing;
        let pad = 22.0;
        let inner_w = (w - pad * 2.0).max(200.0);
        let gap = 8.0;
        let narrow = inner_w < 660.0;

        // Настроения и занятия Rotor — чипы с переносом по строкам.
        let mood_font = f_sb(12.5);
        let mood_labels: Vec<&'static str> = wave::PRESETS.iter().map(|m| m.label).collect();
        let mood_ws: Vec<f32> = mood_labels.iter().map(|l| text_w(ui, l, mood_font.clone()) + 28.0).collect();
        let mood_rows = flow_rows(&mood_ws, inner_w, gap);

        // Настройки «Характер» и «Язык» совпадают со значениями Rotor.
        let pill_font = f_sb(12.0);
        let pill_labels: Vec<&str> = wave::DIVERSITY.iter().map(|o| o.label).collect();
        let pill_ws: Vec<f32> = pill_labels
            .iter()
            .map(|l| text_w(ui, l, pill_font.clone()) + 26.0)
            .collect();
        let pill_rows = flow_rows(&pill_ws, inner_w, gap);
        let genre_font = f_sb(12.0);
        let genre_ws: Vec<f32> = wave::GENRES
            .iter()
            .map(|g| text_w(ui, g.label, genre_font.clone()) + 26.0)
            .collect();
        let genre_rows = flow_rows(&genre_ws, inner_w, gap);
        let vk_settings = self.vk_mix_settings.clone();
        let vk_option_rows: Vec<Vec<Vec<(usize, f32)>>> = vk_settings
            .iter()
            .map(|category| {
                let widths: Vec<f32> = category
                    .options
                    .iter()
                    .map(|option| text_w(ui, &option.title, genre_font.clone()) + 26.0)
                    .collect();
                flow_rows(&widths, inner_w, gap)
            })
            .collect();
        let moods_h = mood_rows.len() as f32 * 30.0
            + mood_rows.len().saturating_sub(1) as f32 * gap;

        // Превью подборки: до 6 треков в одну-две колонки.
        let cols = if inner_w >= 680.0 { 2 } else { 1 };
        let prev_gap = 18.0;
        let cell_w = ((inner_w - prev_gap * (cols - 1) as f32) / cols as f32).max(120.0);
        let shown = tracks.len().min(cols * 3);
        let prow_count = if shown == 0 { 0 } else { shown.div_ceil(cols) };
        let prow_h = 42.0;
        let prow_gap = 4.0;
        let preview_h = if shown == 0 {
            44.0
        } else {
            prow_count as f32 * prow_h + (prow_count.saturating_sub(1)) as f32 * prow_gap
        };

        let header_h = if narrow { 46.0 + 8.0 + 38.0 } else { 46.0 };
        let wave_band_h = 46.0;
        let yandex_settings_h = mood_rows.len() as f32 * 30.0
            + mood_rows.len().saturating_sub(1) as f32 * gap
            + 12.0
            + genre_rows.len() as f32 * 28.0
            + genre_rows.len().saturating_sub(1) as f32 * 6.0
            + pill_rows.len() as f32 * 28.0
            + pill_rows.len().saturating_sub(1) as f32 * 6.0
            + 110.0;
        let vk_settings_h = 28.0
            + vk_settings
                .iter()
                .zip(&vk_option_rows)
                .map(|(category, rows)| {
                    22.0
                        + rows.len() as f32 * 30.0
                        + rows.len().saturating_sub(1) as f32 * gap
                        + if category.options.is_empty() { 0.0 } else { 6.0 }
                })
                .sum::<f32>()
            + 22.0
            + genre_rows.len() as f32 * 30.0
            + genre_rows.len().saturating_sub(1) as f32 * gap;
        let settings_h = if current_source == "vk" {
            vk_settings_h
        } else {
            yandex_settings_h
        };
        let card_h = pad
            + header_h
            + 12.0
            + wave_band_h
            + 12.0
            + settings_h
            + 12.0
            + 18.0
            + 10.0
            + preview_h
            + pad;

        let (rect, _) = ui.allocate_exact_size(vec2(w, card_h), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let p = ui.painter().clone();
        let x0 = rect.left() + pad;
        let y0 = rect.top() + pad;
        let pulse = 0.5 + 0.5 * (time as f32 * 1.5).sin();

        // Фон карточки: лёгкая тонировка темой, пульсирующая рамка и мягкое свечение.
        rrect(
            &p,
            rect,
            16,
            mix(pal.surface, pal.accent, 0.045),
            mix(pal.border, pal.accent, 0.16 + 0.10 * pulse),
        );
        p.with_clip_rect(rect).add({
            let c = pos2(rect.right() - 40.0, rect.top() + 18.0);
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(c, alpha(pal.accent2, 0.07 + 0.025 * pulse));
            let r = 260.0f32;
            let segs = 36usize;
            for i in 0..=segs {
                let a = i as f32 / segs as f32 * std::f32::consts::TAU;
                mesh.colored_vertex(pos2(c.x + r * a.cos(), c.y + r * a.sin()), Color32::TRANSPARENT);
            }
            for i in 0..segs {
                mesh.add_triangle(0, 1 + i as u32, 2 + i as u32);
            }
            egui::Shape::mesh(mesh)
        });

        // ---------- Шапка
        let badge = Rect::from_min_size(pos2(x0, y0), vec2(40.0, 40.0));
        radial_glow(&p, badge.center(), 44.0, alpha(pal.accent, 0.15 + 0.05 * pulse));
        p.rect_filled(badge, CornerRadius::same(11), mix(pal.surface2, pal.accent, 0.16));
        p.rect(
            badge,
            CornerRadius::same(11),
            Color32::TRANSPARENT,
            Stroke::new(1.0, alpha(pal.accent, 0.42)),
            StrokeKind::Inside,
        );
        draw_eq_bars(&p, badge.center(), time, true, pal.accent, 21.0, 18.0);

        let refresh_label = "Другая волна";
        let play_label = "Слушать волну";
        let bfont = f_sb(12.5);
        let bw_ref = 15.0 + 7.0 + text_w(ui, refresh_label, bfont.clone()) + 36.0;
        let bw_play = 15.0 + 7.0 + text_w(ui, play_label, bfont.clone()) + 36.0;
        let btns_w = bw_ref + 8.0 + bw_play;
        let (bx0, by0) = if narrow {
            (x0, y0 + 46.0 + 8.0)
        } else {
            (rect.right() - pad - btns_w, y0 + 2.0)
        };
        let hint_max = if narrow {
            (inner_w - 52.0).max(120.0)
        } else {
            (inner_w - 52.0 - btns_w - 16.0).max(140.0)
        };
        let tx = x0 + 52.0;
        let wave_title = if current_source == "vk" {
            "ВК Микс"
        } else {
            "Моя волна"
        };
        p.text(pos2(tx, y0 + 12.0), Align2::LEFT_CENTER, wave_title, f_bold(20.0), pal.text);
        let hint = if current_source == "vk" {
            "Персональные рекомендации ВКонтакте — без треков из плейлистов".to_string()
        } else {
            format!("{}: {}", current_preset.label, current_preset.hint)
        };
        let hint_fit = ellipsize(ui, &hint, &f_rg(12.5), hint_max);
        p.text(pos2(tx, y0 + 32.0), Align2::LEFT_CENTER, hint_fit, f_rg(12.5), pal.text2);

        let mut refresh = false;
        let mut play_idx: Option<usize> = None;
        if paint_btn(
            ui,
            &pal,
            Id::new("wave-refresh"),
            Rect::from_min_size(pos2(bx0, by0), vec2(bw_ref, 38.0)),
            refresh_label,
            Some(IC_SHUFFLE),
            BK::Glass,
            true,
            12.5,
            9,
        )
        .clicked()
        {
            refresh = true;
        }
        if paint_btn(
            ui,
            &pal,
            Id::new("wave-play"),
            Rect::from_min_size(pos2(bx0 + bw_ref + 8.0, by0), vec2(bw_play, 38.0)),
            play_label,
            Some(IC_PLAY),
            BK::Primary,
            !tracks.is_empty(),
            12.5,
            9,
        )
        .clicked()
            && !tracks.is_empty()
        {
            play_idx = Some(0);
        }

        // ---------- Анимированная волна
        let mut cy = y0 + header_h + 12.0;
        let band = Rect::from_min_size(pos2(x0, cy), vec2(inner_w, wave_band_h));
        p.rect_filled(band, CornerRadius::same(10), mix(pal.surface2, pal.accent, 0.10));
        p.rect(
            band,
            CornerRadius::same(10),
            Color32::TRANSPARENT,
            Stroke::new(1.0, alpha(pal.accent, 0.18)),
            StrokeKind::Inside,
        );
        let energy = if current_source == "vk" { 0.55 } else { current_preset.energy };
        draw_wave_lines(&p, band.shrink2(vec2(8.0, 2.0)), &pal, time, energy);

        let mut genre_pick: Option<String> = None;
        let mut mood_pick: Option<String> = None;
        let mut diversity_pick: Option<String> = None;
        let mut language_pick: Option<String> = None;
        let mut vk_option_toggle: Option<(String, String)> = None;
        if current_source == "yandex" {
        // ---------- Настроения
        cy += wave_band_h + 12.0;
        let selected_preset = wave::preset(&self.store.state.wave_mood).id;
        for (ri, row) in mood_rows.iter().enumerate() {
            let mut rx = x0;
            let ry = cy + ri as f32 * (30.0 + gap);
            for (idx, cw) in row {
                let m = &wave::PRESETS[*idx];
                let r = Rect::from_min_size(pos2(rx, ry), vec2(*cw, 30.0));
                let resp = ui.interact(
                    r,
                    Id::new(("wave-mood", *idx)),
                    if current_source == "yandex" { Sense::click() } else { Sense::hover() },
                );
                let hov = ui.ctx().animate_bool_with_time(Id::new(("wave-mood-hv", *idx)), resp.hovered(), 0.15);
                let sel = m.id == selected_preset;
                let (fill, stroke, col) = if sel {
                    (
                        mix(pal.surface2, pal.accent, 0.26 + 0.04 * hov),
                        alpha(pal.accent, 0.62),
                        mix(pal.text, pal.accent, 0.35),
                    )
                } else {
                    let base = mix(pal.surface2, pal.bg, 0.25);
                    (
                        mix(base, pal.accent, 0.10 * hov),
                        mix(pal.border, pal.accent, 0.22 * hov),
                        mix(pal.text2, pal.text, hov),
                    )
                };
                p.rect_filled(r, CornerRadius::same(15), fill);
                p.rect(r, CornerRadius::same(15), Color32::TRANSPARENT, Stroke::new(1.0, stroke), StrokeKind::Inside);
                p.text(r.center(), Align2::CENTER_CENTER, mood_labels[*idx], mood_font.clone(), col);
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() && !sel && current_source == "yandex" {
                    mood_pick = Some(m.id.to_string());
                }
                rx += cw + gap;
            }
        }

        // ---------- Жанр Яндекс-волны
        cy += moods_h + 8.0;
        icon(&p, pos2(x0 + 8.0, cy + 8.0), 13.0, IC_ALBUM, text3(&pal));
        p.text(pos2(x0 + 21.0, cy + 8.0), Align2::LEFT_CENTER, "Жанр", f_sb(11.5), text3(&pal));
        let selected_genre = wave::genre(&self.store.state.wave_yandex_genre).id;
        for (ri, row) in genre_rows.iter().enumerate() {
            let mut rx = x0;
            let ry = cy + 16.0 + 6.0 + ri as f32 * (28.0 + 6.0);
            for (idx, width) in row {
                let option = &wave::GENRES[*idx];
                let r = Rect::from_min_size(pos2(rx, ry), vec2(*width, 28.0));
                let selected = option.id == selected_genre;
                let resp = ui.interact(r, Id::new(("wave-yandex-genre", *idx)), Sense::click());
                let hov = ui.ctx().animate_bool_with_time(Id::new(("wave-yandex-genre-hv", *idx)), resp.hovered(), 0.15);
                let fill = if selected { mix(pal.surface2, pal.accent, 0.24) } else { mix(pal.surface2, pal.bg, 0.25 + 0.08 * hov) };
                p.rect_filled(r, CornerRadius::same(14), fill);
                p.rect(r, CornerRadius::same(14), Color32::TRANSPARENT, Stroke::new(1.0, if selected { alpha(pal.accent, 0.62) } else { pal.border }), StrokeKind::Inside);
                p.text(r.center(), Align2::CENTER_CENTER, option.label, genre_font.clone(), pal.text2);
                if resp.clicked() && !selected {
                    genre_pick = Some(option.id.to_string());
                }
                rx += width + gap;
            }
        }

        // ---------- Характер и язык
        cy += 16.0 + 6.0 + genre_rows.len() as f32 * 28.0 + genre_rows.len().saturating_sub(1) as f32 * 6.0 + 12.0;
        icon(&p, pos2(x0 + 8.0, cy + 8.0), 13.0, IC_ALBUM, text3(&pal));
        p.text(pos2(x0 + 21.0, cy + 8.0), Align2::LEFT_CENTER, "Характер", f_sb(11.5), text3(&pal));
        let mut pill_y = cy + 16.0 + 6.0;
        for (ri, row) in pill_rows.iter().enumerate() {
            let mut rx = x0;
            let ry = pill_y + ri as f32 * (28.0 + 6.0);
            for (idx, pw) in row {
                let option = &wave::DIVERSITY[*idx];
                let sel = wave::diversity(&self.store.state.wave_diversity).id == option.id;
                let r = Rect::from_min_size(pos2(rx, ry), vec2(*pw, 28.0));
                let resp = ui.interact(
                    r,
                    Id::new(("wave-diversity", *idx)),
                    if current_source == "yandex" { Sense::click() } else { Sense::hover() },
                );
                let hov = ui.ctx().animate_bool_with_time(Id::new(("wave-diversity-hv", *idx)), resp.hovered(), 0.15);
                let (fill, stroke, col) = if sel {
                    (
                        mix(pal.surface2, pal.accent2, 0.20 + 0.04 * hov),
                        alpha(pal.accent2, 0.55),
                        mix(pal.accent2, pal.text, 0.42),
                    )
                } else {
                    let base = mix(pal.surface2, pal.bg, 0.25);
                    (
                        mix(base, pal.accent2, 0.08 * hov),
                        mix(pal.border, pal.accent2, 0.20 * hov),
                        mix(pal.text2, pal.text, hov),
                    )
                };
                p.rect_filled(r, CornerRadius::same(14), fill);
                p.rect(r, CornerRadius::same(14), Color32::TRANSPARENT, Stroke::new(1.0, stroke), StrokeKind::Inside);
                p.text(r.center(), Align2::CENTER_CENTER, option.label, pill_font.clone(), col);
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    if !sel && current_source == "yandex" {
                        diversity_pick = Some(option.id.to_string());
                    }
                }
                rx += pw + gap;
            }
        }
        pill_y += pill_rows.len() as f32 * 28.0 + pill_rows.len().saturating_sub(1) as f32 * 6.0 + 6.0;
        p.text(pos2(x0 + 8.0, pill_y + 8.0), Align2::LEFT_CENTER, "Язык", f_sb(11.5), text3(&pal));
        pill_y += 16.0 + 6.0;
        let mut language_x = x0;
        for (idx, option) in wave::LANGUAGES.iter().enumerate() {
            let pw = text_w(ui, option.label, pill_font.clone()) + 26.0;
            if language_x + pw > x0 + inner_w {
                language_x = x0;
                pill_y += 34.0;
            }
            let r = Rect::from_min_size(pos2(language_x, pill_y), vec2(pw, 28.0));
            let resp = ui.interact(
                r,
                Id::new(("wave-language", idx)),
                if current_source == "yandex" { Sense::click() } else { Sense::hover() },
            );
            let hov = ui.ctx().animate_bool_with_time(Id::new(("wave-language-hv", idx)), resp.hovered(), 0.15);
            let sel = wave::language(&self.store.state.wave_language).id == option.id;
            let fill = if sel {
                mix(pal.surface2, pal.accent2, 0.20 + 0.04 * hov)
            } else {
                mix(mix(pal.surface2, pal.bg, 0.25), pal.accent2, 0.08 * hov)
            };
            p.rect_filled(r, CornerRadius::same(14), fill);
            p.rect(
                r,
                CornerRadius::same(14),
                Color32::TRANSPARENT,
                Stroke::new(1.0, if sel { alpha(pal.accent2, 0.55) } else { pal.border }),
                StrokeKind::Inside,
            );
            p.text(r.center(), Align2::CENTER_CENTER, option.label, pill_font.clone(), pal.text2);
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() && !sel && current_source == "yandex" {
                language_pick = Some(option.id.to_string());
            }
            language_x += pw + 8.0;
        }
        pill_y += 28.0;

        // ---------- Сводка подборки
        cy = pill_y + 12.0;
        } else {
            // VK Mix controls are returned by VK itself, not borrowed from Rotor.
            let label_y = cy + wave_band_h + 12.0;
            icon(&p, pos2(x0 + 8.0, label_y + 8.0), 13.0, IC_ALBUM, text3(&pal));
            p.text(pos2(x0 + 21.0, label_y + 8.0), Align2::LEFT_CENTER, "Настройки ВК Микса", f_sb(11.5), text3(&pal));
            let mut vk_y = label_y + 22.0;
            for (category_index, category) in vk_settings.iter().enumerate() {
                let rows = &vk_option_rows[category_index];
                p.text(pos2(x0 + 2.0, vk_y + 8.0), Align2::LEFT_CENTER, &category.title, f_sb(11.5), text3(&pal));
                for (ri, row) in rows.iter().enumerate() {
                    let mut rx = x0;
                    let ry = vk_y + 16.0 + ri as f32 * (30.0 + gap);
                    for (option_index, width) in row {
                        let option = &category.options[*option_index];
                        let selected = self.store.state.wave_vk_options
                            .get(&category.id)
                            .is_some_and(|ids| ids.contains(&option.id));
                        let r = Rect::from_min_size(pos2(rx, ry), vec2(*width, 30.0));
                        let resp = ui.interact(
                            r,
                            Id::new(("wave-vk-option", &category.id, &option.id)),
                            Sense::click(),
                        );
                        let hov = ui.ctx().animate_bool_with_time(
                            Id::new(("wave-vk-option-hv", &category.id, &option.id)),
                            resp.hovered(),
                            0.15,
                        );
                        let fill = if selected {
                            mix(pal.surface2, pal.accent2, 0.24)
                        } else {
                            mix(pal.surface2, pal.bg, 0.25 + 0.08 * hov)
                        };
                        p.rect_filled(r, CornerRadius::same(15), fill);
                        p.rect(
                            r,
                            CornerRadius::same(15),
                            Color32::TRANSPARENT,
                            Stroke::new(1.0, if selected { alpha(pal.accent2, 0.62) } else { pal.border }),
                            StrokeKind::Inside,
                        );
                        p.text(r.center(), Align2::CENTER_CENTER, &option.title, genre_font.clone(), pal.text2);
                        if resp.clicked() {
                            vk_option_toggle = Some((category.id.clone(), option.id.clone()));
                        }
                        rx += width + gap;
                    }
                }
                vk_y += 16.0
                    + rows.len() as f32 * 30.0
                    + rows.len().saturating_sub(1) as f32 * gap
                    + if category.options.is_empty() { 0.0 } else { 6.0 };
            }
            icon(&p, pos2(x0 + 8.0, vk_y + 8.0), 13.0, IC_ALBUM, text3(&pal));
            p.text(pos2(x0 + 21.0, vk_y + 8.0), Align2::LEFT_CENTER, "Жанр", f_sb(11.5), text3(&pal));
            let selected_genre = wave::genre(&self.store.state.wave_vk_genre).id;
            for (ri, row) in genre_rows.iter().enumerate() {
                let mut rx = x0;
                let ry = vk_y + 16.0 + 6.0 + ri as f32 * (30.0 + gap);
                for (idx, width) in row {
                    let option = &wave::GENRES[*idx];
                    let r = Rect::from_min_size(pos2(rx, ry), vec2(*width, 30.0));
                    let selected = option.id == selected_genre;
                    let resp = ui.interact(r, Id::new(("wave-vk-genre", *idx)), Sense::click());
                    let hov = ui.ctx().animate_bool_with_time(Id::new(("wave-vk-genre-hv", *idx)), resp.hovered(), 0.15);
                    let fill = if selected { mix(pal.surface2, pal.accent2, 0.24) } else { mix(pal.surface2, pal.bg, 0.25 + 0.08 * hov) };
                    p.rect_filled(r, CornerRadius::same(15), fill);
                    p.rect(r, CornerRadius::same(15), Color32::TRANSPARENT, Stroke::new(1.0, if selected { alpha(pal.accent2, 0.62) } else { pal.border }), StrokeKind::Inside);
                    p.text(r.center(), Align2::CENTER_CENTER, option.label, genre_font.clone(), pal.text2);
                    if resp.clicked() && !selected {
                        genre_pick = Some(option.id.to_string());
                    }
                    rx += width + gap;
                }
            }
            cy = vk_y + 22.0 + genre_rows.len() as f32 * 30.0 + genre_rows.len().saturating_sub(1) as f32 * gap + 12.0;
        }
        let mut meta = format!(
            "{} из {} · {}",
            tracks_word(tracks.len()),
            library_size,
            if current_source == "vk" { "ВК Микс" } else { current_preset.label }
        );
        if !genres.is_empty() {
            let g: Vec<&str> = genres.iter().take(3).map(|(n, _)| n.as_str()).collect();
            meta.push_str(&format!(" · жанр: {}", g.join(", ")));
        }
        if current_source == "vk" {
            meta.push_str(&format!(
                " · {}",
                wave::genre(&self.store.state.wave_vk_genre).label
            ));
        } else {
            meta.push_str(&format!(
                " · {} · {} · {}",
                wave::diversity(&self.store.state.wave_diversity).label,
                wave::language(&self.store.state.wave_language).label,
                wave::genre(&self.store.state.wave_yandex_genre).label
            ));
        }
        p.circle_filled(pos2(x0 + 4.0, cy + 9.0), 2.5, pal.accent);
        let meta_fit = ellipsize(ui, &meta, &f_rg(12.0), (inner_w - 14.0).max(80.0));
        p.text(pos2(x0 + 13.0, cy + 9.0), Align2::LEFT_CENTER, meta_fit, f_rg(12.0), pal.text2);

        // ---------- Превью подборки
        cy += 18.0 + 10.0;
        if tracks.is_empty() {
            p.text(
                pos2(x0 + 2.0, cy + 20.0),
                Align2::LEFT_CENTER,
                "Пока нет лайков или прослушиваний для персонального подбора. Подключите Яндекс Музыку или послушайте несколько треков.",
                f_rg(13.0),
                pal.text2,
            );
        } else {
            for (i, t) in tracks.iter().take(shown).enumerate() {
                let col_i = i % cols;
                let row_i = i / cols;
                let cx = x0 + col_i as f32 * (cell_w + prev_gap);
                let cyy = cy + row_i as f32 * (prow_h + prow_gap);
                let r = Rect::from_min_size(pos2(cx, cyy), vec2(cell_w, prow_h));
                let resp = ui.interact(r, Id::new(("wave-track", i, &t.id)), Sense::click());
                let hov = ui.ctx().animate_bool_with_time(Id::new(("wave-track-hv", i, &t.id)), resp.hovered(), 0.14);
                let is_cur = cur_id.as_deref() == Some(t.id.as_str());
                let base_fill = mix(pal.surface2, pal.bg, 0.15);
                let fill = if is_cur {
                    mix(base_fill, pal.accent, 0.14)
                } else {
                    mix(base_fill, pal.accent, 0.10 * hov)
                };
                p.rect_filled(r, CornerRadius::same(9), fill);
                if hov > 0.01 || is_cur {
                    let sa = 0.30 * hov + if is_cur { 0.20 } else { 0.0 };
                    p.rect(
                        r,
                        CornerRadius::same(9),
                        Color32::TRANSPARENT,
                        Stroke::new(1.0, alpha(pal.accent, sa)),
                        StrokeKind::Inside,
                    );
                }
                let cover_r = Rect::from_min_size(pos2(r.left() + 5.0, r.center().y - 16.0), vec2(32.0, 32.0));
                self.draw_cover(&p, cover_r, 6, &t.cover, prov_tint(&t.provider), &first_letter(&t.title), base_fill);
                if hov > 0.05 {
                    p.rect_filled(cover_r, CornerRadius::same(6), alpha(Color32::BLACK, 0.34 * hov));
                    icon(&p, cover_r.center(), 13.0, IC_PLAY, alpha(Color32::WHITE, hov));
                }
                let tx2 = cover_r.right() + 9.0;
                let dur_w = 44.0;
                let max_w = (r.right() - 8.0 - dur_w - tx2).max(40.0);
                let tfont = f_sb(12.5);
                let title_col = if is_cur { mix(pal.accent, pal.text, 0.12) } else { pal.text };
                p.text(
                    pos2(tx2, r.center().y - 8.0),
                    Align2::LEFT_CENTER,
                    ellipsize(ui, &t.title, &tfont, max_w),
                    tfont,
                    title_col,
                );
                let genre = wave::genre_of(t).unwrap_or_else(|| prov_short_name(&t.provider));
                let sub = if t.artist.trim().is_empty() {
                    genre.to_string()
                } else {
                    format!("{} · {}", t.artist.trim(), genre)
                };
                let sfont = f_rg(11.0);
                p.text(
                    pos2(tx2, r.center().y + 8.5),
                    Align2::LEFT_CENTER,
                    ellipsize(ui, &sub, &sfont, max_w),
                    sfont,
                    pal.text2,
                );
                if is_cur {
                    let tnow = ui.ctx().input(|i| i.time);
                    draw_eq_bars(&p, pos2(r.right() - 17.0, r.center().y), tnow, playing, pal.accent, 14.0, 13.0);
                } else {
                    p.text(
                        pos2(r.right() - 9.0, r.center().y),
                        Align2::RIGHT_CENTER,
                        if t.duration > 0.0 { fmt_time(t.duration) } else { "—:—".to_string() },
                        f_rg(11.0),
                        text3(&pal),
                    );
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.secondary_clicked() && self.rotor_seen.contains(&t.id) {
                    self.rotor_feedback("dislike", Some(t.provider_id.clone()), Some(0.0));
                    self.toast("Rotor учтёт, что этот трек вам не понравился");
                }
                if resp.clicked() {
                    play_idx = Some(i);
                }
            }
        }

        // ---------- Действия
        if refresh {
            self.wave_seed = self
                .wave_seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407)
                ^ (now_ms() as u64);
            self.wave = None;
            self.restart_wave_provider();
        }
        if let Some(m) = mood_pick {
            self.store.state.wave_mood = m;
            self.store.save();
            self.restart_wave_provider();
        }
        if let Some(diversity) = diversity_pick {
            self.store.state.wave_diversity = diversity;
            self.store.save();
            self.restart_wave_provider();
        }
        if let Some(language) = language_pick {
            self.store.state.wave_language = language;
            self.store.save();
            self.restart_rotor_wave();
        }
        if let Some(genre_id) = genre_pick {
            if current_source == "vk" {
                self.store.state.wave_vk_genre = genre_id;
            } else {
                self.store.state.wave_yandex_genre = genre_id;
            }
            self.store.save();
            self.restart_wave_provider();
        }
        if let Some((category, option)) = vk_option_toggle {
            let options = self.store.state.wave_vk_options.entry(category.clone()).or_default();
            if let Some(index) = options.iter().position(|id| id == &option) {
                options.remove(index);
            } else {
                options.push(option);
            }
            if options.is_empty() {
                self.store.state.wave_vk_options.remove(&category);
            }
            self.store.save();
            self.restart_wave_provider();
        }
        if let Some(i) = play_idx {
            if let Some(t) = tracks.get(i) {
                let id = t.id.clone();
                self.pulse_play = Some(Instant::now());
                let _ = id;
                self.play_context(&tracks, i);
            }
        }
    }

    fn view_home(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let w = ui.available_width();
        // Avoid cloning the complete integrated libraries on every animated frame.
        // Build owned tracks only if the user actually presses Play all.
        let track_count = self.store.providers.yandex_lib.tracks.len()
            + self.store.providers.vk_lib.tracks.len()
            + self.store.providers.spotify_lib.tracks.len()
            + self.store.local.len();
        let playlists = self.store.all_playlists();
        let recent = recent_tracks(&self.store);
        let conn = self.store.connected_ids().len();
        let cur = self.now_track();
        let mut go: Option<View> = None;
        let mut play_all = false;
        let mut play_pick: Option<(Vec<Track>, usize)> = None;
        let mut theme_pick: Option<&'static str> = None;
        self.ensure_wave(track_count);
        let time = ui.ctx().input(|i| i.time);
        let htime = time as f32;
        let t_enter = self.home_enter.elapsed().as_secs_f32();
        let enter = |delay: f32| ease_out_cubic(((t_enter - delay) / 0.5).clamp(0.0, 1.0));

        // ---------------- Hero
        let hero_h = 422.0;
        let (hero_r, _) = ui.allocate_exact_size(vec2(w, hero_h), Sense::hover());
        let p = ui.painter().clone();
        ui.set_opacity(enter(0.0));
        rrect(&p, hero_r, 16, pal.surface, pal.border);
        let pad = (hero_r.width() * 0.045).clamp(26.0, 44.0);
        let wide = hero_r.width() >= 880.0;
        let disc_sz = if wide {
            (hero_r.height() * 0.60).clamp(190.0, 256.0)
        } else {
            (hero_r.width() * 0.22).clamp(128.0, 190.0)
        };
        let disc_left = if wide {
            hero_r.right() - pad - 64.0 - disc_sz
        } else {
            hero_r.right() - pad - disc_sz
        };
        let disc_c_base = pos2(disc_left + disc_sz * 0.5, hero_r.center().y);

        // Мягкие световые пятна, плавно дышащие за обложкой.
        let halo = p.with_clip_rect(hero_r);
        radial_glow(
            &halo,
            pos2(
                disc_c_base.x + (htime * 0.33).sin() * 16.0,
                disc_c_base.y + (htime * 0.41).cos() * 12.0,
            ),
            disc_sz * 1.02,
            alpha(pal.accent, 0.11 + 0.03 * (htime * 0.8).sin()),
        );
        radial_glow(
            &halo,
            pos2(
                disc_c_base.x - (htime * 0.27 + 1.0).sin() * 22.0,
                disc_c_base.y + (htime * 0.36 + 0.6).sin() * 16.0,
            ),
            disc_sz * 0.88,
            alpha(pal.accent2, 0.09 + 0.025 * (htime * 0.7 + 1.0).sin()),
        );

        let copy_left = hero_r.left() + pad;
        let copy_right = if wide { disc_left - 44.0 } else { disc_left - 16.0 };
        let copy_w = (copy_right - copy_left).max(220.0);
        let copy_top = hero_r.top() + pad - 4.0;

        // Надзаголовок с датой
        let dot_pulse = 0.5 + 0.5 * (htime * 2.2).sin();
        p.circle_filled(pos2(copy_left + 4.0, copy_top + 7.0), 5.5 + 2.5 * dot_pulse, alpha(pal.accent, 0.18));
        p.circle_filled(pos2(copy_left + 4.0, copy_top + 7.0), 3.5, pal.accent);
        p.text(pos2(copy_left + 15.0, copy_top + 7.0), Align2::LEFT_CENTER, greeting_date_line(), f_sb(12.5), pal.text2);

        // Заголовок
        let ts = if copy_w < 430.0 { 34.0 } else { 42.0 };
        let lh = ts * 1.12;
        let title_top = copy_top + 32.0;
        p.text(pos2(copy_left, title_top), Align2::LEFT_TOP, "Твоя музыка.", f_bold(ts), pal.text);
        p.text(pos2(copy_left, title_top + lh), Align2::LEFT_TOP, "Ничего лишнего.", f_bold(ts), pal.accent);

        // Подпись
        let sub_y = title_top + lh * 2.0 + 16.0;
        let sub_text = "Tishora играет только вашу музыку: из Яндекс Музыки, VK Музыки и Spotify, а ещё локальные файлы с этого компьютера.";
        let sub_w = (copy_w - 4.0).min(380.0).max(180.0);
        let sub_h = paragraph(ui, pos2(copy_left, sub_y), sub_w, sub_text, f_rg(13.5), pal.text2);

        // Кнопки
        let btn_y = sub_y + sub_h + 22.0;
        let bh = 42.0;
        let mut bx = copy_left;
        {
            let specs: [(&str, &str, BK, bool, u8); 3] = [
                ("Слушать музыку", IC_PLAY, BK::Primary, track_count > 0, 0),
                ("Сервисы", IC_PLUG, BK::Glass, true, 1),
                ("Что нового", IC_SPARKLES, BK::Ghost, true, 2),
            ];
            // На узкой ширине поджимаем отступы и шрифт, чтобы все три кнопки поместились в колонку.
            let btn_fs = if copy_w < 480.0 { 12.0 } else { 13.5 };
            let btn_pad = if copy_w < 480.0 { 13.0 } else { 20.0 };
            for (label, glyph, kind, en, tag) in specs {
                let bw = 22.0 + text_w(ui, label, f_sb(btn_fs)) + btn_pad * 2.0;
                let br = Rect::from_min_size(pos2(bx, btn_y), vec2(bw, bh));
                if paint_btn(ui, &pal, Id::new(("hero-btn", tag)), br, label, Some(glyph), kind, en, btn_fs, 9).clicked() {
                    match tag {
                        0 => play_all = true,
                        1 => go = Some(View::Services),
                        _ => go = Some(View::Versions),
                    }
                }
                bx += bw + 8.0;
            }
        }

        // Показатели
        let stats_y = btn_y + bh + 26.0;
        let stats = [
            (track_count.to_string(), "треков в библиотеке"),
            (format!("{}/3", conn), "сервисов"),
            (THEMES.len().to_string(), "тем"),
            ("8".to_string(), "EQ-пресетов"),
        ];
        let mut sx = copy_left;
        for (num, label) in &stats {
            p.text(pos2(sx, stats_y + 9.0), Align2::LEFT_CENTER, num, f_bold(20.0), pal.text);
            p.text(pos2(sx, stats_y + 31.0), Align2::LEFT_CENTER, *label, f_rg(11.5), text3(&pal));
            let cw = text_w(ui, num, f_bold(20.0)).max(text_w(ui, label, f_rg(11.5)));
            sx += cw + 28.0;
        }

        // Визуал справа: парящая обложка с орбитами и плитки сервисов
        let float_y = (htime * 0.85).sin() * 5.0;
        let disc_c = pos2(disc_c_base.x, disc_c_base.y + float_y);
        let disc_r = Rect::from_center_size(disc_c, vec2(disc_sz, disc_sz));
        let orbit_r = disc_sz * 0.5 + 15.0;
        stroke_arc(&p, disc_c, orbit_r, htime * 0.55, 1.15, Stroke::new(1.6, alpha(pal.accent, 0.42)));
        stroke_arc(&p, disc_c, orbit_r, -htime * 0.38 + 2.2, 0.85, Stroke::new(1.6, alpha(pal.accent2, 0.38)));
        let oa = htime * 0.75 + 0.4;
        p.circle_filled(pos2(disc_c.x + orbit_r * oa.cos(), disc_c.y + orbit_r * oa.sin()), 3.2, pal.accent);
        let oa2 = -htime * 0.52 + 2.8;
        p.circle_filled(
            pos2(disc_c.x + orbit_r * oa2.cos(), disc_c.y + orbit_r * oa2.sin()),
            2.4,
            alpha(pal.accent2, 0.85),
        );
        let (h_cov, h_tint, h_label) = match &cur {
            Some(t) => (t.cover.clone(), prov_tint(&t.provider), first_letter(&t.title)),
            None => (String::new(), Color32::TRANSPARENT, "@logo".to_string()),
        };
        self.draw_cover(&p, disc_r, 16, &h_cov, h_tint, &h_label, pal.surface);
        let ts2 = 38.0;
        // На широкой сцене боковые плитки выступают за обложку, на узкой — остаются внутри карточки.
        let tiles = if wide {
            [
                ("yandex", pos2(disc_r.left() - ts2 + 2.0, disc_r.top() + 2.0), 0.0f32),
                ("spotify", pos2(disc_r.right() + 22.0, disc_r.top() + 6.0), 1.7),
                ("vk", pos2(disc_r.left() - ts2 - 16.0, disc_r.bottom() - ts2 - 4.0), 3.1),
            ]
        } else {
            [
                ("yandex", pos2(disc_r.left() - ts2 * 0.72, disc_r.top() + 2.0), 0.0f32),
                ("spotify", pos2(disc_r.right() - ts2 * 0.5, disc_r.top() - 10.0), 1.7),
                ("vk", pos2(disc_r.left() - ts2 * 0.72, disc_r.bottom() - ts2 - 2.0), 3.1),
            ]
        };
        for (id, tl, ph) in tiles {
            let tl = pos2(tl.x + (htime * 0.6 + ph).cos() * 2.0, tl.y + (htime * 0.9 + ph).sin() * 4.5);
            let r = Rect::from_min_size(tl, vec2(ts2, ts2));
            let halo = r.expand(4.0);
            p.rect_filled(halo, CornerRadius::same(14), pal.surface);
            self.logo_tile(&p, r, id, 10, 0.20);
        }
        ui.set_opacity(1.0);

        // ---------------- Моя волна
        ui.add_space(14.0);
        ui.set_opacity(enter(0.08));
        self.home_wave(ui);
        ui.set_opacity(1.0);

        // ---------------- Продолжить
        ui.add_space(6.0);
        if !recent.is_empty() {
            ui.set_opacity(enter(0.16));
            if section_head(ui, &pal, "Продолжить", Some("Вы недавно слушали"), Some("История")) {
                go = Some(View::Recent);
            }
            if let Some(i) = self.tile_row(ui, &recent, "home-recent") {
                play_pick = Some((recent.clone(), i));
            }
            ui.set_opacity(1.0);
        }

        // ---------------- Плейлисты из сервисов
        if !playlists.is_empty() {
            ui.set_opacity(enter(0.22));
            let provider_pls = playlists.iter().filter(|p| !p.provider.is_empty()).count();
            let title = if provider_pls > 0 { "Плейлисты из сервисов" } else { "Мои плейлисты" };
            let sub = if provider_pls > 0 { "Импортированы при синхронизации" } else { "Собраны вручную" };
            if section_head(ui, &pal, title, Some(sub), Some("Все плейлисты")) {
                go = Some(View::Library);
            }
            let shown: Vec<Playlist> = playlists.iter().take(12).cloned().collect();
            self.playlist_grid(ui, &shown, "home-pls");
            ui.set_opacity(1.0);
        }

        // ---------------- Сервисы
        ui.add_space(10.0);
        ui.set_opacity(enter(0.28));
        let svc_title = if conn > 0 { "Ваши сервисы" } else { "С чего начать" };
        let svc_sub = if conn > 0 { "Нажмите на сервис, чтобы открыть настройки" } else { "Подключите любой сервис — и плеер откроется" };
        section_head(ui, &pal, svc_title, Some(svc_sub), None);
        if self.svc_tiles(ui) {
            go = Some(View::Services);
        }
        ui.set_opacity(1.0);

        // ---------------- Нижние панели
        ui.add_space(28.0);
        ui.set_opacity(enter(0.34));
        let p = ui.painter().clone();
        let duo_gap = 26.0;
        let side_w = ((w - duo_gap) * 0.75 / 2.4).clamp(226.0, 330.0);
        let main_w = w - duo_gap - side_w;
        let spad = 18.0;
        let h3_font = f_sb(13.5);
        let p_font = f_rg(12.5);
        let main_inner = main_w - spad * 2.0;
        let main_txt = "Добавьте MP3, WAV, FLAC, OGG или M4A с этого компьютера — они останутся в Tishora и никуда не отправятся.";
        let main_ph = measure_h(ui, main_txt, p_font.clone(), main_inner);
        let main_h = spad + 20.0 + 8.0 + main_ph + 14.0 + 38.0 + spad;
        let side_inner = side_w - spad * 2.0;
        let s1_txt = "Восемь спокойных акцентов и светлая тема. Выберите настроение — интерфейс изменится сразу.";
        let s1_ph = measure_h(ui, s1_txt, p_font.clone(), side_inner);
        let s1_h = spad + 20.0 + 8.0 + s1_ph + 12.0 + 26.0 + 12.0 + 38.0 + spad;
        let s2_txt = format!("Версия {}: коротко о том, что изменилось в Tishora.", APP_VERSION);
        let s2_ph = measure_h(ui, &s2_txt, p_font.clone(), side_inner);
        let s2_h = spad + 20.0 + 8.0 + s2_ph + 12.0 + 38.0 + spad;
        let duo_h = main_h.max(s1_h + 14.0 + s2_h);
        let (area, _) = ui.allocate_exact_size(vec2(w, duo_h), Sense::hover());

        // Левая панель — локальные файлы
        let main_r = Rect::from_min_size(area.min, vec2(main_w, main_h));
        rrect(&p, main_r, 12, pal.surface, pal.border);
        {
            let hx = main_r.left() + spad;
            let hy = main_r.top() + spad + 10.0;
            icon(&p, pos2(hx + 8.0, hy), 15.5, IC_FOLDER, text3(&pal));
            p.text(pos2(hx + 20.0, hy), Align2::LEFT_CENTER, "Локальные файлы", h3_font.clone(), pal.text);
            paragraph(ui, pos2(hx, main_r.top() + spad + 28.0), main_inner, main_txt, p_font.clone(), pal.text2);
            let btn_y = main_r.top() + spad + 28.0 + main_ph + 14.0;
            let label = "Открыть локальные файлы";
            let bw = 15.0 + 7.0 + text_w(ui, label, f_sb(13.0)) + 40.0;
            let br = Rect::from_min_size(pos2(hx, btn_y), vec2(bw, 38.0));
            if paint_btn(ui, &pal, Id::new("duo-local"), br, label, Some(IC_UPLOAD), BK::Glass, true, 13.0, 9).clicked() {
                go = Some(View::Local);
            }
        }

        // Правая панель 1 — студия тем
        let s1_r = Rect::from_min_size(pos2(area.right() - side_w, area.top()), vec2(side_w, s1_h));
        rrect(&p, s1_r, 12, pal.surface, pal.border);
        let sx = s1_r.left() + spad;
        let sy = s1_r.top() + spad + 10.0;
        icon(&p, pos2(sx + 8.0, sy), 15.5, IC_PALETTE, text3(&pal));
        p.text(pos2(sx + 20.0, sy), Align2::LEFT_CENTER, "Студия тем", h3_font.clone(), pal.text);
        paragraph(ui, pos2(sx, s1_r.top() + spad + 28.0), side_inner, s1_txt, p_font.clone(), pal.text2);
        let dots_y = s1_r.top() + spad + 28.0 + s1_ph + 12.0 + 13.0;
        let dot_gap = 7.0_f32;
        let dot_sz = 26.0_f32;
        let row_w = 8.0 * dot_sz + 7.0 * dot_gap;
        let dots_x = sx + ((side_inner - row_w) * 0.5).max(0.0);
        for (i, (id, _name)) in THEMES.iter().enumerate() {
            let dr = Rect::from_min_size(pos2(dots_x + i as f32 * (dot_sz + dot_gap), dots_y - 13.0), vec2(dot_sz, dot_sz));
            let dresp = ui.interact(dr, Id::new(("duo-dot", i)), Sense::click());
            let tp = theme::palette(id);
            let sel = self.store.state.theme == *id;
            let c = dr.center();
            p.circle_filled(c, 12.5, tp.bg);
            let stroke_col = if sel { pal.accent } else if dresp.hovered() { pal.text2 } else { pal.border };
            p.circle_stroke(c, 12.5, Stroke::new(if sel { 2.0 } else { 1.0 }, stroke_col));
            p.circle_filled(c + vec2(-2.0, -1.0), 6.5, tp.accent);
            p.circle_filled(c + vec2(2.5, 2.0), 4.5, tp.accent2);
            if dresp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if dresp.clicked() && !sel {
                theme_pick = Some(id);
            }
        }
        let s1_btn_y = s1_r.top() + spad + 28.0 + s1_ph + 12.0 + 26.0 + 12.0;
        let s1_btn = Rect::from_min_size(pos2(sx, s1_btn_y), vec2(side_inner, 38.0));
        if paint_btn(ui, &pal, Id::new("duo-theme"), s1_btn, "Открыть студию", Some(IC_SPARKLES), BK::Glass, true, 13.0, 9).clicked() {
            go = Some(View::Settings);
        }

        // Правая панель 2 — что нового
        let s2_r = Rect::from_min_size(pos2(area.right() - side_w, area.top() + s1_h + 14.0), vec2(side_w, s2_h));
        rrect(&p, s2_r, 12, pal.surface, pal.border);
        let sx2 = s2_r.left() + spad;
        let sy2 = s2_r.top() + spad + 10.0;
        icon(&p, pos2(sx2 + 8.0, sy2), 15.5, IC_SPARKLES, text3(&pal));
        p.text(pos2(sx2 + 20.0, sy2), Align2::LEFT_CENTER, "Что нового", h3_font.clone(), pal.text);
        paragraph(ui, pos2(sx2, s2_r.top() + spad + 28.0), side_inner, &s2_txt, p_font.clone(), pal.text2);
        let s2_btn_y = s2_r.top() + spad + 28.0 + s2_ph + 12.0;
        let s2_btn = Rect::from_min_size(pos2(sx2, s2_btn_y), vec2(side_inner, 38.0));
        if paint_btn(ui, &pal, Id::new("duo-vers"), s2_btn, "Смотреть изменения", Some(IC_SPARKLES), BK::Ghost, true, 13.0, 9).clicked() {
            go = Some(View::Versions);
        }

        // ---------------- Действия после отрисовки
        ui.set_opacity(1.0);
        if let Some(id) = theme_pick {
            self.store.state.theme = id.to_string();
            self.store.save();
        }
        if let Some((list, idx)) = play_pick {
            self.play_context(&list, idx);
        }
        if play_all {
            let all_tracks = self.store.all_tracks();
            if all_tracks.is_empty() {
                self.toast("Треков пока нет. Подключите сервис или добавьте локальные файлы.");
            } else if self.store.state.shuffle && all_tracks.len() > 1 {
                let mut list = all_tracks.clone();
                let n = list.len();
                list.rotate_left(rand::random::<usize>() % n);
                self.play_context(&list, 0);
            } else {
                self.play_context(&all_tracks, 0);
            }
        }
        if let Some(v) = go {
            self.go(v);
        }
    }

    // -------------------------------------------------------------- история

    fn view_recent(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let tracks = recent_tracks(&self.store);
        let mut play_all = false;
        page_head(ui, &pal, "История", "Вы недавно слушали", "Треки, которые вы включали последними.");
        ui.horizontal(|ui| {
            if inline_btn(ui, &pal, Id::new("recent-play"), "Слушать всё", Some(IC_PLAY), BK::Primary, !tracks.is_empty()) {
                play_all = true;
            }
            ui.add_space(4.0);
            ui.label(RichText::new(tracks_word(tracks.len())).font(f_rg(12.5)).color(text3(&pal)));
        });
        ui.add_space(14.0);
        if tracks.is_empty() {
            self.empty_note(ui, "Пока нет истории прослушиваний. Включите любой трек — он появится здесь.");
        } else {
            self.track_list(ui, &tracks, "recent");
        }
        if play_all {
            let list = tracks.clone();
            self.play_context(&list, 0);
        }
    }

    // -------------------------------------------------------------- плейлист

    fn view_playlist(&mut self, ui: &mut Ui, pl: &Playlist) {
        let pal = self.pal;
        let tracks = self.store.playlist_tracks(pl);
        let w = ui.available_width();
        let mut play = false;
        let mut play_shuffled = false;
        let mut open_ext = false;
        ui.add_space(8.0);

        let head_h = 206.0;
        let (head, _) = ui.allocate_exact_size(vec2(w, head_h), Sense::hover());
        let p = ui.painter().clone();
        let art_sz = 188.0_f32;
        let art_r = Rect::from_min_size(pos2(head.left(), head.top() + 4.0), vec2(art_sz, art_sz));
        let cov = pl.cover.clone().unwrap_or_default();
        let label = format!("@pl:{}", pl.provider);
        self.draw_cover(&p, art_r, 14, &cov, prov_tint(&pl.provider), &label, pal.bg);
        let tx = art_r.right() + 26.0;
        let tw_max = (head.right() - tx).max(120.0);
        p.text(pos2(tx, head.top() + 16.0), Align2::LEFT_CENTER, format!("Плейлист · {}", prov_name(&pl.provider)), f_sb(12.5), pal.text2);
        let tf = f_bold(32.0);
        p.text(pos2(tx, head.top() + 48.0), Align2::LEFT_CENTER, ellipsize(ui, &pl.title, &tf, tw_max), tf, pal.text);
        let desc = pl.description.trim().to_string();
        let meta_y = if !desc.is_empty() {
            let df = f_rg(13.0);
            p.text(pos2(tx, head.top() + 78.0), Align2::LEFT_CENTER, ellipsize(ui, &desc, &df, tw_max.min(560.0)), df, pal.text2);
            head.top() + 104.0
        } else {
            head.top() + 88.0
        };
        let meta = format!("{} · {}", tracks_word(tracks.len()), duration_text(total_duration(&tracks)));
        p.text(pos2(tx, meta_y), Align2::LEFT_CENTER, meta, f_sb(12.0), text3(&pal));
        let btn_y = meta_y + 16.0;
        let specs: [(&str, &str, BK, bool, u8); 3] = [
            ("Слушать плейлист", IC_PLAY, BK::Primary, !tracks.is_empty(), 0),
            ("Перемешать", IC_SHUFFLE, BK::Glass, !tracks.is_empty(), 1),
            ("Открыть в сервисе", IC_EXTERNAL, BK::Ghost, pl.external_url.is_some(), 2),
        ];
        let mut bx = tx;
        for (label, glyph, kind, en, tag) in specs {
            if tag == 2 && !en {
                continue;
            }
            let bw = 15.0 + 7.0 + text_w(ui, label, f_sb(13.5)) + 40.0;
            let br = Rect::from_min_size(pos2(bx, btn_y), vec2(bw, 42.0));
            if paint_btn(ui, &pal, Id::new(("pl-btn", tag)), br, label, Some(glyph), kind, en, 13.5, 9).clicked() {
                match tag {
                    0 => play = true,
                    1 => play_shuffled = true,
                    _ => open_ext = true,
                }
            }
            bx += bw + 8.0;
        }

        ui.add_space(8.0);
        section_head(ui, &pal, "Треки", Some(&format!("{} в этом плейлисте", tracks_word(tracks.len()))), None);
        if tracks.is_empty() {
            self.empty_note(ui, "В этом плейлисте пока нет загруженных треков. Нажмите «Синхронизировать» в карточке сервиса.");
        } else {
            let key = format!("playlist-{}", pl.id);
            self.track_list(ui, &tracks, &key);
        }

        if play {
            let list = tracks.clone();
            self.play_context(&list, 0);
        } else if play_shuffled {
            let mut list = tracks.clone();
            if list.len() > 1 {
                let n = list.len();
                list.rotate_left(rand::random::<usize>() % n);
            }
            self.store.state.shuffle = true;
            self.store.save();
            self.play_context(&list, 0);
        }
        if open_ext {
            if let Some(url) = pl.external_url.clone() {
                let _ = webbrowser::open(&url);
            }
        }
    }
}

// ------------------------------------------------------------------ экраны: поиск, библиотека, лайки, локальные, сервисы, версии, настройки

impl TishoraApp {
    fn muted_line(&self, ui: &mut Ui, text: &str) {
        ui.add(Label::new(RichText::new(text).font(f_rg(13.0)).color(self.pal.text2)).wrap());
    }

    fn view_search(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        page_head(
            ui,
            &pal,
            "Поиск",
            "Найдём что-нибудь?",
            "Треки, исполнители и альбомы в подключённых сервисах",
        );
        if !self.store.has_connected() {
            self.empty_note(ui, "Пока не подключён ни один сервис — поиску негде искать.");
            ui.add_space(12.0);
            if inline_btn(ui, &pal, Id::new("search-connect"), "Подключить сервис", Some(IC_PLUG), BK::Primary, true) {
                self.go(View::Services);
            }
            return;
        }

        // Крупное поле поиска
        let sw = ui.available_width().min(620.0);
        let (sr, _) = ui.allocate_exact_size(vec2(sw, 44.0), Sense::hover());
        let p = ui.painter().clone();
        rrect(&p, sr, 10, pal.surface, pal.border);
        icon(&p, pos2(sr.left() + 18.0, sr.center().y), 15.0, IC_SEARCH, text3(&pal));
        let er = Rect::from_min_max(pos2(sr.left() + 38.0, sr.top() + 1.0), pos2(sr.right() - 12.0, sr.bottom() - 1.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(er));
        let mut focused = false;
        child.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let resp = ui.add(
                TextEdit::singleline(&mut self.query)
                    .id(Id::new("search-big"))
                    .frame(false)
                    .hint_text(RichText::new("Что послушаем? Например, название трека или исполнитель").color(text3(&pal)))
                    .font(f_rg(14.0))
                    .desired_width(er.width())
                    .vertical_align(Align::Center)
                    .margin(Margin::symmetric(0, 10)),
            );
            focused = resp.has_focus();
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                self.last_query = String::new();
            }
        });
        if focused {
            p.rect(sr, CornerRadius::same(10), Color32::TRANSPARENT, Stroke::new(1.0, alpha(pal.accent, 0.55)), StrokeKind::Inside);
        }
        ui.add_space(16.0);

        let qlen = self.query.trim().chars().count();
        if qlen < 2 {
            self.muted_line(ui, "Введите хотя бы два символа — поиск идёт по всем подключённым сервисам сразу.");
            return;
        }
        if self.search.in_flight > 0 && self.search.groups.is_empty() && self.search.errors.is_empty() {
            ui.horizontal(|ui| {
                p.circle_filled(pos2(ui.cursor().left() + 6.0, ui.cursor().top() + 10.0), 3.5, pal.accent);
                ui.add_space(14.0);
                ui.label(RichText::new("Ищем…").font(f_rg(13.0)).color(pal.text2));
            });
            return;
        }
        if self.search.finished && self.search.groups.is_empty() && self.search.errors.is_empty() {
            self.muted_line(ui, "Ничего не нашлось. Попробуйте другой запрос.");
        }
        for (prov, err) in self.search.errors.clone() {
            ui.add(
                Label::new(RichText::new(format!("{}: {}", prov_name(prov), err)).font(f_rg(13.0)).color(hex_red())).wrap(),
            );
            ui.add_space(6.0);
        }
        if self.search.in_flight > 0 && (!self.search.groups.is_empty() || !self.search.errors.is_empty()) {
            self.muted_line(ui, "Ищем в остальных сервисах…");
            ui.add_space(6.0);
        }
        let groups = self.search.groups.clone();
        for (prov, catalog) in groups {
            let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
            let hp = ui.painter().clone();
            let lr = Rect::from_min_size(pos2(hr.left(), hr.top() + 2.0), vec2(28.0, 28.0));
            self.logo_tile(&hp, lr, prov, 8, 0.20);
            hp.text(
                pos2(lr.right() + 10.0, hr.center().y),
                Align2::LEFT_CENTER,
                format!("{} · {}", prov_name(prov), catalog.tracks.len() + catalog.artists.len() + catalog.albums.len() + catalog.playlists.len()),
                f_bold(15.0),
                pal.text,
            );
            if !catalog.tracks.is_empty() {
                ui.add_space(4.0);
                section_head(ui, &pal, "Треки", None, None);
                let key = format!("search-{}-tracks", prov);
                self.track_list(ui, &catalog.tracks, &key);
            }
            for (heading, items, key) in [
                ("Исполнители", catalog.artists, "artists"),
                ("Альбомы", catalog.albums, "albums"),
                ("Плейлисты", catalog.playlists, "playlists"),
            ] {
                if items.is_empty() { continue; }
                section_head(ui, &pal, heading, Some(&format!("{} найдено", items.len())), None);
                for (idx, item) in items.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
                    if resp.hovered() { ui.painter().rect_filled(r, CornerRadius::same(7), pal.surface); }
                    ui.painter().text(pos2(r.left() + 10.0, r.center().y - 7.0), Align2::LEFT_CENTER,
                        ellipsize(ui, &item.title, &f_sb(13.0), r.width() - 24.0), f_sb(13.0), pal.text);
                    if !item.subtitle.is_empty() {
                        ui.painter().text(pos2(r.left() + 10.0, r.center().y + 10.0), Align2::LEFT_CENTER,
                            ellipsize(ui, &item.subtitle, &f_rg(11.0), r.width() - 24.0), f_rg(11.0), text3(&pal));
                    }
                    if resp.clicked() && !item.url.is_empty() { let _ = webbrowser::open(&item.url); }
                    if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
                    let _ = idx;
                }
                let _ = key;
            }
            ui.add_space(16.0);
        }
    }

    fn view_library(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        page_head(
            ui,
            &pal,
            "Библиотека",
            "Вся ваша музыка",
            "Треки и плейлисты подключённых сервисов",
        );
        if !self.store.has_connected() {
            self.empty_note(ui, "Сервисы не подключены. Подключите сервис или добавьте локальные файлы.");
            ui.add_space(12.0);
            if inline_btn(ui, &pal, Id::new("lib-connect"), "Подключить сервис", Some(IC_PLUG), BK::Primary, true) {
                self.go(View::Services);
            }
            return;
        }
        let sections: Vec<(&'static str, UserInfo, Vec<Track>, usize, usize)> = PROV_IDS
            .iter()
            .filter(|p| self.has_service(p))
            .map(|p| {
                let lib = match *p {
                    "yandex" => &self.store.providers.yandex_lib,
                    "vk" => &self.store.providers.vk_lib,
                    _ => &self.store.providers.spotify_lib,
                };
                (
                    *p,
                    lib.user.clone().unwrap_or_default(),
                    lib.tracks.iter().take(40).cloned().collect(),
                    lib.tracks.len(),
                    lib.playlists.len(),
                )
            })
            .collect();
        for (p_id, user, preview, total, pls) in &sections {
            let w = ui.available_width();
            let (hr, _) = ui.allocate_exact_size(vec2(w, 46.0), Sense::hover());
            let hp = ui.painter().clone();
            let lr = Rect::from_min_size(pos2(hr.left(), hr.center().y - 19.0), vec2(38.0, 38.0));
            self.logo_tile(&hp, lr, p_id, 10, 0.20);
            let tx = lr.right() + 12.0;
            let busy = self.syncing.contains(p_id);
            let btn_label = if busy { "Синхронизация…" } else { "Синхронизировать" };
            let bw = 14.0 + 6.0 + text_w(ui, btn_label, f_sb(12.5)) + 28.0;
            let br = Rect::from_min_size(pos2(hr.right() - bw, hr.center().y - 17.0), vec2(bw, 34.0));
            let text_max = (br.left() - 12.0 - tx).max(60.0);
            let name = if user.name.is_empty() { prov_name(p_id).to_string() } else { user.name.clone() };
            let nf = f_bold(16.0);
            hp.text(pos2(tx, hr.center().y - 9.0), Align2::LEFT_CENTER, ellipsize(ui, &name, &nf, text_max), nf, pal.text);
            let mut meta = String::new();
            if !user.login.is_empty() {
                meta.push_str(&format!("@{} · ", user.login));
            }
            meta.push_str(&format!(
                "{} · {}",
                tracks_word(*total),
                plural_ru(*pls, "плейлист", "плейлиста", "плейлистов")
            ));
            if *p_id == "spotify" && !user.product.is_empty() && !user.product.eq_ignore_ascii_case("premium") {
                meta.push_str(" · без Premium");
            }
            let mf = f_rg(11.5);
            hp.text(pos2(tx, hr.center().y + 9.0), Align2::LEFT_CENTER, ellipsize(ui, &meta, &mf, text_max), mf, text3(&pal));
            if paint_btn(ui, &pal, Id::new(("lib-sync", *p_id)), br, btn_label, Some(IC_SYNC), BK::Glass, !busy, 12.5, 8).clicked() {
                self.start_sync(p_id);
            }
            ui.add_space(4.0);
            if preview.is_empty() {
                self.muted_line(ui, "Треков пока нет — нажмите «Синхронизировать».");
            } else {
                let key = format!("lib-{}", p_id);
                self.track_list(ui, preview, &key);
                if *total > preview.len() {
                    self.muted_line(
                        ui,
                        &format!("Показаны первые {} из {}. Остальные доступны в плейлистах и поиске.", preview.len(), total),
                    );
                }
            }
            ui.add_space(16.0);
            let (dr, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
            ui.painter().line_segment([dr.left_top(), dr.right_top()], Stroke::new(1.0, pal.border));
            ui.add_space(16.0);
        }
        let playlists = self.store.all_playlists();
        if !playlists.is_empty() {
            section_head(ui, &pal, "Плейлисты", Some("Импортированы из подключённых сервисов"), None);
            self.playlist_grid(ui, &playlists, "lib-pls");
        }
    }

    fn view_liked(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let tracks = self.store.liked_tracks();
        let mut play_all = false;
        page_head(ui, &pal, "Мне нравится", "Любимые треки", "Треки, которые вы отметили сердечком");
        ui.horizontal(|ui| {
            if inline_btn(ui, &pal, Id::new("liked-play"), "Слушать всё", Some(IC_PLAY), BK::Primary, !tracks.is_empty()) {
                play_all = true;
            }
            ui.add_space(4.0);
            ui.label(RichText::new(tracks_word(tracks.len())).font(f_rg(12.5)).color(text3(&pal)));
        });
        ui.add_space(14.0);
        if tracks.is_empty() {
            self.empty_note(ui, "Пока ничего не отмечено. Нажмите на сердечко рядом с треком — он появится здесь.");
        } else {
            self.track_list(ui, &tracks, "liked");
        }
        if play_all {
            let list = tracks.clone();
            self.play_context(&list, 0);
        }
    }

    fn view_local(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let local = self.store.local.clone();
        let mut add = false;
        let mut play_all = false;
        page_head(
            ui,
            &pal,
            "Локальные файлы",
            "Музыка с компьютера",
            "MP3, WAV, FLAC, OGG, M4A и AAC с вашего компьютера — без загрузки в интернет",
        );
        ui.horizontal(|ui| {
            if inline_btn(ui, &pal, Id::new("local-add"), "Добавить файлы", Some(IC_PLUS), BK::Primary, true) {
                add = true;
            }
            if inline_btn(ui, &pal, Id::new("local-play"), "Слушать всё", Some(IC_PLAY), BK::Glass, !local.is_empty()) {
                play_all = true;
            }
            ui.add_space(4.0);
            let n = if local.is_empty() { "Пока пусто".to_string() } else { plural_ru(local.len(), "файл", "файла", "файлов") };
            ui.label(RichText::new(n).font(f_rg(12.5)).color(text3(&pal)));
        });
        ui.add_space(14.0);
        if local.is_empty() {
            self.empty_note(
                ui,
                "Здесь пока пусто. Нажмите «Добавить файлы» и выберите музыку на диске — названия и исполнители подхватятся из имён файлов вида «Исполнитель - Название».",
            );
        } else {
            self.track_list(ui, &local, "local");
        }
        if add {
            self.add_local_files();
        }
        if play_all {
            let list = local.clone();
            self.play_context(&list, 0);
        }
    }

    fn view_services(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let conn = self.store.connected_ids().len();
        page_head(
            ui,
            &pal,
            "Сервисы",
            "Сервисы и интеграции",
            "Подключите сервисы — и ваша музыка появится в Tishora. Можно подключить все три.",
        );
        ui.horizontal(|ui| {
            inline_pill(ui, &pal, &format!("Подключено {} из 3 сервисов", conn), conn > 0, Some(IC_PLUG));
            ui.add_space(2.0);
            ui.label(RichText::new("Токены хранятся только на этом компьютере").font(f_rg(12.0)).color(text3(&pal)));
        });
        ui.add_space(14.0);
        for id in PROV_IDS {
            self.service_card(ui, id);
            ui.add_space(14.0);
        }
        self.muted_line(
            ui,
            "Токены и настройки хранятся только на вашем компьютере и отправляются только в API самих сервисов. Локальные файлы добавляются на странице «Локальные файлы».",
        );
    }

    fn service_card(&mut self, ui: &mut Ui, id: &'static str) {
        let pal = self.pal;
        if id == "spotify" {
            let cur = self.spotify_input.trim().to_string();
            if cur != self.store.providers.spotify.client_id {
                self.store.providers.spotify.client_id = cur;
                self.store.save();
            }
        }
        let connected = self.has_service(id);
        let syncing = self.syncing.contains(id);
        let spotify_logging = self.spotify_logging;
        let status_line: Option<String> = if connected {
            match id {
                "yandex" => {
                    let lib = &self.store.providers.yandex_lib;
                    let who = lib
                        .user
                        .as_ref()
                        .map(|u| if u.name.is_empty() { u.login.clone() } else { u.name.clone() })
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "аккаунт Яндекса".into());
                    Some(format!(
                        "{} · {} · {}",
                        who,
                        tracks_word(lib.tracks.len()),
                        plural_ru(lib.playlists.len(), "плейлист", "плейлиста", "плейлистов")
                    ))
                }
                "vk" => {
                    let lib = &self.store.providers.vk_lib;
                    let who = lib
                        .user
                        .as_ref()
                        .map(|u| u.name.clone())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "аккаунт VK".into());
                    Some(format!(
                        "{} · {} · {}",
                        who,
                        tracks_word(lib.tracks.len()),
                        plural_ru(lib.playlists.len(), "плейлист", "плейлиста", "плейлистов")
                    ))
                }
                _ => {
                    let lib = &self.store.providers.spotify_lib;
                    let who = lib
                        .user
                        .as_ref()
                        .map(|u| u.name.clone())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "аккаунт Spotify".into());
                    let prod = lib.user.as_ref().map(|u| u.product.clone()).unwrap_or_default();
                    let tail = if !prod.is_empty() && !prod.eq_ignore_ascii_case("premium") {
                        format!(" · тариф {}", prod)
                    } else {
                        String::new()
                    };
                    Some(format!(
                        "{} · {} · {}{}",
                        who,
                        tracks_word(lib.tracks.len()),
                        plural_ru(lib.playlists.len(), "плейлист", "плейлиста", "плейлистов"),
                        tail
                    ))
                }
            }
        } else {
            None
        };
        let spotify_no_premium = id == "spotify"
            && connected
            && self
                .store
                .providers
                .spotify_lib
                .user
                .as_ref()
                .map(|u| !u.product.is_empty() && !u.product.eq_ignore_ascii_case("premium"))
                .unwrap_or(false);
        let yandex_login_ui = self.yandex_login.as_ref().map(|y| (y.user_code.clone(), y.url.clone()));
        let last_msg = self.last_sync_msg.get(id).cloned();

        let mut do_sync = false;
        let mut do_logout = false;
        let mut do_login = false;
        let mut do_vk_connect = false;
        let mut do_vk_open = false;
        let mut yandex_cancel = false;
        let mut yandex_reopen = false;
        let mut spotify_cancel = false;

        let stroke = if connected { alpha(pal.accent, 0.35) } else { pal.border };
        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, stroke))
            .shadow(glass_shadow(&pal))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                let w = ui.available_width();
                let desc_w = (w - 70.0).max(120.0);
                let desc_h = measure_h(ui, prov_desc(id), f_rg(12.5), desc_w);
                let status_h = if status_line.is_some() { 18.0 } else { 0.0 };
                let header_h = 25.0 + desc_h + status_h + 10.0;
                let (hr, _) = ui.allocate_exact_size(vec2(w, header_h), Sense::hover());
                let p = ui.painter().clone();
                let lr = Rect::from_min_size(pos2(hr.left(), hr.top()), vec2(52.0, 52.0));
                self.logo_tile(&p, lr, id, 12, 0.20);
                let tx = lr.right() + 14.0;
                p.text(pos2(tx, hr.top() + 11.0), Align2::LEFT_CENTER, prov_name(id), f_bold(18.0), pal.text);
                let status = if syncing { "Синхронизация…" } else if connected { "Подключён" } else { "Не подключён" };
                let pfont = f_sb(11.0);
                let pill_connected = connected && !syncing;
                let pw = text_w(ui, status, pfont.clone()) + if pill_connected { 31.0 } else { 16.0 };
                let pr = Rect::from_min_size(pos2(hr.right() - pw, hr.top() + 2.0), vec2(pw, 22.0));
                let (pfill, pcol) = if pill_connected {
                    (alpha(green_on(), 0.13), green_on())
                } else {
                    (pal.surface2, pal.text2)
                };
                p.rect_filled(pr, CornerRadius::same(6), pfill);
                if pill_connected {
                    icon(&p, pos2(pr.left() + 12.0, pr.center().y), 11.0, IC_CHECK, pcol);
                    p.text(pos2(pr.left() + 21.0, pr.center().y), Align2::LEFT_CENTER, status, pfont, pcol);
                } else {
                    p.text(pr.center(), Align2::CENTER_CENTER, status, pfont, pcol);
                }
                paragraph(ui, pos2(tx, hr.top() + 25.0), desc_w, prov_desc(id), f_rg(12.5), pal.text2);
                if let Some(line) = &status_line {
                    let lf = f_rg(12.5);
                    p.text(
                        pos2(tx, hr.top() + 25.0 + desc_h + 10.0),
                        Align2::LEFT_CENTER,
                        ellipsize(ui, line, &lf, desc_w),
                        lf,
                        mix(pal.accent, pal.text, 0.35),
                    );
                }

                match id {
                    "yandex" => {
                        if connected {
                            ui.horizontal(|ui| {
                                if inline_btn(
                                    ui,
                                    &pal,
                                    Id::new("ya-sync"),
                                    if syncing { "Синхронизация…" } else { "Синхронизировать" },
                                    Some(IC_SYNC),
                                    BK::Primary,
                                    !syncing,
                                ) {
                                    do_sync = true;
                                }
                                if inline_btn(ui, &pal, Id::new("ya-logout"), "Выйти", None, BK::Ghost, true) {
                                    do_logout = true;
                                }
                            });
                        } else if let Some((code, url)) = &yandex_login_ui {
                            Frame::new()
                                .fill(mix(pal.bg, pal.accent, 0.08))
                                .corner_radius(CornerRadius::same(12))
                                .inner_margin(Margin::same(14))
                                .stroke(Stroke::new(1.0, alpha(pal.accent, 0.30)))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new("Код для входа в Яндекс").font(f_rg(12.5)).color(pal.text2));
                                    ui.add_space(2.0);
                                    ui.label(RichText::new(code).font(f_bold(30.0)).color(mix(pal.accent, pal.text, 0.25)));
                                    ui.add_space(2.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(format!(
                                                "Откройте {}, введите код и подтвердите вход. Браузер уже открыт — это окно обновится само.",
                                                url
                                            ))
                                            .font(f_rg(12.5))
                                            .color(pal.text2),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if inline_btn(ui, &pal, Id::new("ya-reopen"), "Открыть страницу ещё раз", None, BK::Glass, true) {
                                            yandex_reopen = true;
                                        }
                                        if inline_btn(ui, &pal, Id::new("ya-cancel"), "Отмена", None, BK::Ghost, true) {
                                            yandex_cancel = true;
                                        }
                                    });
                                });
                        } else {
                            ui.horizontal(|ui| {
                                if inline_btn(ui, &pal, Id::new("ya-login"), "Войти через Яндекс", Some(IC_PLUG), BK::Primary, true) {
                                    do_login = true;
                                }
                                ui.add(
                                    Label::new(
                                        RichText::new("Откроется браузер и страница ya.ru/device")
                                            .font(f_rg(12.5))
                                            .color(pal.text2),
                                    )
                                    .wrap(),
                                );
                            });
                        }
                    }
                    "vk" => {
                        if connected {
                            ui.horizontal(|ui| {
                                if inline_btn(
                                    ui,
                                    &pal,
                                    Id::new("vk-sync"),
                                    if syncing { "Синхронизация…" } else { "Синхронизировать" },
                                    Some(IC_SYNC),
                                    BK::Primary,
                                    !syncing,
                                ) {
                                    do_sync = true;
                                }
                                if inline_btn(ui, &pal, Id::new("vk-logout"), "Выйти", None, BK::Ghost, true) {
                                    do_logout = true;
                                }
                            });
                        } else {
                            ui.horizontal(|ui| {
                                if inline_btn(ui, &pal, Id::new("vk-open"), "Открыть VK для входа", Some(IC_EXTERNAL), BK::VkBlue, true) {
                                    do_vk_open = true;
                                }
                                ui.add(
                                    Label::new(
                                        RichText::new("После входа скопируйте ссылку из адресной строки или токен и вставьте ниже.")
                                            .font(f_rg(12.5))
                                            .color(pal.text2),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                let idw = (w - 220.0).clamp(180.0, 460.0);
                                input_field(ui, &pal, &mut self.vk_input, "Ссылка после входа или токен VK", idw, true);
                                if inline_btn(ui, &pal, Id::new("vk-connect"), "Подключить", Some(IC_CHECK), BK::Primary, true) {
                                    do_vk_connect = true;
                                }
                            });
                        }
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Client ID").font(f_rg(13.0)).color(pal.text2));
                            let idw = (w - 350.0).clamp(160.0, 300.0);
                            input_field(ui, &pal, &mut self.spotify_input, "Client ID приложения из Developer Dashboard", idw, false);
                            if connected {
                                if inline_btn(
                                    ui,
                                    &pal,
                                    Id::new("sp-sync"),
                                    if syncing { "Синхронизация…" } else { "Синхронизировать" },
                                    Some(IC_SYNC),
                                    BK::Primary,
                                    !syncing,
                                ) {
                                    do_sync = true;
                                }
                                if inline_btn(ui, &pal, Id::new("sp-logout"), "Выйти", None, BK::Ghost, true) {
                                    do_logout = true;
                                }
                            } else if !spotify_logging
                                && inline_btn(ui, &pal, Id::new("sp-login"), "Войти через Spotify", None, BK::SpotifyGreen, true)
                            {
                                do_login = true;
                            }
                        });
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Redirect URI:").font(f_rg(12.5)).color(pal.text2));
                            ui.add(
                                Label::new(RichText::new(api::SPOTIFY_REDIRECT).monospace().size(12.0).color(pal.accent2))
                                    .selectable(true),
                            );
                            ui.label(
                                RichText::new("— добавьте его в настройках приложения Spotify (Edit settings → Redirect URIs).")
                                    .font(f_rg(12.5))
                                    .color(pal.text2),
                            );
                        });
                        if spotify_logging {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                if inline_btn(ui, &pal, Id::new("sp-cancel"), "Отмена", None, BK::Ghost, true) {
                                    spotify_cancel = true;
                                }
                                ui.add(
                                    Label::new(
                                        RichText::new("Ожидаем подтверждение в браузере… Разрешите доступ — окно закроется само.")
                                            .font(f_rg(12.5))
                                            .color(pal.text2),
                                    )
                                    .wrap(),
                                );
                            });
                        }
                        if spotify_no_premium {
                            ui.add_space(2.0);
                            ui.add(
                                Label::new(
                                    RichText::new("Аккаунт без Spotify Premium: Spotify API может отвечать 403, и импорт не сработает. Это ограничение самого Spotify для личных приложений.")
                                        .font(f_rg(12.5))
                                        .color(hex_amber()),
                                )
                                .wrap(),
                            );
                        }
                    }
                }
                if let Some(msg) = &last_msg {
                    ui.add_space(2.0);
                    ui.add(Label::new(RichText::new(msg).font(f_rg(12.5)).color(hex_red())).wrap());
                }
            });

        if do_sync {
            self.start_sync(id);
        }
        if do_vk_open {
            let _ = webbrowser::open(api::VK_AUTH_URL);
        }
        if do_vk_connect {
            let token = api::parse_vk_token(&self.vk_input);
            if token.is_empty() {
                self.toast("Вставьте ссылку после входа или токен VK.");
            } else {
                self.store.providers.vk.token = token;
                self.vk_input.clear();
                self.store.save();
                self.toast("VK Музыка подключена");
                self.start_sync("vk");
            }
        }
        if do_login {
            if id == "yandex" {
                self.start_yandex_login();
            } else {
                self.start_spotify_login();
            }
        }
        if yandex_reopen {
            if let Some(y) = &self.yandex_login {
                let _ = webbrowser::open(&y.url);
            }
        }
        if yandex_cancel {
            self.yandex_stop.store(true, Ordering::Relaxed);
            self.yandex_login = None;
            self.toast("Вход через Яндекс отменён.");
        }
        if spotify_cancel {
            self.spotify_stop.store(true, Ordering::Relaxed);
            self.spotify_logging = false;
            self.toast("Вход через Spotify отменён.");
        }
        if do_logout {
            self.logout(id);
        }
    }

    fn logout(&mut self, id: &'static str) {
        match id {
            "yandex" => {
                self.store.providers.yandex = YandexCfg::default();
                self.store.providers.yandex_lib = ProviderLib::default();
                self.yandex_stop.store(true, Ordering::Relaxed);
                self.yandex_login = None;
            }
            "vk" => {
                self.store.providers.vk = VkCfg::default();
                self.store.providers.vk_lib = ProviderLib::default();
            }
            _ => {
                let keep_id = self.store.providers.spotify.client_id.clone();
                self.store.providers.spotify = SpotifyCfg { client_id: keep_id, ..Default::default() };
                self.store.providers.spotify_lib = ProviderLib::default();
                self.spotify_stop.store(true, Ordering::Relaxed);
                self.spotify_logging = false;
            }
        }
        self.last_sync_msg.remove(id);
        self.store.save();
        self.toast(format!("{} отключён. Данные аккаунта удалены с устройства.", prov_name(id)));
    }

    fn view_versions(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let info = self.update.info.clone();
        page_head(
            ui,
            &pal,
            "Что нового",
            "История версий Tishora",
            &format!("Версия {}: коротко о том, что изменилось в Tishora", APP_VERSION),
        );
        if let Some(info) = &info {
            let mut open_dialog = false;
            Frame::new()
                .fill(mix(pal.surface, pal.accent, 0.10))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(16))
                .stroke(Stroke::new(1.0, alpha(pal.accent, 0.40)))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(format!("Доступна версия {}", info.version)).font(f_sb(15.0)).color(pal.text));
                            ui.label(
                                RichText::new("Нажмите «Обновить» — Tishora скачает, проверит и установит новую версию сама.")
                                    .font(f_rg(12.5))
                                    .color(pal.text2),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let label = format!("Обновить до {}", info.version);
                            let bw = 15.0 + 7.0 + text_w(ui, &label, f_sb(13.0)) + 38.0;
                            let (r, _) = ui.allocate_exact_size(vec2(bw, 38.0), Sense::hover());
                            if paint_btn(ui, &pal, Id::new("ver-update"), r, &label, Some(IC_DOWNLOAD), BK::Primary, true, 13.0, 9).clicked() {
                                open_dialog = true;
                            }
                        });
                    });
                });
            if open_dialog {
                self.update_dialog = true;
            }
            ui.add_space(16.0);
        }
        for rel in CHANGELOG {
            let current = rel.version == APP_VERSION;
            Frame::new()
                .fill(pal.surface)
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::same(18))
                .stroke(Stroke::new(1.0, if current { alpha(pal.accent, 0.40) } else { pal.border }))
                .shadow(glass_shadow(&pal))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let w = ui.available_width();
                    ui.spacing_mut().item_spacing = vec2(8.0, 5.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(rel.version).font(f_bold(18.0)).color(pal.text));
                        if current {
                            inline_pill(ui, &pal, "Сейчас", true, Some(IC_CHECK));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(rel.date).font(f_rg(12.5)).color(text3(&pal)));
                        });
                    });
                    ui.label(RichText::new(rel.title).font(f_sb(15.5)).color(mix(pal.accent, pal.text, 0.45)));
                    let sum_h = measure_h(ui, rel.summary, f_rg(13.0), w);
                    let (sr, _) = ui.allocate_exact_size(vec2(w, sum_h), Sense::hover());
                    paragraph(ui, sr.min, w, rel.summary, f_rg(13.0), pal.text2);
                    ui.add_space(3.0);
                    for ch in rel.changes {
                        let ch_h = measure_h(ui, ch, f_rg(13.0), (w - 20.0).max(120.0));
                        let (cr, _) = ui.allocate_exact_size(vec2(w, ch_h), Sense::hover());
                        ui.painter().circle_filled(pos2(cr.left() + 5.0, cr.top() + 9.0), 2.5, pal.accent);
                        paragraph(ui, pos2(cr.left() + 18.0, cr.top()), w - 18.0, ch, f_rg(13.0), pal.text2);
                        ui.add_space(2.0);
                    }
                });
            ui.add_space(14.0);
        }
    }

    fn view_settings(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        page_head(
            ui,
            &pal,
            "Настройки",
            "Оформление и данные",
            "Восемь тем, Liquid Glass и данные приложения — всё хранится локально",
        );
        section_head(ui, &pal, "Оформление", Some("Выберите тему и степень прозрачности интерфейса"), None);
        let card_w = ((ui.available_width() - 36.0) / 4.0).max(128.0);
        for chunk in THEMES.chunks(4) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for (id, name) in chunk {
                    let tp = theme::palette(id);
                    let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 104.0), Sense::click());
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let selected = self.store.state.theme == *id;
                    let p = ui.painter().clone();
                    let border_col = if selected { pal.accent } else if resp.hovered() { tp.border_strong } else { tp.border };
                    p.rect(
                        rect,
                        CornerRadius::same(12),
                        tp.bg,
                        Stroke::new(if selected { 2.0 } else { 1.0 }, border_col),
                        StrokeKind::Inside,
                    );
                    let prev = Rect::from_min_size(pos2(rect.left() + 12.0, rect.top() + 12.0), vec2(rect.width() - 24.0, 40.0));
                    p.rect(prev, CornerRadius::same(8), tp.bg2, Stroke::new(1.0, tp.border), StrokeKind::Inside);
                    p.circle_filled(pos2(prev.left() + 17.0, prev.center().y), 7.0, tp.accent);
                    p.circle_filled(pos2(prev.left() + 35.0, prev.center().y), 7.0, tp.accent2);
                    p.rect_filled(
                        Rect::from_min_size(pos2(prev.left() + 52.0, prev.center().y - 5.0), vec2((prev.width() - 68.0).max(16.0), 10.0)),
                        CornerRadius::same(5),
                        tp.surface2,
                    );
                    p.text(pos2(rect.left() + 14.0, rect.bottom() - 22.0), Align2::LEFT_CENTER, *name, f_sb(13.5), tp.text);
                    p.text(
                        pos2(rect.right() - 14.0, rect.bottom() - 22.0),
                        Align2::RIGHT_CENTER,
                        if tp.dark { "Тёмная" } else { "Светлая" },
                        f_rg(11.0),
                        if tp.dark { alpha(tp.text, 0.45) } else { tp.text2 },
                    );
                    if selected {
                        let c = pos2(rect.left() + rect.width() - 21.0, rect.top() + 21.0);
                        p.circle_filled(c, 9.5, pal.accent);
                        icon(&p, c, 10.5, IC_CHECK, pal.on_accent);
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() && !selected {
                        self.store.state.theme = id.to_string();
                        self.store.save();
                    }
                }
            });
            ui.add_space(12.0);
        }
        ui.add_space(10.0);

        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, pal.border))
            .shadow(glass_shadow(&pal))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
                ui.label(RichText::new("Стиль интерфейса").font(f_sb(16.0)).color(pal.text));
                ui.label(
                    RichText::new("Обычная тема остаётся непрозрачной. Liquid Glass добавляет лёгкую прозрачность и цветной акцент.")
                        .font(f_rg(12.5))
                        .color(pal.text2),
                );
                ui.horizontal_wrapped(|ui| {
                    if ui.selectable_label(!self.store.state.liquid_glass, "Обычная · непрозрачная").clicked()
                        && self.store.state.liquid_glass
                    {
                        self.store.state.liquid_glass = false;
                        self.store.save();
                    }
                    if ui.selectable_label(self.store.state.liquid_glass, "Liquid Glass").clicked()
                        && !self.store.state.liquid_glass
                    {
                        self.store.state.liquid_glass = true;
                        self.store.save();
                    }
                });
                let dark_changed = ui.checkbox(
                    &mut self.store.state.dark_mode,
                    RichText::new("Тёмная тема").font(f_rg(12.5)).color(pal.text),
                );
                if dark_changed.changed() {
                    self.store.save();
                }
                if self.store.state.liquid_glass {
                    ui.add_space(2.0);
                    ui.label(RichText::new("Цвет стекла").font(f_sb(13.0)).color(pal.text));
                    ui.horizontal_wrapped(|ui| {
                        for (index, (name, value)) in theme::GLASS_SWATCHES.iter().enumerate() {
                            let (rect, response) = ui.allocate_exact_size(vec2(126.0, 36.0), Sense::click());
                            if !ui.is_rect_visible(rect) {
                                continue;
                            }
                            let selected = self.store.state.glass_color as usize == index;
                            let color = theme::hex(*value);
                            let painter = ui.painter();
                            painter.rect_filled(rect, CornerRadius::same(10), mix(pal.surface2, color, 0.20));
                            painter.rect(
                                rect,
                                CornerRadius::same(10),
                                Color32::TRANSPARENT,
                                Stroke::new(
                                    if selected { 2.0 } else { 1.0 },
                                    if selected { color } else { alpha(pal.border_strong, 0.75) },
                                ),
                                StrokeKind::Inside,
                            );
                            painter.circle_filled(pos2(rect.left() + 16.0, rect.center().y), 6.0, color);
                            painter.text(
                                pos2(rect.left() + 29.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                *name,
                                f_sb(12.0),
                                pal.text,
                            );
                            if response.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if response.clicked() && !selected {
                                self.store.state.glass_color = index as u8;
                                self.store.save();
                            }
                        }
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(126.0, 36.0), Sense::click());
                        if ui.is_rect_visible(rect) {
                            let selected = self.store.state.glass_color >= 10;
                            let color = theme::palette(&self.store.state.theme).accent;
                            let painter = ui.painter();
                            painter.rect_filled(rect, CornerRadius::same(10), pal.surface2);
                            painter.rect(
                                rect,
                                CornerRadius::same(10),
                                Color32::TRANSPARENT,
                                Stroke::new(
                                    if selected { 2.0 } else { 1.0 },
                                    if selected { color } else { alpha(pal.border_strong, 0.75) },
                                ),
                                StrokeKind::Inside,
                            );
                            painter.circle_filled(
                                pos2(rect.left() + 16.0, rect.center().y),
                                6.0,
                                color,
                            );
                            painter.text(
                                pos2(rect.left() + 29.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                "Стандарт",
                                f_sb(12.0),
                                pal.text,
                            );
                            if response.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if response.clicked() && !selected {
                                self.store.state.glass_color = 10;
                                self.store.save();
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Матовость")
                                .font(f_sb(12.0))
                                .color(pal.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{}%", self.store.state.glass_matte))
                                    .font(f_sb(12.0))
                                    .color(pal.accent),
                            );
                        });
                    });
                    let old_matte = self.store.state.glass_matte;
                    let matte_frac = old_matte as f32 / 100.0;
                    let slider_rect = ui.allocate_space(vec2(ui.available_width(), 22.0)).1;
                    let (response, new_frac) = draw_slider(
                        ui,
                        &pal,
                        Id::new("glass-matte-slider"),
                        slider_rect,
                        matte_frac,
                        true,
                    );
                    if response.dragged() || response.drag_stopped() || response.clicked() {
                        self.store.state.glass_matte = (new_frac * 100.0).round() as u8;
                    }
                    if old_matte != self.store.state.glass_matte {
                        self.store.save();
                    }
                    ui.label(
                        RichText::new("0% — прозрачнее; 100% — плотнее и меньше показывает цвета за окном.")
                            .font(f_rg(11.5))
                            .color(pal.text2),
                    );
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Сила размытия")
                                .font(f_sb(12.0))
                                .color(pal.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{}%", self.store.state.glass_blur))
                                    .font(f_sb(12.0))
                                    .color(pal.accent),
                            );
                        });
                    });
                    let old_blur = self.store.state.glass_blur;
                    let blur_frac = old_blur as f32 / 100.0;
                    let slider_rect = ui.allocate_space(vec2(ui.available_width(), 22.0)).1;
                    let (response, new_frac) = draw_slider(
                        ui,
                        &pal,
                        Id::new("glass-blur-slider"),
                        slider_rect,
                        blur_frac,
                        true,
                    );
                    if response.dragged() || response.drag_stopped() || response.clicked() {
                        self.store.state.glass_blur = (new_frac * 100.0).round() as u8;
                    }
                    if old_blur != self.store.state.glass_blur {
                        self.store.save();
                    }
                    ui.label(
                        RichText::new("Настройка меняет заметность Acrylic-эффекта. Радиус размытия задаёт Windows и отдельно не регулируется.")
                            .font(f_rg(11.5))
                            .color(pal.text2),
                    );
                }
            });
        ui.add_space(14.0);

        // Discord Rich Presence
        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, pal.border))
            .shadow(glass_shadow(&pal))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
                ui.label(RichText::new("Discord Rich Presence").font(f_sb(16.0)).color(pal.text));
                ui.add(
                    Label::new(
                        RichText::new("Показывать текущий трек, исполнителя и прогресс в статусе Discord. По умолчанию используется приложение Tishora Media; можно указать Application ID своего приложения из Discord Developer Portal.")
                            .font(f_rg(12.5))
                            .color(pal.text2),
                    )
                    .wrap(),
                );
                let enabled_changed = ui.checkbox(
                    &mut self.store.state.discord_rpc,
                    RichText::new("Включить Discord Rich Presence").font(f_rg(12.5)).color(pal.text),
                );
                if enabled_changed.changed() {
                    self.store.save();
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Application ID").font(f_sb(12.5)).color(pal.text));
                    let id_resp = input_field(
                        ui,
                        &pal,
                        &mut self.store.state.discord_client_id,
                        "По умолчанию: 1585588773876539434",
                        270.0,
                        false,
                    );
                    if id_resp.changed() {
                        self.store.save();
                    }
                    if inline_btn(
                        ui,
                        &pal,
                        Id::new("set-discord-portal"),
                        "Developer Portal",
                        Some(IC_EXTERNAL),
                        BK::Ghost,
                        true,
                    ) {
                        let _ = webbrowser::open("https://discord.com/developers/applications");
                    }
                });
                let status = self.discord.status();
                let status_color = if status.is_connected() {
                    pal.accent
                } else if status.is_problem() {
                    Color32::from_rgb(0xe6, 0x9a, 0x4c)
                } else {
                    pal.text2
                };
                ui.label(
                    RichText::new(format!("Статус: {}", status.text_ru()))
                        .font(f_sb(12.0))
                        .color(status_color),
                );
                if self.store.state.discord_rpc {
                    ui.ctx().request_repaint_after(Duration::from_millis(700));
                }
            });
        ui.add_space(14.0);

        // Обновления
        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, pal.border))
            .shadow(glass_shadow(&pal))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                ui.label(RichText::new("Обновления").font(f_sb(16.0)).color(pal.text));
                ui.add(
                    Label::new(
                        RichText::new(format!("Установлена версия {} (Rust, без WebView-движка).", APP_VERSION))
                            .font(f_rg(12.5))
                            .color(pal.text2),
                    )
                    .wrap(),
                );
                let status = if self.update.checking {
                    "Проверяем обновления…".to_string()
                } else if let Some(info) = &self.update.info {
                    format!("Доступна версия {}.", info.version)
                } else if let Some(err) = self.update.error.clone() {
                    err
                } else if self.update.last_checked.is_some() {
                    format!("У вас последняя версия — {}.", APP_VERSION)
                } else {
                    "Проверка обновлений ещё не выполнялась.".to_string()
                };
                ui.label(RichText::new(status).font(f_rg(13.5)).color(pal.text));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let busy = self.update.checking;
                    if inline_btn(
                        ui,
                        &pal,
                        Id::new("set-check-upd"),
                        if busy { "Проверка…" } else { "Проверить обновления" },
                        Some(IC_SYNC),
                        BK::Primary,
                        !busy,
                    ) {
                        self.check_update_async(true);
                    }
                    if let Some(info) = self.update.info.clone() {
                        if inline_btn(
                            ui,
                            &pal,
                            Id::new("set-upd-open"),
                            &format!("Обновить до {}", info.version),
                            Some(IC_DOWNLOAD),
                            BK::Glass,
                            true,
                        ) {
                            self.update_dialog = true;
                        }
                    }
                });
            });
        ui.add_space(14.0);

        // Данные
        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, pal.border))
            .shadow(glass_shadow(&pal))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                ui.label(RichText::new("Данные").font(f_sb(16.0)).color(pal.text));
                ui.add(
                    Label::new(
                        RichText::new("Настройки, входы и библиотека хранятся локально в tishora.json. При первом запуске данные переносятся из прошлой версии автоматически, а локальные аудиофайлы снова добавляются на странице «Локальные файлы» — они никуда не загружаются.")
                            .font(f_rg(12.5))
                            .color(pal.text2),
                    )
                    .wrap(),
                );
                ui.add(Label::new(RichText::new(data_dir_display()).monospace().size(12.0).color(pal.accent2)).selectable(true));
                ui.add_space(4.0);
                if inline_btn(ui, &pal, Id::new("set-open-data"), "Открыть папку с данными", Some(IC_FOLDER), BK::Glass, true) {
                    let _ = std::process::Command::new("explorer").arg(data_dir_display()).spawn();
                }
            });
        ui.add_space(14.0);

        // О приложении
        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, pal.border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                ui.label(RichText::new("О приложении").font(f_sb(16.0)).color(pal.text));
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "Tishora {} — нативный музыкальный плеер для Windows (Rust, egui) и Android (Kotlin, Jetpack Compose). Яндекс Музыка, VK Музыка, Spotify и локальные файлы. Лицензия MIT.",
                            APP_VERSION
                        ))
                        .font(f_rg(12.5))
                        .color(pal.text2),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if inline_btn(ui, &pal, Id::new("set-github"), "GitHub", Some(IC_EXTERNAL), BK::Ghost, true) {
                        let _ = webbrowser::open("https://github.com/qpepmep/Tishora");
                    }
                    if inline_btn(ui, &pal, Id::new("set-releases"), "Выпуски", Some(IC_DOWNLOAD), BK::Ghost, true) {
                        let _ = webbrowser::open(UPDATE_RELEASES_URL);
                    }
                    if inline_btn(ui, &pal, Id::new("set-site"), "Сайт", Some(IC_EXTERNAL), BK::Ghost, true) {
                        let _ = webbrowser::open(SITE_URL);
                    }
                });
            });
    }
}

// ------------------------------------------------------------------ экран «Сейчас играет»

impl TishoraApp {
    fn close_now_playing(&mut self, ctx: &egui::Context) {
        self.now_playing = false;
        self.queue_open = false;
        if ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)) {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        }
    }

    fn now_playing_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let p = ui.painter().clone();
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let w = full.width();
        let h = full.height();
        let track = self.now_track();
        let mut close = false;
        let mut go_settings = false;
        let mut open_ext: Option<String> = None;

        // ---------------- верхняя строка: свернуть, плашка, палитра, полный экран
        let top_cy = full.top() + 22.0 + 17.0;
        let collapse_r = Rect::from_min_size(pos2(full.left() + 36.0, top_cy - 17.0), vec2(34.0, 34.0));
        if icon_button(ui, Id::new("np-collapse"), collapse_r, IC_CHEV_D, 16.0, &pal, false, true).clicked() {
            close = true;
        }
        let pill_font = f_sb(12.5);
        let pill_text = "Сейчас играет";
        let pw = 14.0 + 6.0 + 7.0 + text_w(ui, pill_text, pill_font.clone()) + 14.0;
        let pill_r = Rect::from_center_size(pos2(full.center().x, top_cy), vec2(pw, 28.0));
        rrect(&p, pill_r, 8, pal.surface, pal.border);
        p.circle_filled(pos2(pill_r.left() + 17.0, top_cy), 3.0, pal.accent);
        p.text(
            pos2(pill_r.left() + 17.0 + 3.0 + 7.0, top_cy),
            Align2::LEFT_CENTER,
            pill_text,
            pill_font,
            pal.text2,
        );

        let fs_r = Rect::from_min_size(pos2(full.right() - 36.0 - 34.0, top_cy - 17.0), vec2(34.0, 34.0));
        let is_fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        if icon_button(ui, Id::new("np-full"), fs_r, IC_FULLSCREEN, 15.5, &pal, is_fs, true).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!is_fs));
        }
        let pal_r = Rect::from_min_size(pos2(fs_r.left() - 6.0 - 34.0, top_cy - 17.0), vec2(34.0, 34.0));
        if icon_button(ui, Id::new("np-palette"), pal_r, IC_PALETTE, 16.0, &pal, false, true).clicked() {
            go_settings = true;
        }

        // ---------------- геометрия основной области
        let area_top = full.top() + 22.0 + 34.0 + 16.0;
        let area_bot = full.bottom() - 24.0;
        let area_h = (area_bot - area_top).max(200.0);
        let block_w = (w - 72.0).clamp(360.0, 1240.0);
        let bx0 = full.left() + (w - block_w) * 0.5;
        let gap = (block_w * 0.05).clamp(28.0, 76.0);
        let col0_w = (block_w - gap) * 0.45;
        let col1_w = block_w - gap - col0_w;
        let col1_x = bx0 + col0_w + gap;

        // ---------------- левая колонка: обложка и плашки
        let art_sz = (area_h * 0.49).clamp(210.0, 396.0).min(col0_w - 16.0);
        let left_total_h = art_sz + 14.0 + 24.0;
        let left_top = area_top + ((area_h - left_total_h) * 0.5).max(0.0);
        let art_x = bx0 + (col0_w - art_sz) * 0.5;
        let art_r = Rect::from_min_size(pos2(art_x, left_top), vec2(art_sz, art_sz));
        let (cov_url, tint, label, album, prov) = match &track {
            Some(t) => (
                t.cover.clone(),
                prov_tint(&t.provider),
                first_letter(&t.title),
                t.album.trim().to_string(),
                t.provider.clone(),
            ),
            None => (String::new(), Color32::TRANSPARENT, "@logo".to_string(), String::new(), String::new()),
        };
        self.draw_cover(&p, art_r, 14, &cov_url, tint, &label, pal.bg);
        // плашки под обложкой
        let chip_y = left_top + art_sz + 14.0;
        let chip_font = f_sb(11.5);
        let prov_disp = if prov.is_empty() { "Tishora".to_string() } else { prov_name(&prov).to_string() };
        let pw2 = text_w(ui, &prov_disp, f_rg(11.5));
        let album_disp = if album.is_empty() { "Сингл".to_string() } else { album.clone() };
        let album_fit_w = (col0_w - 30.0 - pw2).clamp(60.0, 260.0);
        let album_text = ellipsize(ui, &album_disp, &chip_font, album_fit_w);
        let aw = text_w(ui, &album_text, chip_font.clone()) + 18.0;
        let total_chips = aw + 12.0 + pw2;
        let mut chx = bx0 + (col0_w - total_chips) * 0.5;
        let ar = Rect::from_min_size(pos2(chx, chip_y), vec2(aw, 24.0));
        rrect(&p, ar, 6, pal.surface, pal.border);
        p.text(ar.center(), Align2::CENTER_CENTER, &album_text, chip_font, pal.text2);
        chx += aw + 12.0;
        p.text(pos2(chx, chip_y + 12.0), Align2::LEFT_CENTER, &prov_disp, f_rg(11.5), text3(&pal));

        // ---------------- правая колонка
        let t_title = track
            .as_ref()
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "Ничего не играет".to_string());
        let t_artist = track
            .as_ref()
            .map(|t| t.artist.clone())
            .unwrap_or_else(|| "Включите трек из библиотеки".to_string());
        let eyebrow = match &track {
            Some(t) => prov_name(&t.provider).to_string(),
            None => "Tishora".to_string(),
        };
        let title_fs = (h * 0.060).clamp(28.0, 46.0);
        let title_font = f_bold(title_fs);
        let title_galley = p.layout(t_title.clone(), title_font, pal.text, col1_w);
        let title_h = title_galley.size().y;

        let info: Option<(&str, String, Option<String>)> = match &track {
            Some(t) => {
                if let Some(url) = t.external_url.clone().filter(|s| !s.trim().is_empty()) {
                    Some((IC_EXTERNAL, "Открыть в сервисе-источнике".to_string(), Some(url)))
                } else if !t.album.trim().is_empty() {
                    Some((IC_ALBUM, t.album.trim().to_string(), None))
                } else if t.provider == "local" || t.provider.is_empty() {
                    Some((IC_NOTE, "Локальный файл".to_string(), None))
                } else {
                    None
                }
            }
            None => None,
        };
        let info_h = if info.is_some() { 20.0 } else { 0.0 };
        let right_h = 18.0 + 8.0 + title_h + 6.0 + 30.0 + 10.0 + info_h + 28.0 + 44.0 + 14.0 + 56.0 + 22.0 + 38.0;
        let mut ry = area_top + ((area_h - right_h) * 0.5).max(0.0);

        // надзаголовок
        let eyebrow_fit = ellipsize(ui, &eyebrow, &f_sb(12.5), col1_w);
        p.text(pos2(col1_x, ry + 9.0), Align2::LEFT_CENTER, eyebrow_fit, f_sb(12.5), pal.text2);
        ry += 18.0 + 8.0;
        p.galley(pos2(col1_x, ry), title_galley, pal.text);
        ry += title_h + 6.0;

        // исполнитель и сердечко
        let artist_font = f_rg((title_fs * 0.36).clamp(14.0, 16.5));
        let artist_max = (col1_w - 46.0).max(60.0);
        let artist_fit = ellipsize(ui, &t_artist, &artist_font, artist_max);
        p.text(pos2(col1_x, ry + 15.0), Align2::LEFT_CENTER, &artist_fit, artist_font.clone(), pal.text2);
        if let Some(t) = &track {
            let aw2 = text_w(ui, &artist_fit, artist_font);
            let hr = Rect::from_center_size(pos2(col1_x + aw2 + 8.0 + 15.0, ry + 15.0), vec2(30.0, 30.0));
            let hresp = ui.interact(hr, Id::new("np-like"), Sense::click());
            let liked = self.store.is_liked(&t.id);
            if hresp.hovered() {
                p.rect_filled(hr, CornerRadius::same(8), pal.surface2);
            }
            icon(
                &p,
                hr.center(),
                17.0,
                if liked { IC_HEART } else { IC_HEART_O },
                if liked {
                    heart_col()
                } else if hresp.hovered() {
                    pal.text
                } else {
                    pal.text2
                },
            );
            if hresp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if hresp.clicked() {
                self.toggle_like(&t.id);
            }
        }
        ry += 30.0 + 10.0;

        // строка с альбомом или ссылкой на сервис
        if let Some((glyph, text, url)) = &info {
            let ir = Rect::from_min_size(pos2(col1_x, ry), vec2(col1_w.min(540.0), 20.0));
            let link = url.is_some();
            let resp = ui.interact(ir, Id::new("np-info"), if link { Sense::click() } else { Sense::hover() });
            let col = if link && resp.hovered() { pal.text } else { text3(&pal) };
            icon(&p, pos2(ir.left() + 8.0, ir.center().y), 13.5, glyph, col);
            let tf = f_rg(13.0);
            let fit = ellipsize(ui, text, &tf, (ir.width() - 26.0).max(40.0));
            p.text(pos2(ir.left() + 24.0, ir.center().y), Align2::LEFT_CENTER, fit, tf, col);
            if link {
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    open_ext = url.clone();
                }
            }
        }
        ry += info_h + 28.0;

        // прогресс
        let dur = if self.play.duration > 0.0 {
            self.play.duration
        } else {
            track.as_ref().map(|t| t.duration).unwrap_or(0.0)
        };
        let frac = if dur > 0.0 { (self.play.pos / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        let bar_r = Rect::from_min_size(pos2(col1_x, ry), vec2(col1_w, 24.0));
        let presp = ui.interact(bar_r, Id::new("np-seek"), Sense::click_and_drag());
        let bcy = bar_r.center().y;
        let track_bar = Rect::from_min_max(pos2(bar_r.left(), bcy - 2.0), pos2(bar_r.right(), bcy + 2.0));
        p.rect_filled(track_bar, CornerRadius::same(2), track_col(&pal));
        let active = presp.clicked() || presp.dragged() || presp.drag_stopped();
        let nf = if active {
            ctx.input(|i| i.pointer.interact_pos())
                .map(|m| ((m.x - bar_r.left()) / bar_r.width()).clamp(0.0, 1.0))
                .unwrap_or(frac)
        } else {
            frac
        };
        if nf > 0.001 {
            let fr = Rect::from_min_max(track_bar.min, pos2(bar_r.left() + bar_r.width() * nf, track_bar.bottom()));
            p.rect_filled(fr, CornerRadius::same(2), pal.accent);
        }
        if presp.hovered() || presp.dragged() {
            p.circle_filled(pos2(bar_r.left() + bar_r.width() * nf, bcy), 5.5, pal.text);
        }
        if (presp.drag_stopped() || presp.clicked()) && dur > 0.0 {
            self.audio.send(AudioCmd::Seek(nf as f64 * dur));
        }
        let shown_pos = if presp.dragged() && dur > 0.0 { nf as f64 * dur } else { self.play.pos };
        p.text(pos2(col1_x, ry + 38.0), Align2::LEFT_CENTER, fmt_time(shown_pos), f_sb(11.5), text3(&pal));
        p.text(pos2(col1_x + col1_w, ry + 38.0), Align2::RIGHT_CENTER, fmt_time(dur), f_sb(11.5), text3(&pal));
        ry += 44.0 + 14.0;

        // управление
        let ccy = ry + 28.0;
        let mut cx = col1_x;
        let shuffle_on = self.store.state.shuffle;
        let repeat_on = self.store.state.repeat != "off";
        if icon_button(
            ui,
            Id::new("np-shuffle"),
            Rect::from_center_size(pos2(cx + 20.0, ccy), vec2(40.0, 40.0)),
            IC_SHUFFLE,
            18.0,
            &pal,
            shuffle_on,
            true,
        )
        .clicked()
        {
            self.store.state.shuffle = !self.store.state.shuffle;
            self.store.save();
        }
        cx += 46.0;
        if transport_button(ui, &pal, Id::new("np-prev"), pos2(cx + 23.0, ccy), 21.0, TKind::Prev, false, false, 0.0, self.pulse_prev).clicked() {
            self.pulse_prev = Some(Instant::now());
            self.prev_track();
        }
        cx += 48.0;
        let np_playing = self.play.state == PlayState::Playing;
        let np_loading = self.pending_play.is_some() || self.play.state == PlayState::Loading;
        if transport_button(ui, &pal, Id::new("np-play"), pos2(cx + 31.0, ccy), 29.0, TKind::Play, np_playing, np_loading, frac, self.pulse_play).clicked() {
            self.pulse_play = Some(Instant::now());
            self.toggle_play();
        }
        cx += 62.0;
        if transport_button(ui, &pal, Id::new("np-next"), pos2(cx + 23.0, ccy), 21.0, TKind::Next, false, false, 0.0, self.pulse_next).clicked() {
            self.pulse_next = Some(Instant::now());
            self.next_track(false);
        }
        cx += 48.0;
        let rep_r = Rect::from_center_size(pos2(cx + 20.0, ccy), vec2(40.0, 40.0));
        if icon_button(ui, Id::new("np-repeat"), rep_r, IC_REPEAT, 18.0, &pal, repeat_on, true).clicked() {
            self.store.state.repeat = match self.store.state.repeat.as_str() {
                "off" => "all".into(),
                "all" => "one".into(),
                _ => "off".into(),
            };
            self.store.save();
        }
        if self.store.state.repeat == "one" {
            let bc = pos2(rep_r.right() - 8.0, rep_r.top() + 8.0);
            p.circle_filled(bc, 6.5, pal.accent);
            p.text(bc, Align2::CENTER_CENTER, "1", f_bold(8.5), pal.on_accent);
        }
        ry += 56.0 + 22.0;

        // громкость и быстрые кнопки
        let bcy2 = ry + 19.0;
        let muted = self.store.state.muted || self.store.state.volume <= 0.001;
        if icon_button(
            ui,
            Id::new("np-mute"),
            Rect::from_center_size(pos2(col1_x + 17.0, bcy2), vec2(34.0, 34.0)),
            if muted { IC_MUTE } else { IC_VOLUME },
            16.5,
            &pal,
            false,
            true,
        )
        .clicked()
        {
            self.store.state.muted = !self.store.state.muted;
            let v = if self.store.state.muted { 0.0 } else { self.store.state.volume };
            self.audio.send(AudioCmd::SetVolume(v));
            self.store.save();
        }
        let vol_w = if col1_w < 540.0 { 96.0 } else { 150.0 };
        let vol_r = Rect::from_min_size(pos2(col1_x + 44.0, bcy2 - 14.0), vec2(vol_w, 28.0));
        let (vresp, nvf) = draw_slider(
            ui,
            &pal,
            Id::new("np-vol"),
            vol_r,
            if self.store.state.muted { 0.0 } else { self.store.state.volume },
            true,
        );
        if vresp.dragged() || vresp.clicked() {
            self.store.state.volume = nvf;
            self.store.state.muted = false;
            self.audio.send(AudioCmd::SetVolume(nvf));
        }
        if vresp.drag_stopped() || vresp.clicked() {
            self.store.save();
        }

        let has_ext = track
            .as_ref()
            .and_then(|t| t.external_url.as_ref())
            .map(|u| !u.trim().is_empty())
            .unwrap_or(false);
        let mut specs: Vec<(&str, &str, &str, bool)> = vec![
            ("queue", IC_QUEUE, "Очередь", self.queue_open),
            ("settings", IC_PALETTE, "Настройки", false),
        ];
        if has_ext {
            specs.push(("ext", IC_EXTERNAL, "В сервисе", false));
        }
        let mut qx = col1_x + col1_w;
        for (tag, glyph, label, is_active) in specs.iter().rev() {
            let bf = f_sb(11.5);
            let bw = 10.0 + 14.0 + 6.0 + text_w(ui, label, bf.clone()) + 10.0;
            qx -= bw;
            let r = Rect::from_min_size(pos2(qx, bcy2 - 15.0), vec2(bw, 30.0));
            let resp = ui.interact(r, Id::new(("np-quick", *tag)), Sense::click());
            let hov = resp.hovered();
            let (fill, stroke, col) = if *is_active {
                (alpha(pal.accent, 0.14), alpha(pal.accent, 0.40), mix(pal.accent, pal.text, 0.25))
            } else if hov {
                (pal.surface2, pal.border_strong, pal.text)
            } else {
                (pal.surface, pal.border, pal.text2)
            };
            rrect(&p, r, 7, fill, stroke);
            icon(&p, pos2(r.left() + 17.0, r.center().y), 13.0, glyph, col);
            p.text(pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, *label, bf, col);
            if hov {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                match *tag {
                    "queue" => self.queue_open = !self.queue_open,
                    "settings" => go_settings = true,
                    _ => {
                        open_ext = track.as_ref().and_then(|t| t.external_url.clone());
                    }
                }
            }
            qx -= 6.0;
        }

        // ---------------- панель очереди поверх правой колонки
        if self.queue_open {
            let qr = Rect::from_min_size(pos2(col1_x, area_top), vec2(col1_w, area_h));
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(qr)
                    .layout(Layout::top_down(Align::Min)),
            );
            child.set_clip_rect(qr.intersect(ui.clip_rect()));
            let qp = child.painter().clone();
            qp.rect(qr, CornerRadius::same(14), pal.surface, Stroke::new(1.0, pal.border), StrokeKind::Inside);
            let mut inner = child.new_child(
                egui::UiBuilder::new()
                    .max_rect(qr.shrink2(vec2(16.0, 14.0)))
                    .layout(Layout::top_down(Align::Min)),
            );
            inner.spacing_mut().item_spacing = vec2(0.0, 0.0);
            inner.set_width(qr.width() - 32.0);
            let w_in = qr.width() - 32.0;
            let (hrect, _) = inner.allocate_exact_size(vec2(w_in, 34.0), Sense::hover());
            let ip = inner.painter().clone();
            icon(&ip, pos2(hrect.left() + 8.0, hrect.center().y), 16.0, IC_QUEUE, text3(&pal));
            ip.text(pos2(hrect.left() + 24.0, hrect.center().y), Align2::LEFT_CENTER, "Очередь", f_bold(20.0), pal.text);
            let back_label = "К плееру";
            let bf = f_sb(12.0);
            let bw = 12.0 + 6.0 + text_w(&inner, back_label, bf.clone()) + 12.0;
            let br = Rect::from_min_size(pos2(hrect.right() - bw, hrect.center().y - 15.0), vec2(bw, 30.0));
            if paint_btn(&mut inner, &pal, Id::new("np-q-back"), br, back_label, Some(IC_CHEV_R), BK::Ghost, true, 12.0, 8).clicked() {
                self.queue_open = false;
            }
            inner.add_space(2.0);
            let qlen = self.queue.len();
            inner.label(
                RichText::new(format!(
                    "{} · нажмите на трек, чтобы включить",
                    tracks_word(qlen)
                ))
                .font(f_rg(12.0))
                .color(text3(&pal)),
            );
            inner.add_space(8.0);
            let queue_ids = self.queue.clone();
            let mut pick: Option<String> = None;
            ScrollArea::vertical()
                .id_salt("np-queue")
                .auto_shrink([false, false])
                .show(&mut inner, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                    ui.set_width(ui.available_width());
                    if queue_ids.is_empty() {
                        ui.add(
                            Label::new(
                                RichText::new("Очередь пуста. Включите любой трек — следующие треки появятся здесь.")
                                    .font(f_rg(13.0))
                                    .color(pal.text2),
                            )
                            .wrap(),
                        );
                        return;
                    }
                    for (qi, qid) in queue_ids.iter().enumerate() {
                        let Some(t) = self.find_track(qid) else { continue };
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
                        if !ui.is_rect_visible(r) {
                            continue;
                        }
                        let rp = ui.painter().clone();
                        let current = self.current_id.as_deref() == Some(t.id.as_str());
                        if current {
                            rp.rect_filled(r, CornerRadius::same(7), alpha(pal.accent, 0.08));
                        } else if resp.hovered() {
                            rp.rect_filled(r, CornerRadius::same(7), pal.surface2);
                        }
                        rp.text(
                            pos2(r.left() + 10.0, r.center().y),
                            Align2::LEFT_CENTER,
                            format!("{}", qi + 1),
                            f_rg(11.5),
                            text3(&pal),
                        );
                        let tx = r.left() + 32.0;
                        let max_w = (r.right() - tx - 54.0).max(40.0);
                        let tf = f_sb(13.0);
                        rp.text(
                            pos2(tx, r.center().y - 8.5),
                            Align2::LEFT_CENTER,
                            ellipsize(ui, &t.title, &tf, max_w),
                            tf,
                            if current { mix(pal.accent, pal.text, 0.15) } else { pal.text },
                        );
                        let af = f_rg(11.5);
                        rp.text(
                            pos2(tx, r.center().y + 9.0),
                            Align2::LEFT_CENTER,
                            ellipsize(ui, &t.artist, &af, max_w),
                            af,
                            pal.text2,
                        );
                        rp.text(
                            pos2(r.right() - 8.0, r.center().y),
                            Align2::RIGHT_CENTER,
                            if t.duration > 0.0 { fmt_time(t.duration) } else { "—:—".to_string() },
                            f_rg(11.5),
                            text3(&pal),
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            pick = Some(t.id.clone());
                        }
                    }
                });
            if let Some(id) = pick {
                self.start_play_id(id);
            }
        }

        // ---------------- действия
        if let Some(url) = open_ext {
            let _ = webbrowser::open(&url);
        }
        if go_settings {
            self.close_now_playing(&ctx);
            self.go(View::Settings);
        } else if close {
            self.close_now_playing(&ctx);
        }
    }
}

impl eframe::App for TishoraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Плавная смена палитры: все тона интерфейса перетекают за ~0.4 с.
        let target = palette_for_state(&self.store.state);
        let target_key = palette_key(&self.store.state);
        if self.theme_target != target_key {
            self.theme_target = target_key;
            self.theme_from = self.pal;
            self.theme_start = Some(Instant::now());
        }
        self.pal = match self.theme_start {
            Some(t) => {
                let k = (t.elapsed().as_secs_f32() / 0.38).clamp(0.0, 1.0);
                if k >= 1.0 {
                    self.theme_start = None;
                    target
                } else {
                    Palette::lerp(&self.theme_from, &target, ease_out_cubic(k))
                }
            }
            None => target,
        };
        self.drain_messages(ctx);
        self.poll_audio();
        self.sync_discord();
        self.apply_style(ctx);
        if self.store.state.liquid_glass {
            glass_backdrop(ctx, &self.pal);
        }

        if !self.startup_done {
            self.startup_done = true;
            for p in PROV_IDS {
                if self.has_service(p) {
                    self.start_sync(p);
                    self.start_wave_fetch(p);
                }
            }
        }
        if Instant::now() >= self.next_update_check {
            self.check_update_async(false);
        }

        // Ctrl+K — фокус в строку поиска
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::K)) {
            self.now_playing = false;
            self.queue_open = false;
            if self.view != View::Search {
                self.go(View::Search);
            }
            ctx.memory_mut(|m| m.request_focus(Id::new("top-search")));
        }
        if self.now_playing && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.close_now_playing(ctx);
        }

        if self.query.trim() != self.last_query {
            self.last_query = self.query.trim().to_string();
            self.search_pending = Some(Instant::now());
            if self.last_query.chars().count() < 2 {
                self.search = SearchUi::default();
            }
        }
        if let Some(t) = self.search_pending {
            if t.elapsed() > Duration::from_millis(450) {
                self.search_pending = None;
                if self.last_query.chars().count() >= 2 {
                    self.start_search(self.last_query.clone());
                }
            }
        }

        if !ctx.wants_keyboard_input() {
            let (space, left, right) = ctx.input(|i| {
                (i.key_pressed(Key::Space), i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight))
            });
            if space {
                self.toggle_play();
            }
            if left && self.current_id.is_some() {
                self.audio.send(AudioCmd::Seek((self.play.pos - 5.0).max(0.0)));
            }
            if right && self.current_id.is_some() {
                self.audio.send(AudioCmd::Seek(self.play.pos + 5.0));
            }
        }
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_millis(4600) {
                self.toast = None;
            }
        }

        self.titlebar(ctx);

        let gate = self.open_playlist.is_none()
            && self.view == View::Home
            && !self.store.has_connected()
            && self.store.local.is_empty();

        if self.now_playing {
            egui::CentralPanel::default()
                .frame(Frame::new().fill(self.pal.bg))
                .show(ctx, |ui| {
                    self.now_playing_ui(ui);
                });
        } else if gate {
            egui::CentralPanel::default()
                .frame(Frame::new().fill(self.pal.bg))
                .show(ctx, |ui| {
                    ScrollArea::vertical()
                        .id_salt("gate-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            self.view_gate(ui);
                            ui.add_space(24.0);
                        });
                });
        } else {
            if self.current_id.is_some() || !self.queue.is_empty() {
                self.player_bar(ctx);
            }
            self.sidebar(ctx);
            let pal = self.pal;
            egui::CentralPanel::default()
                .frame(Frame::new().fill(pal.bg))
                .show(ctx, |ui| {
                    let full = ui.max_rect();
                    let bar = Rect::from_min_size(full.min, vec2(full.width(), TOPBAR_H));
                    self.topbar(ui, bar);
                    let content = Rect::from_min_max(pos2(full.left(), full.top() + TOPBAR_H), full.max);
                    let mut cui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(content)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    let salt = if let Some(pl) = &self.open_playlist {
                        format!("pl-{}", pl.id)
                    } else {
                        format!("{:?}", self.view)
                    };
                    ScrollArea::vertical()
                        .id_salt(salt)
                        .auto_shrink([false, false])
                        .show(&mut cui, |ui| {
                            Frame::new()
                                .inner_margin(Margin::symmetric(28, 0))
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                                    ui.set_width(ui.available_width());
                                    if let Some(pl) = self.open_playlist.clone() {
                                        self.view_playlist(ui, &pl);
                                    } else {
                                        match self.view {
                                            View::Home => self.view_home(ui),
                                            View::Wave => self.view_wave(ui),
                                            View::Search => self.view_search(ui),
                                            View::Library => self.view_library(ui),
                                            View::Liked => self.view_liked(ui),
                                            View::Recent => self.view_recent(ui),
                                            View::Local => self.view_local(ui),
                                            View::Services => self.view_services(ui),
                                            View::Versions => self.view_versions(ui),
                                            View::Settings => self.view_settings(ui),
                                        }
                                    }
                                    ui.add_space(30.0);
                                });
                        });
                });
        }

        if self.store.state.liquid_glass {
            glass_backdrop_overlay(ctx, &self.pal);
        }
        self.update_dialog_ui(ctx);
        self.toast_ui(ctx);

        let playing = self.play.state == PlayState::Playing;
        let busy = matches!(self.play.state, PlayState::Playing | PlayState::Loading)
            || self.update.downloading
            || self.update.checking
            || self.spotify_logging
            || !self.syncing.is_empty()
            || self.yandex_login.is_some()
            || self.pending_play.is_some()
            || self.search.in_flight > 0
            || self.search_pending.is_some()
            || self.toast.is_some();
        let anim = |p: Option<Instant>| p.map(|t| t.elapsed() < Duration::from_millis(480)).unwrap_or(false);
        let pulsing = anim(self.pulse_prev) || anim(self.pulse_next) || anim(self.pulse_play);
        let home_anim = !self.now_playing && !gate && self.open_playlist.is_none() && self.view == View::Home;
        let entering = self.home_enter.elapsed() < Duration::from_millis(1500);
        let fast = home_anim || entering || pulsing || self.theme_start.is_some() || (self.now_playing && playing);
        if busy || fast {
            let ms = if fast { 33 } else if playing { 55 } else { 120 };
            ctx.request_repaint_after(Duration::from_millis(ms));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_app_icon_is_a_valid_png() {
        let img = image::load_from_memory(LOGO_APP).expect("icon.png must be a real PNG image");
        assert!(img.width() >= 256 && img.height() >= 256, "icon.png is too small");
        assert_eq!(img.width(), img.height(), "app icon must be square");
    }
}
