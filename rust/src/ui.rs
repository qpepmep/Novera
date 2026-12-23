//! Интерфейс Tishora на egui/eframe — нативное окно без WebView.

use crate::api;
use crate::player::{AudioCmd, AudioHandle, Playback, State as PlayState};
use crate::store::*;
use crate::theme::{self, alpha, mix, Palette};
use eframe::egui;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Id, Key, Label, Layout, Margin, Order, ProgressBar, Rect, Response, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand,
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

const LOGO_YANDEX: &[u8] = include_bytes!("../../docs/assets/logo-yandex.png");
const LOGO_VK: &[u8] = include_bytes!("../../docs/assets/logo-vk.png");
const LOGO_SPOTIFY: &[u8] = include_bytes!("../../docs/assets/logo-spotify.png");
const LOGO_APP: &[u8] = include_bytes!("../../icon.png");

pub struct Rel {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub changes: &'static [&'static str],
}

/// История версий в новом порядке: текущая 0.1.3, прежние выпуски — 0.1.x и 0.0.x с припиской «бета».
pub const CHANGELOG: &[Rel] = &[
    Rel {
        version: "0.1.3",
        date: "23 декабря 2026",
        title: "Нативное приложение на Rust",
        summary: "Tishora переписана на Rust: то же окно без WebView, заметно меньше нагрузки на процессор и память, а сервисы, темы и любимые треки остались на месте.",
        changes: &[
            "Приложение для Windows теперь нативное: Rust и egui вместо WebView2 — окно открывается быстрее и почти не нагружает систему.",
            "Логотипы Яндекс Музыки, VK Музыки и Spotify в карточках сервисов и на сайте — узнаваемые знаки вместо букв.",
            "Первый запуск сам переносит входы, плейлисты, лайки, историю и настройки из прошлой версии Tishora.",
            "Остались все 8 тем, поиск по подключённым сервисам, локальные файлы, очередь, повтор и перемешивание.",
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
        .with_decorations(false);
    if let Ok(img) = image::load_from_memory(include_bytes!("../../icon.png")) {
        let img = img.to_rgba8();
        let (w, h) = img.dimensions();
        vb = vb.with_icon(egui::IconData { rgba: img.into_raw(), width: w, height: h });
    }
    vb
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Home,
    Search,
    Library,
    Liked,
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
    Search(&'static str, Result<Vec<Track>, String>),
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
    groups: Vec<(&'static str, Vec<Track>)>,
    errors: Vec<(&'static str, String)>,
    in_flight: usize,
    finished: bool,
}

pub struct TishoraApp {
    store: Store,
    pal: Palette,
    audio: AudioHandle,
    play: Playback,
    last_finished_seq: u64,
    view: View,
    open_playlist: Option<Playlist>,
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
}

fn tex_from_png(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
    Some(ctx.load_texture(name, ci, TextureOptions::LINEAR))
}

impl TishoraApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        // Шрифты Segoe UI (кириллица, ровная кириллическая типографика Windows).
        let mut fonts = FontDefinitions::default();
        if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
            fonts.font_data.insert("segoe".into(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
        }
        ctx.set_fonts(fonts);

        let store = Store::load_or_migrate();
        let pal = theme::palette(&store.state.theme);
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
        TishoraApp {
            store,
            pal,
            audio,
            play: Playback::default(),
            last_finished_seq: 0,
            view: View::Home,
            open_playlist: None,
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

// ------------------------------------------------------------------ помощники отрисовки

#[derive(Clone, Copy, PartialEq)]
enum Btn {
    Primary,
    Ghost,
    Surface,
    Danger,
}

fn btn_w(ui: &Ui, text: &str, min_w: f32) -> f32 {
    let w = ui.fonts(|f| f.layout_no_wrap(text.to_string(), FontId::proportional(14.0), Color32::WHITE).size().x);
    (w + 30.0).max(min_w)
}

fn button(ui: &mut Ui, pal: &Palette, text: &str, kind: Btn, enabled: bool) -> Response {
    let w = btn_w(ui, text, 0.0);
    button_sized(ui, pal, text, kind, w, 34.0, enabled)
}

fn button_sized(ui: &mut Ui, pal: &Palette, text: &str, kind: Btn, w: f32, h: f32, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), sense);
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered() && enabled;
        let (fill, fg, stroke) = if !enabled {
            (pal.surface2, alpha(pal.text2, 0.55), Stroke::new(1.0, pal.border))
        } else {
            match kind {
                Btn::Primary => (
                    if hovered { mix(pal.accent, pal.accent2, 0.35) } else { pal.accent },
                    pal.on_accent,
                    Stroke::NONE,
                ),
                Btn::Ghost => (
                    if hovered { pal.surface2 } else { Color32::TRANSPARENT },
                    if hovered { pal.text } else { pal.text2 },
                    Stroke::new(1.0, pal.border),
                ),
                Btn::Surface => (
                    if hovered { mix(pal.surface2, pal.accent, 0.16) } else { pal.surface2 },
                    pal.text,
                    Stroke::NONE,
                ),
                Btn::Danger => (
                    if hovered { alpha(hex_red(), 0.28) } else { alpha(hex_red(), 0.16) },
                    hex_red(),
                    Stroke::new(1.0, alpha(hex_red(), 0.4)),
                ),
            }
        };
        let p = ui.painter();
        p.rect(rect, CornerRadius::same(10), fill, stroke, StrokeKind::Inside);
        p.text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(14.0), fg);
    }
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn hex_red() -> Color32 {
    Color32::from_rgb(0xff, 0x5f, 0x6d)
}

fn paint_tex(painter: &egui::Painter, tex: &TextureHandle, rect: Rect) {
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn paint_play_pause(painter: &egui::Painter, c: egui::Pos2, r: f32, bg: Color32, fg: Color32, playing: bool) {
    painter.circle_filled(c, r, bg);
    if playing {
        let bw = r * 0.22;
        let bh = r * 0.78;
        painter.rect_filled(
            Rect::from_center_size(c + vec2(-r * 0.24, 0.0), vec2(bw, bh)),
            CornerRadius::same(2),
            fg,
        );
        painter.rect_filled(
            Rect::from_center_size(c + vec2(r * 0.24, 0.0), vec2(bw, bh)),
            CornerRadius::same(2),
            fg,
        );
    } else {
        let pts = vec![
            c + vec2(-r * 0.24, -r * 0.36),
            c + vec2(-r * 0.24, r * 0.36),
            c + vec2(r * 0.40, 0.0),
        ];
        painter.add(egui::Shape::convex_polygon(pts, fg, Stroke::NONE));
    }
}

fn paint_skip(painter: &egui::Painter, c: egui::Pos2, r: f32, color: Color32, forward: bool) {
    let d = if forward { 1.0 } else { -1.0 };
    // треугольник
    let tri = if forward {
        vec![
            c + vec2(-r * 0.95, -r * 0.62),
            c + vec2(-r * 0.95, r * 0.62),
            c + vec2(r * 0.30, 0.0),
        ]
    } else {
        vec![
            c + vec2(r * 0.95, -r * 0.62),
            c + vec2(r * 0.95, r * 0.62),
            c + vec2(-r * 0.30, 0.0),
        ]
    };
    painter.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
    // вертикальная черта
    let bar = Rect::from_center_size(c + vec2(d * r * 0.78, 0.0), vec2(r * 0.26, r * 1.3));
    painter.rect_filled(bar, CornerRadius::same(1), color);
}

fn nav_item(ui: &mut Ui, pal: &Palette, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if active {
            p.rect_filled(rect, CornerRadius::same(10), alpha(pal.accent, 0.16));
            p.rect_filled(
                Rect::from_min_size(rect.min + vec2(0.0, 9.0), vec2(3.0, rect.height() - 18.0)),
                CornerRadius::same(2),
                pal.accent,
            );
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(10), pal.surface2);
        }
        p.text(
            rect.left_center() + vec2(15.0, 0.0),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.5),
            if active { pal.text } else { pal.text2 },
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn section_title(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).size(19.0).color(pal.text));
    ui.add_space(4.0);
}

fn muted(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.label(RichText::new(text).size(13.0).color(pal.text2));
}

fn gap(ui: &mut Ui, h: f32) {
    ui.add_space(h);
}

fn repeat_label(r: &str) -> &'static str {
    match r {
        "all" => "Повтор: все",
        "one" => "Повтор: одна",
        _ => "Повтор: выкл",
    }
}

fn fmt_time(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".into();
    }
    let s = secs.round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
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
        let vcfg = self.store.providers.vk.clone();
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
        self.search.in_flight = providers.len();
        for p in providers {
            let tx = self.tx.clone();
            let q = q.clone();
            let mut ycfg = self.store.providers.yandex.clone();
            let vcfg = self.store.providers.vk.clone();
            let mut scfg = self.store.providers.spotify.clone();
            thread::spawn(move || {
                let res = match p {
                    "yandex" => api::yandex_search(&mut ycfg, &q),
                    "vk" => api::vk_search(&vcfg, &q),
                    _ => api::spotify_search(&mut scfg, &q),
                };
                let _ = tx.send(Msg::Search(p, res));
            });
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
                    }
                    Err(e) => {
                        self.store.save();
                        self.set_sync_error(provider, &e);
                    }
                }
            }
            Msg::Search(p, res) => {
                self.search.in_flight = self.search.in_flight.saturating_sub(1);
                if self.search.in_flight == 0 {
                    self.search.finished = true;
                }
                match res {
                    Ok(list) => {
                        if !list.is_empty() || !self.search.groups.iter().any(|(id, _)| *id == p) {
                            self.search.groups.push((p, list));
                        }
                    }
                    Err(e) => self.search.errors.push((p, e)),
                }
            }
            Msg::PlayReady(id, res) => {
                if self.current_id.as_deref() != Some(id.as_str()) {
                    return;
                }
                self.pending_play = None;
                match res {
                    Ok(Resolved::Url { cache_key, url, preview }) => {
                        let Some(track) = self.store.find_track(&id) else { return };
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
                        let Some(track) = self.store.find_track(&id) else { return };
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
                        // Ограничиваем размер обложки, чтобы не тратить память.
                        let small = image::imageops::resize(&rgba, w.min(160), h.min(160), image::imageops::FilterType::Triangle);
                        let (sw, sh) = small.dimensions();
                        let ci = egui::ColorImage::from_rgba_unmultiplied([sw as usize, sh as usize], &small.into_raw());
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
                        self.toast(format!("Доступна версия {}", info.version));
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

    fn now_track(&self) -> Option<Track> {
        self.current_id.as_ref().and_then(|id| self.store.find_track(id))
    }

    fn on_track_finished(&mut self) {
        let Some(cur) = self.current_id.clone() else { return };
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
        self.queue_index = index;
        self.store.state.queue_ids = self.queue.clone();
        self.store.save();
        let id = tracks[index].id.clone();
        self.start_play_id(id);
    }

    fn start_play_id(&mut self, id: String) {
        let Some(track) = self.store.find_track(&id) else {
            self.toast("Трек не найден в библиотеке. Синхронизируйте сервис ещё раз.");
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
        let prev = if cur == 0 { len - 1 } else { cur - 1 };
        self.queue_index = prev;
        let id = self.queue[prev].clone();
        self.start_play_id(id);
    }

    fn toggle_like(&mut self, id: &str) {
        let liked = self.store.toggle_liked(id);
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

// ------------------------------------------------------------------ окно, панели, плеер

impl TishoraApp {
    fn apply_style(&self, ctx: &egui::Context) {
        let pal = self.pal;
        let mut style = (*ctx.style()).clone();
        let mut v = if pal.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = pal.bg;
        v.window_fill = pal.surface;
        v.window_stroke = Stroke::new(1.0, pal.border);
        v.window_corner_radius = CornerRadius::same(16);
        v.extreme_bg_color = if pal.dark { mix(pal.surface2, Color32::BLACK, 0.18) } else { Color32::WHITE };
        v.override_text_color = Some(pal.text);
        v.hyperlink_color = pal.accent2;
        v.widgets.noninteractive.bg_fill = pal.surface;
        v.widgets.noninteractive.weak_bg_fill = pal.surface;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.text);
        v.widgets.inactive.bg_fill = pal.surface2;
        v.widgets.inactive.weak_bg_fill = pal.surface2;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text2);
        v.widgets.hovered.bg_fill = mix(pal.surface2, pal.accent, 0.16);
        v.widgets.hovered.weak_bg_fill = mix(pal.surface2, pal.accent, 0.16);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, alpha(pal.accent, 0.55));
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
        v.widgets.active.bg_fill = mix(pal.surface2, pal.accent, 0.28);
        v.widgets.active.weak_bg_fill = mix(pal.surface2, pal.accent, 0.28);
        v.widgets.active.bg_stroke = Stroke::new(1.0, pal.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0, pal.text);
        v.selection.bg_fill = alpha(pal.accent, 0.35);
        v.selection.stroke = Stroke::new(1.0, pal.accent);
        style.visuals = v;
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 7.0);
        ctx.set_style(style);
    }

    fn titlebar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let mut goto_update = false;
        egui::TopBottomPanel::top("titlebar")
            .exact_height(40.0)
            .frame(Frame::new().fill(mix(pal.bg, pal.bg2, 0.55)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                let logo_rect = Rect::from_min_size(pos2(rect.left() + 12.0, rect.center().y - 11.0), vec2(22.0, 22.0));
                paint_tex(&p, &self.logo, logo_rect);
                p.text(pos2(rect.left() + 42.0, rect.center().y), Align2::LEFT_CENTER, "Tishora", FontId::proportional(14.5), pal.text);
                p.text(pos2(rect.left() + 104.0, rect.center().y), Align2::LEFT_CENTER, format!("v{}", APP_VERSION), FontId::proportional(12.0), pal.text2);

                let drag = Rect::from_min_max(pos2(rect.left() + 165.0, rect.top()), pos2(rect.right() - 250.0, rect.bottom()));
                let resp = ui.interact(drag, Id::new("titlebar-drag"), Sense::click_and_drag());
                if resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if resp.double_clicked() {
                    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
                }

                if let Some(info) = self.update.info.clone() {
                    let text = format!("Обновить до {}", info.version);
                    let w = btn_w(ui, &text, 0.0);
                    let r = Rect::from_min_size(pos2(rect.right() - 150.0 - w, rect.center().y - 13.0), vec2(w, 26.0));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center)));
                    if button_sized(&mut child, &pal, &text, Btn::Primary, w, 26.0, true).clicked() {
                        goto_update = true;
                    }
                }

                for (i, kind) in ["min", "max", "close"].iter().enumerate() {
                    let bx = rect.right() - 46.0 * (3.0 - i as f32);
                    let r = Rect::from_min_max(pos2(bx, rect.top()), pos2(bx + 46.0, rect.bottom()));
                    let rr = ui.interact(r, Id::new(("winbtn", i)), Sense::click());
                    let hov = rr.hovered();
                    if hov {
                        p.rect_filled(r, CornerRadius::ZERO, if *kind == "close" { Color32::from_rgb(0xd6, 0x3a, 0x45) } else { pal.surface2 });
                    }
                    let col = if hov && *kind == "close" { Color32::WHITE } else { pal.text2 };
                    let c = r.center();
                    match *kind {
                        "min" => {
                            p.line_segment([c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)], Stroke::new(1.4, col));
                        }
                        "max" => {
                            p.rect(
                                Rect::from_center_size(c, vec2(9.0, 9.0)),
                                CornerRadius::same(1),
                                Color32::TRANSPARENT,
                                Stroke::new(1.4, col),
                                StrokeKind::Inside,
                            );
                        }
                        _ => {
                            p.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], Stroke::new(1.4, col));
                            p.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], Stroke::new(1.4, col));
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
        egui::SidePanel::left("sidebar")
            .exact_width(212.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(mix(pal.bg, pal.bg2, 0.35))
                    .inner_margin(Margin::symmetric(12, 14))
                    .stroke(Stroke::new(1.0, alpha(pal.text, 0.05))),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(RichText::new("МУЗЫКА").size(11.0).color(pal.text2));
                ui.add_space(2.0);
                for (v, label) in [
                    (View::Home, "Главная"),
                    (View::Search, "Поиск"),
                    (View::Library, "Библиотека"),
                    (View::Liked, "Мне нравится"),
                    (View::Local, "Локальные файлы"),
                ] {
                    if nav_item(ui, &pal, label, self.view == v && self.open_playlist.is_none()) {
                        self.view = v;
                        self.open_playlist = None;
                    }
                }
                ui.add_space(12.0);
                ui.label(RichText::new("TISHORA").size(11.0).color(pal.text2));
                ui.add_space(2.0);
                let update_here = self.update.info.is_some();
                for (v, label) in [(View::Services, "Сервисы"), (View::Versions, "Что нового"), (View::Settings, "Настройки")] {
                    let text = if v == View::Versions && update_here { "Что нового · есть обновление" } else { label };
                    if nav_item(ui, &pal, text, self.view == v && self.open_playlist.is_none()) {
                        self.view = v;
                        self.open_playlist = None;
                    }
                }
                let h = ui.available_height();
                if h > 56.0 {
                    ui.add_space(h - 52.0);
                }
                ui.label(RichText::new(format!("Подключено {} из 3", self.store.connected_ids().len())).size(12.0).color(pal.text2));
                ui.label(RichText::new(format!("Версия {} · Rust", APP_VERSION)).size(12.0).color(pal.text2));
            });
    }

    fn player_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let track = self.now_track();
        let mut seek_to: Option<f64> = None;
        egui::TopBottomPanel::bottom("player")
            .exact_height(90.0)
            .frame(
                Frame::new()
                    .fill(pal.surface)
                    .inner_margin(Margin::symmetric(18, 8))
                    .stroke(Stroke::new(1.0, pal.border)),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                let cy = rect.center().y;

                let cover_rect = Rect::from_min_size(pos2(rect.left(), cy - 27.0), vec2(54.0, 54.0));
                let (title, artist, cover) = match &track {
                    Some(t) => (t.title.clone(), t.artist.clone(), t.cover.clone()),
                    None => ("Ничего не играет".into(), "Выберите трек в библиотеке".into(), String::new()),
                };
                self.paint_cover(ui, cover_rect, &cover);
                let clip = Rect::from_min_max(pos2(cover_rect.right() + 12.0, rect.top()), pos2(rect.left() + 300.0, rect.bottom()));
                let tp = p.with_clip_rect(clip);
                tp.text(pos2(cover_rect.right() + 12.0, cy - 9.0), Align2::LEFT_CENTER, &title, FontId::proportional(14.5), pal.text);
                tp.text(pos2(cover_rect.right() + 12.0, cy + 11.0), Align2::LEFT_CENTER, &artist, FontId::proportional(12.5), pal.text2);

                let cx = rect.center().x;
                let play_c = pos2(cx, cy - 8.0);
                let pr = ui.interact(Rect::from_center_size(play_c, vec2(42.0, 42.0)), Id::new("pb-play"), Sense::click());
                let playing = self.play.state == PlayState::Playing;
                let bg = if pr.hovered() { mix(pal.accent, pal.accent2, 0.35) } else { pal.accent };
                if self.pending_play.is_some() || self.play.state == PlayState::Loading {
                    p.circle_stroke(play_c, 20.0, Stroke::new(2.5, pal.accent));
                } else {
                    paint_play_pause(&p, play_c, 21.0, bg, pal.on_accent, playing);
                }
                if pr.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                if pr.clicked() {
                    self.toggle_play();
                }
                for (dx, forward, id) in [(-56.0, false, "pb-prev"), (56.0, true, "pb-next")] {
                    let c = pos2(cx + dx, cy - 8.0);
                    let r = ui.interact(Rect::from_center_size(c, vec2(34.0, 34.0)), Id::new(id), Sense::click());
                    paint_skip(&p, c, 8.0, if r.hovered() { pal.text } else { pal.text2 }, forward);
                    if r.hovered() {
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if r.clicked() {
                        if forward {
                            self.next_track(false);
                        } else {
                            self.prev_track();
                        }
                    }
                }

                let dur = if self.play.duration > 0.0 { self.play.duration } else { track.as_ref().map(|t| t.duration).unwrap_or(0.0) };
                let pos = self.play.pos.clamp(0.0, dur.max(0.01));
                let bar = Rect::from_min_max(pos2(cx - 190.0, cy + 24.0), pos2(cx + 190.0, cy + 28.0));
                let prg = ui.interact(
                    Rect::from_min_max(pos2(bar.left() - 4.0, cy + 14.0), pos2(bar.right() + 4.0, cy + 38.0)),
                    Id::new("pb-seek"),
                    Sense::click_and_drag(),
                );
                p.rect_filled(bar, CornerRadius::same(2), pal.surface2);
                let frac = if dur > 0.0 { (pos / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
                let mut fill = bar;
                fill.set_right(bar.left() + bar.width() * frac);
                p.rect_filled(fill, CornerRadius::same(2), pal.accent);
                p.circle_filled(pos2(fill.right(), bar.center().y), if prg.hovered() || prg.dragged() { 6.0 } else { 4.0 }, pal.accent);
                p.text(pos2(bar.left() - 10.0, bar.center().y), Align2::RIGHT_CENTER, fmt_time(pos), FontId::proportional(11.5), pal.text2);
                p.text(pos2(bar.right() + 10.0, bar.center().y), Align2::LEFT_CENTER, fmt_time(dur), FontId::proportional(11.5), pal.text2);
                if (prg.clicked() || prg.drag_stopped()) && dur > 0.0 {
                    if let Some(mp) = ctx.input(|i| i.pointer.interact_pos()) {
                        let t = ((mp.x - bar.left()) / bar.width()).clamp(0.0, 1.0) as f64 * dur;
                        seek_to = Some(t);
                    }
                }

                let right = Rect::from_min_max(pos2(rect.right() - 350.0, rect.top()), pos2(rect.right(), rect.bottom()));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center)));
                if let Some(t) = &track {
                    let heart = if self.store.is_liked(&t.id) { "♥" } else { "♡" };
                    if button_sized(&mut child, &pal, heart, Btn::Surface, 34.0, 30.0, true).clicked() {
                        self.toggle_like(&t.id);
                    }
                }
                let mut vol = if self.store.state.muted { 0.0 } else { self.store.state.volume };
                if child.add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false)).changed() {
                    self.store.state.volume = vol;
                    self.store.state.muted = false;
                    self.audio.send(AudioCmd::SetVolume(vol));
                    self.store.save();
                }
                if button(&mut child, &pal, repeat_label(&self.store.state.repeat), Btn::Surface, true).clicked() {
                    self.store.state.repeat = match self.store.state.repeat.as_str() {
                        "off" => "all".into(),
                        "all" => "one".into(),
                        _ => "off".into(),
                    };
                    self.store.save();
                }
                let shuf = self.store.state.shuffle;
                if button(&mut child, &pal, "Перемешать", if shuf { Btn::Primary } else { Btn::Surface }, true).clicked() {
                    self.store.state.shuffle = !shuf;
                    self.store.save();
                }
            });
        if let Some(t) = seek_to {
            self.audio.send(AudioCmd::Seek(t));
        }
    }

    fn paint_cover(&mut self, ui: &mut Ui, rect: Rect, url: &str) {
        let p = ui.painter().clone();
        if !url.is_empty() {
            if let Some(tex) = self.covers.get(url) {
                p.rect_filled(rect, CornerRadius::same(8), self.pal.surface2);
                paint_tex(&p, tex, rect);
                return;
            }
            if !self.cover_pending.contains(url) && self.cover_pending.len() < 160 {
                self.cover_pending.insert(url.to_string());
                let tx = self.tx.clone();
                let u = url.to_string();
                thread::spawn(move || {
                    let res = api::http_bytes(&u, 12);
                    let _ = tx.send(Msg::Cover(u, res));
                });
            }
        }
        p.rect_filled(rect, CornerRadius::same(8), mix(self.pal.surface2, self.pal.bg, 0.3));
        let s = rect.width().min(rect.height()) * 0.66;
        paint_tex(&p, &self.logo, Rect::from_center_size(rect.center(), vec2(s, s)));
    }

    fn track_list(&mut self, ui: &mut Ui, tracks: &[Track], key: &str) {
        let pal = self.pal;
        for (i, t) in tracks.iter().enumerate() {
            let id = ui.make_persistent_id((key, i, &t.id));
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let current = self.current_id.as_deref() == Some(t.id.as_str());
            let fill = if current {
                alpha(pal.accent, 0.13)
            } else if resp.hovered() {
                pal.surface
            } else {
                Color32::TRANSPARENT
            };
            if fill != Color32::TRANSPARENT {
                ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
            }
            let cover = Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(40.0, 40.0));
            self.paint_cover(ui, cover, &t.cover);
            let p = ui.painter().clone();
            let tx_x = cover.right() + 12.0;
            let clip = Rect::from_min_max(pos2(tx_x, rect.top()), pos2(rect.right() - 125.0, rect.bottom()));
            let tp = p.with_clip_rect(clip);
            let only_sp = t.provider == "spotify" && t.src.as_deref().unwrap_or("").is_empty();
            let title = if only_sp { format!("{} · только в Spotify", t.title) } else { t.title.clone() };
            tp.text(
                pos2(tx_x, rect.center().y - 9.0),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(14.0),
                if current { mix(pal.accent, pal.text, 0.45) } else { pal.text },
            );
            tp.text(pos2(tx_x, rect.center().y + 10.0), Align2::LEFT_CENTER, &t.artist, FontId::proportional(12.5), pal.text2);
            if t.duration > 0.0 {
                p.text(pos2(rect.right() - 78.0, rect.center().y), Align2::RIGHT_CENTER, fmt_time(t.duration), FontId::proportional(12.0), pal.text2);
            }
            let liked = self.store.is_liked(&t.id);
            let heart_rect = Rect::from_center_size(pos2(rect.right() - 34.0, rect.center().y), vec2(32.0, 32.0));
            let hr = ui.interact(heart_rect, id.with("like"), Sense::click());
            let hc = if hr.hovered() { pal.text } else if liked { pal.accent } else { pal.text2 };
            p.text(heart_rect.center(), Align2::CENTER_CENTER, if liked { "♥" } else { "♡" }, FontId::proportional(17.0), hc);
            if hr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if hr.clicked() {
                self.toggle_like(&t.id);
            } else if resp.clicked() {
                let list: Vec<Track> = tracks.to_vec();
                self.play_context(&list, i);
            }
            if resp.hovered() && !hr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.add_space(2.0);
        }
    }

    fn playlist_grid(&mut self, ui: &mut Ui, playlists: &[Playlist]) {
        let pal = self.pal;
        let avail = ui.available_width();
        let cols = ((avail + 12.0) / 200.0).floor().max(1.0) as usize;
        let card_w = ((avail - 12.0 * (cols as f32 - 1.0)) / cols as f32).max(140.0);
        for chunk in playlists.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for pl in chunk {
                    let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 76.0), Sense::click());
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let fill = if resp.hovered() { mix(pal.surface, pal.accent, 0.10) } else { pal.surface };
                    let p = ui.painter().clone();
                    p.rect(rect, CornerRadius::same(12), fill, Stroke::new(1.0, pal.border), StrokeKind::Inside);
                    let cover = Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(56.0, 56.0));
                    let cov = pl.cover.clone().unwrap_or_default();
                    self.paint_cover(ui, cover, &cov);
                    let tx_x = cover.right() + 10.0;
                    let clip = Rect::from_min_max(pos2(tx_x, rect.top()), pos2(rect.right() - 8.0, rect.bottom()));
                    let tp = p.with_clip_rect(clip);
                    tp.text(pos2(tx_x, rect.center().y - 9.0), Align2::LEFT_CENTER, &pl.title, FontId::proportional(13.5), pal.text);
                    let sub = format!("{} · {} треков", prov_name(&pl.provider), pl.track_ids.len().max(pl.count.unwrap_or(0) as usize));
                    tp.text(pos2(tx_x, rect.center().y + 10.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.0), pal.text2);
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        self.open_playlist = Some(pl.clone());
                    }
                }
            });
            ui.add_space(10.0);
        }
    }
}

impl eframe::App for TishoraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.pal = theme::palette(&self.store.state.theme);
        self.drain_messages(ctx);
        self.poll_audio();
        self.apply_style(ctx);

        if !self.startup_done {
            self.startup_done = true;
            for p in PROV_IDS {
                if self.has_service(p) {
                    self.start_sync(p);
                }
            }
        }
        if Instant::now() >= self.next_update_check {
            self.check_update_async(false);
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
        if self.current_id.is_some() || !self.queue.is_empty() {
            self.player_bar(ctx);
        }
        self.sidebar(ctx);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(self.pal.bg).inner_margin(Margin::symmetric(24, 16)))
            .show(ctx, |ui| {
                if let Some(pl) = self.open_playlist.clone() {
                    self.view_playlist(ui, &pl);
                } else if self.view == View::Home && !self.store.has_connected() {
                    self.view_gate(ui);
                } else {
                    match self.view {
                        View::Home => self.view_home(ui),
                        View::Search => self.view_search(ui),
                        View::Library => self.view_library(ui),
                        View::Liked => self.view_liked(ui),
                        View::Local => self.view_local(ui),
                        View::Services => self.view_services(ui),
                        View::Versions => self.view_versions(ui),
                        View::Settings => self.view_settings(ui),
                    }
                }
            });

        self.update_dialog_ui(ctx);
        self.toast_ui(ctx);

        let busy = matches!(self.play.state, PlayState::Playing | PlayState::Loading)
            || self.update.downloading
            || self.update.checking
            || self.spotify_logging
            || !self.syncing.is_empty()
            || self.yandex_login.is_some()
            || self.pending_play.is_some()
            || self.search.in_flight > 0;
        if busy {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
    }
}

// ------------------------------------------------------------------ экраны

fn prov_short(id: &str) -> &'static str {
    match id {
        "yandex" => "Вход по коду Яндекс ID. Треки по подписке Плюс, без неё — предпросмотр.",
        "vk" => "Вход через VK в браузере. Каталог и библиотека VK Музыки.",
        _ => "Свой Client ID и вход в браузере. Играют 30-секундные превью.",
    }
}

fn pill(ui: &mut Ui, pal: &Palette, text: &str, on: bool) {
    let fill = if on { alpha(pal.accent, 0.16) } else { pal.surface2 };
    let col = if on { mix(pal.accent, pal.text, 0.25) } else { pal.text2 };
    Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(col));
        });
}

fn card_frame(pal: &Palette) -> Frame {
    Frame::new()
        .fill(pal.surface)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(18))
        .stroke(Stroke::new(1.0, pal.border))
}

impl TishoraApp {
    fn view_header(&self, ui: &mut Ui, title: &str, subtitle: &str) {
        let pal = self.pal;
        ui.label(RichText::new(title).size(26.0).color(pal.text));
        ui.add_space(2.0);
        ui.label(RichText::new(subtitle).size(13.5).color(pal.text2));
        ui.add_space(14.0);
    }

    fn logo_widget(&self, ui: &mut Ui, id: &str, size: f32) {
        if let Some(tex) = self.logos.get(id) {
            let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
            paint_tex(ui.painter(), tex, rect);
        }
    }

    fn view_gate(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let avail_w = ui.available_width();
        let top = (ui.available_height() * 0.08).clamp(4.0, 70.0);
        ui.add_space(top);
        ui.vertical_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(76.0, 76.0), Sense::hover());
            paint_tex(ui.painter(), &self.logo, rect);
            ui.add_space(14.0);
            ui.label(RichText::new("Tishora").size(34.0).color(pal.text));
            ui.add_space(6.0);
            ui.label(RichText::new("Спокойный плеер для вашей музыки").size(16.0).color(pal.text));
            ui.add_space(4.0);
            ui.label(
                RichText::new("Подключите Яндекс Музыку, VK Музыку или Spotify — и треки, плейлисты и лайки появятся здесь. Встроенных демо-треков нет.")
                    .size(13.5)
                    .color(pal.text2),
            );
            ui.add_space(22.0);
        });

        let card_w = ((avail_w - 36.0) / 3.0).clamp(180.0, 280.0);
        let total = card_w * 3.0 + 36.0;
        let mut go_services = false;
        let mut go_local = false;
        ui.horizontal(|ui| {
            ui.add_space(((avail_w - total) * 0.5).max(0.0));
            ui.spacing_mut().item_spacing.x = 0.0;
            for id in PROV_IDS {
                let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 196.0), Sense::click());
                let fill = if resp.hovered() { mix(pal.surface, pal.accent, 0.08) } else { pal.surface };
                let p = ui.painter().clone();
                p.rect(rect, CornerRadius::same(16), fill, Stroke::new(1.0, pal.border), StrokeKind::Inside);
                let inner = Rect::from_min_max(rect.min + vec2(16.0, 16.0), rect.max - vec2(16.0, 16.0));
                let mut child = ui.new_child(
                    egui::UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Center)),
                );
                if let Some(tex) = self.logos.get(id) {
                    let (lr, _) = child.allocate_exact_size(vec2(58.0, 58.0), Sense::hover());
                    paint_tex(child.painter(), tex, lr);
                }
                child.add_space(8.0);
                child.label(RichText::new(prov_name(id)).size(16.0).color(pal.text));
                child.add_space(4.0);
                child.label(RichText::new(prov_short(id)).size(12.5).color(pal.text2));
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    go_services = true;
                }
                ui.add_space(18.0);
            }
            ui.allocate_space(vec2(0.0, 1.0));
        });
        gap(ui, 20.0);
        ui.vertical_centered(|ui| {
            ui.horizontal(|ui| {
                let bw = 190.0 * 2.0 + 10.0;
                ui.add_space(((ui.available_width() - bw) * 0.5).max(0.0));
                if button_sized(ui, &pal, "Подключить сервис", Btn::Primary, 190.0, 38.0, true).clicked() {
                    go_services = true;
                }
                ui.add_space(10.0);
                if button_sized(ui, &pal, "Добавить локальные файлы", Btn::Ghost, 190.0, 38.0, true).clicked() {
                    go_local = true;
                }
            });
            ui.add_space(10.0);
            muted(ui, &pal, "Входы, плейлисты и настройки из прошлой версии Tishora переносятся автоматически при первом запуске.");
        });
        if go_services {
            self.view = View::Services;
        } else if go_local {
            self.view = View::Local;
        }
    }

    fn view_home(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let all_tracks = self.store.all_tracks();
        let playlists = self.store.all_playlists();
        let conn = self.store.connected_ids().len();
        let mut go: Option<View> = None;
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            Frame::new()
                .fill(mix(pal.surface, pal.accent, 0.06))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(Margin::same(22))
                .stroke(Stroke::new(1.0, pal.border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Хорошего прослушивания").size(26.0).color(pal.text));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "{} треков · {} плейлистов · подключено {} из 3 сервисов",
                            all_tracks.len(),
                            playlists.len(),
                            conn
                        ))
                        .size(13.5)
                        .color(pal.text2),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if button(ui, &pal, "Слушать всё", Btn::Primary, !all_tracks.is_empty()).clicked() {
                            let list = all_tracks.clone();
                            self.play_context(&list, 0);
                        }
                        if button(ui, &pal, "Перемешать", Btn::Ghost, !all_tracks.is_empty()).clicked() {
                            self.store.state.shuffle = true;
                            self.store.save();
                            let mut list = all_tracks.clone();
                            if !list.is_empty() {
                                let n = list.len();
                                list.rotate_left(rand::random::<usize>() % n);
                                self.play_context(&list, 0);
                            }
                        }
                        let syncing_any = PROV_IDS.iter().any(|p| self.syncing.contains(p));
                        if button(ui, &pal, if syncing_any { "Синхронизация…" } else { "Синхронизировать всё" }, Btn::Ghost, !syncing_any).clicked() {
                            for p in PROV_IDS {
                                if self.has_service(p) {
                                    self.start_sync(p);
                                }
                            }
                        }
                    });
                });
            gap(ui, 18.0);
            section_title(ui, &pal, "Сервисы");
            let tile_w = ((ui.available_width() - 24.0) / 3.0).max(120.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for id in PROV_IDS {
                    let connected = self.has_service(id);
                    let lib = match id {
                        "yandex" => &self.store.providers.yandex_lib,
                        "vk" => &self.store.providers.vk_lib,
                        _ => &self.store.providers.spotify_lib,
                    };
                    let nt = lib.tracks.len();
                    let (rect, resp) = ui.allocate_exact_size(vec2(tile_w, 64.0), Sense::click());
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let fill = if resp.hovered() { mix(pal.surface, pal.accent, 0.10) } else { pal.surface };
                    let p = ui.painter().clone();
                    p.rect(rect, CornerRadius::same(13), fill, Stroke::new(1.0, if connected { alpha(pal.accent, 0.3) } else { pal.border }), StrokeKind::Inside);
                    if let Some(tex) = self.logos.get(id) {
                        let lr = Rect::from_min_size(rect.min + vec2(12.0, 13.0), vec2(38.0, 38.0));
                        paint_tex(&p, tex, lr);
                    }
                    let tx = rect.left() + 62.0;
                    let clip = Rect::from_min_max(pos2(tx, rect.top()), pos2(rect.right() - 8.0, rect.bottom()));
                    let tp = p.with_clip_rect(clip);
                    tp.text(pos2(tx, rect.center().y - 9.0), Align2::LEFT_CENTER, prov_name(id), FontId::proportional(14.5), pal.text);
                    let sub = if connected { format!("Подключён · {} треков", nt) } else { "Не подключён".to_string() };
                    tp.text(pos2(tx, rect.center().y + 10.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.0), pal.text2);
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        go = Some(View::Services);
                    }
                }
            });
            if !playlists.is_empty() {
                gap(ui, 18.0);
                section_title(ui, &pal, "Плейлисты");
                self.playlist_grid(ui, &playlists);
            }
            gap(ui, 10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Треки").size(19.0).color(pal.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button(ui, &pal, "Вся библиотека", Btn::Ghost, true).clicked() {
                        go = Some(View::Library);
                    }
                });
            });
            ui.add_space(4.0);
            if all_tracks.is_empty() {
                muted(ui, &pal, "Треков пока нет. Нажмите «Синхронизировать всё» или добавьте локальные файлы.");
            } else {
                let preview: Vec<Track> = all_tracks.iter().take(12).cloned().collect();
                self.track_list(ui, &preview, "home-tracks");
            }
        });
        if let Some(v) = go {
            self.view = v;
        }
    }

    fn view_playlist(&mut self, ui: &mut Ui, pl: &Playlist) {
        let pal = self.pal;
        let tracks = self.store.playlist_tracks(pl);
        let mut back = false;
        ui.horizontal(|ui| {
            if button(ui, &pal, "← Назад", Btn::Ghost, true).clicked() {
                back = true;
            }
            ui.add_space(4.0);
            ui.label(RichText::new(&pl.title).size(24.0).color(pal.text));
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("{} · {} треков", prov_name(&pl.provider), tracks.len()))
                .size(13.5)
                .color(pal.text2),
        );
        if !pl.description.trim().is_empty() {
            ui.label(RichText::new(pl.description.trim()).size(12.5).color(pal.text2));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if button(ui, &pal, "Слушать плейлист", Btn::Primary, !tracks.is_empty()).clicked() {
                let list = tracks.clone();
                self.play_context(&list, 0);
            }
            if let Some(url) = pl.external_url.clone() {
                if button(ui, &pal, "Открыть в сервисе", Btn::Ghost, true).clicked() {
                    let _ = webbrowser::open(&url);
                }
            }
        });
        gap(ui, 10.0);
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            if tracks.is_empty() {
                muted(ui, &pal, "В этом плейлисте пока нет загруженных треков. Нажмите «Синхронизировать» в карточке сервиса.");
            } else {
                self.track_list(ui, &tracks, "playlist");
            }
        });
        if back {
            self.open_playlist = None;
        }
    }

    fn view_search(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        self.view_header(ui, "Поиск", "Треки, исполнители и альбомы в подключённых сервисах");
        if !self.store.has_connected() {
            muted(ui, &pal, "Пока не подключён ни один сервис — поиску негде искать.");
            ui.add_space(8.0);
            if button(ui, &pal, "Подключить сервис", Btn::Primary, true).clicked() {
                self.view = View::Services;
            }
            return;
        }
        let resp = ui.add(
            TextEdit::singleline(&mut self.query)
                .hint_text("Что послушаем? Например, название трека или исполнитель")
                .desired_width(540.0)
                .font(FontId::proportional(15.0))
                .margin(Margin::symmetric(14, 10)),
        );
        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.last_query = String::new();
        }
        gap(ui, 12.0);
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let qlen = self.query.trim().chars().count();
            if qlen < 2 {
                muted(ui, &pal, "Введите хотя бы два символа — поиск идёт по всем подключённым сервисам сразу.");
                return;
            }
            if self.search.in_flight > 0 && self.search.groups.is_empty() && self.search.errors.is_empty() {
                muted(ui, &pal, "Ищем…");
                return;
            }
            if self.search.finished && self.search.groups.iter().all(|(_, l)| l.is_empty()) && self.search.errors.is_empty() {
                muted(ui, &pal, "Ничего не нашлось. Попробуйте другой запрос.");
            }
            for (p, e) in self.search.errors.clone() {
                ui.label(RichText::new(format!("{}: {}", prov_name(p), e)).size(13.0).color(hex_red()));
                ui.add_space(6.0);
            }
            if self.search.in_flight > 0 && (!self.search.groups.is_empty() || !self.search.errors.is_empty()) {
                muted(ui, &pal, "Ищем в остальных сервисах…");
                ui.add_space(6.0);
            }
            let groups = self.search.groups.clone();
            for (p, list) in groups {
                if list.is_empty() {
                    continue;
                }
                ui.horizontal(|ui| {
                    self.logo_widget(ui, p, 24.0);
                    ui.label(RichText::new(format!("{} · {}", prov_name(p), list.len())).size(15.0).color(pal.text));
                });
                ui.add_space(4.0);
                self.track_list(ui, &list, &format!("search-{}", p));
                gap(ui, 12.0);
            }
        });
    }

    fn view_library(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let connected = self.store.has_connected();
        let sections: Vec<(&'static str, UserInfo, Vec<Track>, usize)> = PROV_IDS
            .iter()
            .filter(|p| self.has_service(p))
            .map(|p| {
                let lib = match *p {
                    "yandex" => &self.store.providers.yandex_lib,
                    "vk" => &self.store.providers.vk_lib,
                    _ => &self.store.providers.spotify_lib,
                };
                (*p, lib.user.clone().unwrap_or_default(), lib.tracks.clone(), lib.playlists.len())
            })
            .collect();
        let playlists = self.store.all_playlists();
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            self.view_header(ui, "Библиотека", "Треки и плейлисты подключённых сервисов");
            if !connected {
                muted(ui, &pal, "Сервисы не подключены. Подключите сервис или добавьте локальные файлы.");
                ui.add_space(8.0);
                if button(ui, &pal, "Подключить сервис", Btn::Primary, true).clicked() {
                    self.view = View::Services;
                }
                return;
            }
            for (p, user, tracks, pls) in &sections {
                ui.horizontal(|ui| {
                    self.logo_widget(ui, p, 26.0);
                    let name = if user.name.is_empty() { prov_name(p).to_string() } else { user.name.clone() };
                    ui.label(RichText::new(name).size(15.0).color(pal.text));
                    if !user.login.is_empty() {
                        ui.label(RichText::new(format!("@{}", user.login)).size(12.5).color(pal.text2));
                    }
                    if p == &"spotify" && !user.product.is_empty() && !user.product.eq_ignore_ascii_case("premium") {
                        ui.label(RichText::new("· без Premium").size(12.5).color(pal.text2));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let busy = self.syncing.contains(p);
                        if button(ui, &pal, if busy { "Синхронизация…" } else { "Синхронизировать" }, Btn::Ghost, !busy).clicked() {
                            self.start_sync(p);
                        }
                    });
                });
                ui.add_space(2.0);
                muted(ui, &pal, &format!("{} треков · {} плейлистов", tracks.len(), pls));
                ui.add_space(4.0);
                if tracks.is_empty() {
                    muted(ui, &pal, "Треков пока нет — нажмите «Синхронизировать».");
                } else {
                    let preview: Vec<Track> = tracks.iter().take(40).cloned().collect();
                    self.track_list(ui, &preview, &format!("lib-{}", p));
                    if tracks.len() > preview.len() {
                        muted(ui, &pal, &format!("Показаны первые {} из {}. Остальные доступны в плейлистах и поиске.", preview.len(), tracks.len()));
                    }
                }
                gap(ui, 14.0);
            }
            if !playlists.is_empty() {
                section_title(ui, &pal, "Плейлисты");
                self.playlist_grid(ui, &playlists);
            }
        });
    }

    fn view_liked(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let tracks = self.store.liked_tracks();
        self.view_header(ui, "Мне нравится", "Треки, которые вы отметили сердечком");
        ui.horizontal(|ui| {
            if button(ui, &pal, "Слушать всё", Btn::Primary, !tracks.is_empty()).clicked() {
                let list = tracks.clone();
                self.play_context(&list, 0);
            }
            muted(ui, &pal, &format!("{} треков", tracks.len()));
        });
        gap(ui, 10.0);
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            if tracks.is_empty() {
                muted(ui, &pal, "Пока ничего не отмечено. Нажмите ♡ рядом с треком — он появится здесь.");
            } else {
                self.track_list(ui, &tracks, "liked");
            }
        });
    }

    fn view_local(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let local = self.store.local.clone();
        self.view_header(ui, "Локальные файлы", "MP3, WAV, FLAC, OGG, M4A и AAC с вашего компьютера — без загрузки в интернет");
        ui.horizontal(|ui| {
            if button(ui, &pal, "Добавить файлы", Btn::Primary, true).clicked() {
                self.add_local_files();
            }
            if button(ui, &pal, "Слушать всё", Btn::Ghost, !local.is_empty()).clicked() {
                self.play_context(&local, 0);
            }
            muted(ui, &pal, &format!("{} файлов", local.len()));
        });
        gap(ui, 10.0);
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            if local.is_empty() {
                muted(ui, &pal, "Здесь пока пусто. Нажмите «Добавить файлы» и выберите музыку на диске — названия и исполнители подхватятся из имён файлов вида «Исполнитель - Название».");
            } else {
                self.track_list(ui, &local, "local");
            }
        });
    }
}

// ------------------------------------------------------------------ сервисы, версии, настройки, диалоги

fn hex_amber() -> Color32 {
    Color32::from_rgb(0xff, 0xc8, 0x6b)
}

impl TishoraApp {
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

    fn view_services(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let conn = self.store.connected_ids().len();
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            self.view_header(ui, "Сервисы и интеграции", "Подключите сервисы — и ваша музыка появится в Tishora. Можно подключить все три.");
            ui.label(RichText::new(format!("Подключено {} из 3 сервисов", conn)).size(13.0).color(pal.text2));
            gap(ui, 12.0);
            for id in PROV_IDS {
                self.service_card(ui, id);
                gap(ui, 12.0);
            }
            muted(ui, &pal, "Токены и настройки хранятся только на вашем компьютере и отправляются только в API самих сервисов. Локальные файлы добавляются на странице «Локальные файлы».");
        });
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
                    Some(format!("{} · {} треков · {} плейлистов", who, lib.tracks.len(), lib.playlists.len()))
                }
                "vk" => {
                    let lib = &self.store.providers.vk_lib;
                    let who = lib
                        .user
                        .as_ref()
                        .map(|u| u.name.clone())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "аккаунт VK".into());
                    Some(format!("{} · {} треков · {} плейлистов", who, lib.tracks.len(), lib.playlists.len()))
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
                    let tail = if !prod.is_empty() && !prod.eq_ignore_ascii_case("premium") { format!(" · тариф {}", prod) } else { String::new() };
                    Some(format!("{} · {} треков · {} плейлистов{}", who, lib.tracks.len(), lib.playlists.len(), tail))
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

        Frame::new()
            .fill(pal.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(18))
            .stroke(Stroke::new(1.0, if connected { alpha(pal.accent, 0.35) } else { pal.border }))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(tex) = self.logos.get(id) {
                        let (r, _) = ui.allocate_exact_size(vec2(54.0, 54.0), Sense::hover());
                        paint_tex(ui.painter(), tex, r);
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(prov_name(id)).size(18.0).color(pal.text));
                            let status = if syncing { "Синхронизация…" } else if connected { "Подключён" } else { "Не подключён" };
                            pill(ui, &pal, status, connected);
                        });
                        ui.label(RichText::new(prov_desc(id)).size(13.0).color(pal.text2));
                        if let Some(line) = &status_line {
                            ui.label(RichText::new(line).size(13.0).color(mix(pal.accent, pal.text, 0.35)));
                        }
                    });
                });
                ui.add_space(10.0);
                match id {
                    "yandex" => {
                        if connected {
                            ui.horizontal(|ui| {
                                if button(ui, &pal, if syncing { "Синхронизация…" } else { "Синхронизировать" }, Btn::Primary, !syncing).clicked() {
                                    do_sync = true;
                                }
                                if button(ui, &pal, "Выйти", Btn::Ghost, true).clicked() {
                                    do_logout = true;
                                }
                            });
                        } else if let Some((code, url)) = &yandex_login_ui {
                            Frame::new()
                                .fill(mix(pal.bg, pal.accent, 0.08))
                                .corner_radius(CornerRadius::same(12))
                                .inner_margin(Margin::same(14))
                                .stroke(Stroke::new(1.0, alpha(pal.accent, 0.3)))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new("Код для входа в Яндекс").size(12.5).color(pal.text2));
                                    ui.label(RichText::new(code).size(28.0).color(mix(pal.accent, pal.text, 0.25)));
                                    ui.label(
                                        RichText::new(format!(
                                            "Откройте {}, введите код и подтвердите вход. Браузер уже открыт — это окно обновится само.",
                                            url
                                        ))
                                        .size(12.5)
                                        .color(pal.text2),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if button(ui, &pal, "Открыть страницу ещё раз", Btn::Ghost, true).clicked() {
                                            yandex_reopen = true;
                                        }
                                        if button(ui, &pal, "Отмена", Btn::Ghost, true).clicked() {
                                            yandex_cancel = true;
                                        }
                                    });
                                });
                        } else {
                            ui.horizontal(|ui| {
                                if button(ui, &pal, "Войти через Яндекс", Btn::Primary, true).clicked() {
                                    do_login = true;
                                }
                                muted(ui, &pal, "Откроется браузер и страница ya.ru/device");
                            });
                        }
                    }
                    "vk" => {
                        if connected {
                            ui.horizontal(|ui| {
                                if button(ui, &pal, if syncing { "Синхронизация…" } else { "Синхронизировать" }, Btn::Primary, !syncing).clicked() {
                                    do_sync = true;
                                }
                                if button(ui, &pal, "Выйти", Btn::Ghost, true).clicked() {
                                    do_logout = true;
                                }
                            });
                        } else {
                            ui.horizontal(|ui| {
                                if button(ui, &pal, "Открыть VK для входа", Btn::Primary, true).clicked() {
                                    do_vk_open = true;
                                }
                                muted(ui, &pal, "После входа скопируйте ссылку из адресной строки или токен и вставьте ниже.");
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.add(
                                    TextEdit::singleline(&mut self.vk_input)
                                        .password(true)
                                        .hint_text("Ссылка после входа или токен VK")
                                        .desired_width(430.0)
                                        .margin(Margin::symmetric(12, 9)),
                                );
                                if button(ui, &pal, "Подключить", Btn::Primary, true).clicked() {
                                    do_vk_connect = true;
                                }
                            });
                        }
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Client ID").size(13.0).color(pal.text2));
                            ui.add(
                                TextEdit::singleline(&mut self.spotify_input)
                                    .hint_text("Client ID приложения из Developer Dashboard")
                                    .desired_width(330.0)
                                    .margin(Margin::symmetric(12, 8)),
                            );
                            if connected {
                                if button(ui, &pal, if syncing { "Синхронизация…" } else { "Синхронизировать" }, Btn::Primary, !syncing).clicked() {
                                    do_sync = true;
                                }
                                if button(ui, &pal, "Выйти", Btn::Ghost, true).clicked() {
                                    do_logout = true;
                                }
                            } else if !spotify_logging && button(ui, &pal, "Войти через Spotify", Btn::Primary, true).clicked() {
                                do_login = true;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Redirect URI:").size(12.5).color(pal.text2));
                            ui.add(Label::new(RichText::new(api::SPOTIFY_REDIRECT).monospace().size(12.5).color(pal.accent2)).selectable(true));
                            ui.label(RichText::new("— добавьте его в настройках приложения Spotify (Edit settings → Redirect URIs).").size(12.5).color(pal.text2));
                        });
                        if spotify_logging {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                muted(ui, &pal, "Ожидаем подтверждение в браузере… Разрешите доступ — окно закроется само.");
                                if button(ui, &pal, "Отмена", Btn::Ghost, true).clicked() {
                                    spotify_cancel = true;
                                }
                            });
                        }
                        if spotify_no_premium {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Аккаунт без Spotify Premium: Spotify API может отвечать 403, и импорт не сработает. Это ограничение самого Spotify для личных приложений.")
                                    .size(12.5)
                                    .color(hex_amber()),
                            );
                        }
                    }
                }
                if let Some(msg) = &last_msg {
                    ui.add_space(6.0);
                    ui.label(RichText::new(msg).size(12.5).color(hex_red()));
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

    fn view_versions(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        let info = self.update.info.clone();
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            self.view_header(ui, "Что нового", &format!("Версия {}: коротко о том, что изменилось в Tishora", APP_VERSION));
            if let Some(info) = &info {
                Frame::new()
                    .fill(mix(pal.surface, pal.accent, 0.10))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::same(16))
                    .stroke(Stroke::new(1.0, alpha(pal.accent, 0.4)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("Доступна версия {}", info.version)).size(15.0).color(pal.text));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if button(ui, &pal, &format!("Обновить до {}", info.version), Btn::Primary, true).clicked() {
                                    self.update_dialog = true;
                                }
                            });
                        });
                        muted(ui, &pal, "Нажмите «Обновить» — Tishora скачает, проверит и установит новую версию сама.");
                    });
                gap(ui, 14.0);
            }
            for rel in CHANGELOG {
                let current = rel.version == APP_VERSION;
                Frame::new()
                    .fill(pal.surface)
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(18))
                    .stroke(Stroke::new(1.0, if current { alpha(pal.accent, 0.4) } else { pal.border }))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(rel.version).size(18.0).color(pal.text));
                            if current {
                                pill(ui, &pal, "Сейчас", true);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(rel.date).size(12.5).color(pal.text2));
                            });
                        });
                        ui.add_space(2.0);
                        ui.label(RichText::new(rel.title).size(15.5).color(mix(pal.accent, pal.text, 0.45)));
                        ui.add_space(4.0);
                        ui.label(RichText::new(rel.summary).size(13.5).color(pal.text2));
                        ui.add_space(6.0);
                        for ch in rel.changes {
                            ui.label(RichText::new(format!("•  {}", ch)).size(13.0).color(pal.text2));
                            ui.add_space(2.0);
                        }
                    });
                gap(ui, 12.0);
            }
        });
    }

    fn view_settings(&mut self, ui: &mut Ui) {
        let pal = self.pal;
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            self.view_header(ui, "Настройки", "Оформление, обновления и данные приложения");
            section_title(ui, &pal, "Оформление");
            muted(ui, &pal, "Восемь тем — выберите настроение по вкусу.");
            ui.add_space(8.0);
            let theme_list: Vec<(&'static str, &'static str)> = THEMES.to_vec();
            let card_w = ((ui.available_width() - 36.0) / 4.0).max(140.0);
            for chunk in theme_list.chunks(4) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for (id, name) in chunk {
                        let tp = theme::palette(id);
                        let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 78.0), Sense::click());
                        if !ui.is_rect_visible(rect) {
                            continue;
                        }
                        let selected = self.store.state.theme == *id;
                        let p = ui.painter().clone();
                        p.rect(
                            rect,
                            CornerRadius::same(13),
                            tp.bg,
                            Stroke::new(if selected { 2.0 } else { 1.0 }, if selected { pal.accent } else { pal.border }),
                            StrokeKind::Inside,
                        );
                        p.circle_filled(pos2(rect.left() + 24.0, rect.top() + 26.0), 9.0, tp.accent);
                        p.circle_filled(pos2(rect.left() + 46.0, rect.top() + 26.0), 9.0, tp.accent2);
                        if selected {
                            p.text(pos2(rect.right() - 16.0, rect.top() + 26.0), Align2::RIGHT_CENTER, "✓", FontId::proportional(15.0), pal.accent);
                        }
                        p.text(pos2(rect.left() + 16.0, rect.bottom() - 22.0), Align2::LEFT_CENTER, *name, FontId::proportional(14.0), tp.text);
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if resp.clicked() && !selected {
                            self.store.state.theme = id.to_string();
                            self.store.save();
                        }
                    }
                });
                ui.add_space(10.0);
            }

            gap(ui, 10.0);
            card_frame(&pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Обновления").size(16.0).color(pal.text));
                ui.add_space(2.0);
                muted(ui, &pal, &format!("Установлена версия {} (Rust, без WebView).", APP_VERSION));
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
                ui.label(RichText::new(status).size(13.5).color(pal.text));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let busy = self.update.checking;
                    if button(ui, &pal, if busy { "Проверка…" } else { "Проверить обновления" }, Btn::Primary, !busy).clicked() {
                        self.check_update_async(true);
                    }
                    if let Some(info) = self.update.info.clone() {
                        if button(ui, &pal, &format!("Обновить до {}", info.version), Btn::Ghost, true).clicked() {
                            self.update_dialog = true;
                        }
                    }
                });
            });
            gap(ui, 12.0);

            card_frame(&pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Данные").size(16.0).color(pal.text));
                ui.add_space(2.0);
                muted(ui, &pal, "Настройки, входы и библиотека хранятся локально в tishora.json. При первом запуске данные переносятся из прошлой версии автоматически, а локальные аудиофайлы снова добавляются на странице «Локальные файлы» — они никуда не загружаются.");
                ui.add_space(4.0);
                ui.add(Label::new(RichText::new(data_dir_display()).monospace().size(12.5).color(pal.accent2)).selectable(true));
                ui.add_space(8.0);
                if button(ui, &pal, "Открыть папку с данными", Btn::Ghost, true).clicked() {
                    let _ = std::process::Command::new("explorer").arg(data_dir_display()).spawn();
                }
            });
            gap(ui, 12.0);

            card_frame(&pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("О приложении").size(16.0).color(pal.text));
                ui.add_space(2.0);
                muted(ui, &pal, &format!("Tishora {} — нативный музыкальный плеер на Rust (egui), без WebView2. Яндекс Музыка, VK Музыка, Spotify и локальные файлы. Лицензия MIT.", APP_VERSION));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if button(ui, &pal, "Сайт", Btn::Ghost, true).clicked() {
                        let _ = webbrowser::open("https://qpepmep.github.io/Tishora/site/");
                    }
                    if button(ui, &pal, "GitHub", Btn::Ghost, true).clicked() {
                        let _ = webbrowser::open("https://github.com/qpepmep/Tishora");
                    }
                    if button(ui, &pal, "Выпуски", Btn::Ghost, true).clicked() {
                        let _ = webbrowser::open(UPDATE_RELEASES_URL);
                    }
                });
            });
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
                    .fill(pal.surface)
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(Margin::same(22))
                    .stroke(Stroke::new(1.0, pal.border)),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("Доступна версия {}", info.version)).size(20.0).color(pal.text));
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "Сейчас установлена {}. Обновление скачается с GitHub, проверится по размеру и sha256 и применится автоматически.",
                        APP_VERSION
                    ))
                    .size(13.0)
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
                            ui.label(RichText::new(if notes.is_empty() { "Список изменений не указан." } else { notes }).size(13.0).color(pal.text2));
                        });
                    });
                ui.add_space(12.0);
                if self.update.downloading {
                    let p = self.update_progress.load(Ordering::Relaxed);
                    let frac = if info.size > 0 { (p as f32 / info.size as f32).clamp(0.0, 1.0) } else { 0.0 };
                    ui.add(
                        ProgressBar::new(frac)
                            .desired_width(ui.available_width())
                            .fill(pal.accent)
                            .text(format!("Загрузка… {}%", (frac * 100.0).round() as u32)),
                    );
                } else if let Some(err) = self.update.download_error.clone() {
                    ui.label(RichText::new(err).size(13.0).color(hex_red()));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if button(ui, &pal, "Повторить", Btn::Primary, true).clicked() {
                            start = true;
                        }
                        if button(ui, &pal, "Позже", Btn::Ghost, true).clicked() {
                            close = true;
                        }
                        if button(ui, &pal, "Скачать вручную", Btn::Ghost, true).clicked() {
                            reopen_external = true;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        if button(ui, &pal, &format!("Обновить до {}", info.version), Btn::Primary, true).clicked() {
                            start = true;
                        }
                        if button(ui, &pal, "Позже", Btn::Ghost, true).clicked() {
                            close = true;
                        }
                        if button(ui, &pal, "Страница выпуска", Btn::Ghost, true).clicked() {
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

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((msg, _)) = self.toast.clone() else { return };
        let pal = self.pal;
        egui::Area::new(Id::new("toast"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, [-20.0, -104.0])
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(mix(pal.surface2, pal.bg, 0.25))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(16, 10))
                    .stroke(Stroke::new(1.0, pal.border))
                    .show(ui, |ui| {
                        ui.set_max_width(460.0);
                        ui.label(RichText::new(msg).size(13.5).color(pal.text));
                    });
            });
    }
}




