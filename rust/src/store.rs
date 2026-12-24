//! Данные Tishora: модель, сохранение в `%APPDATA%\Tishora\tishora.json` и однократная
//! миграция из профиля WebView2 (LevelDB Local Storage) прошлой версии.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_NAME: &str = "Tishora";
pub const APP_VERSION: &str = "0.2.0";
pub const UPDATE_API_URL: &str = "https://api.github.com/repos/qpepmep/Tishora/releases/latest";
pub const UPDATE_RELEASES_URL: &str = "https://github.com/qpepmep/Tishora/releases";
pub const SITE_URL: &str = "https://qpepmep.github.io/Tishora/";

pub const THEMES: [(&str, &str); 8] = [
    ("aurora", "Aurora"),
    ("nebula", "Nebula"),
    ("neon", "Neon"),
    ("vinyl", "Vinyl"),
    ("sakura", "Sakura"),
    ("cyber", "Cyber"),
    ("sunset", "Sunset"),
    ("minimal", "Minimal"),
];

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(APP_NAME);
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn local_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(APP_NAME);
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn cache_dir() -> PathBuf {
    let dir = local_dir().join("cache");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn update_dir() -> PathBuf {
    let dir = local_dir().join("update");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    data_dir().join("tishora.json")
}

// ------------------------------------------------------------------ модель

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub duration: f64,
    #[serde(default)]
    pub src: Option<String>,
    #[serde(default)]
    pub external_url: Option<String>,
    #[serde(default)]
    pub owner_id: Option<i64>,
    #[serde(default)]
    pub audio_id: Option<i64>,
    #[serde(default)]
    pub access_key: Option<String>,
    #[serde(default)]
    pub playable: Option<bool>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub year: Option<i64>,
    /// Жанр, если его вернул сервис (необязательно; «Моя волна» умеет определять жанр и без него).
    #[serde(default)]
    pub genre: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub track_ids: Vec<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub external_url: Option<String>,
    /// Служебные поля VK для загрузки треков плейлиста (в старых данных могут отсутствовать).
    #[serde(default)]
    pub pl_id: Option<i64>,
    #[serde(default)]
    pub pl_owner: Option<i64>,
    #[serde(default)]
    pub access_key: Option<String>,
    #[serde(default)]
    pub count: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct UserInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub login: String,
    #[serde(default)]
    pub id: serde_json::Value,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub product: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Принудительно использовать тёмную основу в обычном и Liquid Glass режимах.
    #[serde(default)]
    pub dark_mode: bool,
    /// Использовать полупрозрачное оформление Liquid Glass.
    #[serde(default)]
    pub liquid_glass: bool,
    /// Индекс цветового акцента Liquid Glass (0..10; 10 — «Стандарт» — акцент темы).
    #[serde(default = "default_glass_color")]
    pub glass_color: u8,
    /// Матовость Liquid Glass: 0 — прозрачнее, 100 — плотнее.
    #[serde(default = "default_glass_matte")]
    pub glass_matte: u8,
    /// Насколько заметен эффект системного размытия за стеклом.
    #[serde(default = "default_glass_blur")]
    pub glass_blur: u8,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default = "default_repeat")]
    pub repeat: String,
    #[serde(default)]
    pub liked: Vec<String>,
    #[serde(default)]
    pub queue_ids: Vec<String>,
    #[serde(default)]
    pub history: Vec<serde_json::Value>,
    #[serde(default)]
    pub visualizer: String,
    #[serde(default)]
    pub bg_anim: bool,
    /// Пресет Rotor для «Моей волны» (auto, calm, sad, fun, active или activity-*).
    #[serde(default)]
    pub wave_mood: String,
    /// Предпочтительный источник «Моей волны»: auto, yandex, vk или spotify.
    #[serde(default)]
    pub wave_provider: String,
    /// Независимый жанр двух источников волн.
    #[serde(default)]
    pub wave_yandex_genre: String,
    #[serde(default)]
    pub wave_vk_genre: String,
    /// VK Mix settings selected from the categories returned by VK.
    #[serde(default)]
    pub wave_vk_options: HashMap<String, Vec<String>>,
    /// Характер рекомендаций Rotor: default, favorite, discover или popular.
    #[serde(default)]
    pub wave_diversity: String,
    /// Язык рекомендаций Rotor: default, russian, not-russian или without-words.
    #[serde(default)]
    pub wave_language: String,
    /// Показывать текущий трек в Discord Rich Presence.
    #[serde(default)]
    pub discord_rpc: bool,
    /// Application ID приложения Discord (Client ID из Developer Portal).
    #[serde(default)]
    pub discord_client_id: String,
}

fn default_theme() -> String { "aurora".into() }
fn default_glass_color() -> u8 { 10 }
fn default_glass_matte() -> u8 { 0 }
fn default_glass_blur() -> u8 { 18 }
fn default_volume() -> f32 { 0.7 }
fn default_repeat() -> String { "off".into() }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct YandexCfg {
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_at: u64,
    #[serde(default)]
    pub connected: bool,
    #[serde(default)]
    pub proxy: String,
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub oauth: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct VkCfg {
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub proxy: String,
    /// Stable VK Mix device identity used to continue the recommendation stream.
    #[serde(default)]
    pub device_id: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyCfg {
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_at: u64,
    #[serde(default)]
    pub connected: bool,
    #[serde(default)]
    pub scope: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ProviderLib {
    #[serde(default)]
    pub user: Option<UserInfo>,
    #[serde(default)]
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub playlists: Vec<Playlist>,
    #[serde(default)]
    pub synced: Option<u64>,
    #[serde(default)]
    pub live: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Providers {
    pub yandex: YandexCfg,
    pub yandex_lib: ProviderLib,
    pub vk: VkCfg,
    pub vk_lib: ProviderLib,
    pub spotify: SpotifyCfg,
    pub spotify_lib: ProviderLib,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Store {
    pub version: u32,
    pub state: AppState,
    pub providers: Providers,
    pub local: Vec<Track>,
    pub migration_done: bool,
    #[serde(default)]
    pub yandex_device_id: String,
    #[serde(default)]
    pub crossfade: f64,
    #[serde(default)]
    pub eq: Vec<f64>,
    #[serde(default)]
    pub eq_enabled: bool,
}

impl Store {
    pub fn load_or_migrate() -> Store {
        let path = config_path();
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(mut st) = serde_json::from_str::<Store>(&text) {
                if st.version == 0 {
                    st.version = 3;
                }
                if st.yandex_device_id.is_empty() {
                    st.yandex_device_id = format!("tishora-{}", random_hex(12));
                }
                return st;
            }
        }
        let mut st = migrate_from_webview().unwrap_or_default();
        st.version = 3;
        st.migration_done = true;
        st.state.glass_color = default_glass_color();
        st.state.glass_matte = default_glass_matte();
        st.state.glass_blur = default_glass_blur();
        if st.yandex_device_id.is_empty() {
            st.yandex_device_id = format!("tishora-{}", random_hex(12));
        }
        if st.state.theme.is_empty() {
            st.state.theme = default_theme();
        }
        if st.state.repeat.is_empty() {
            st.state.repeat = default_repeat();
        }
        if st.state.volume <= 0.0 || st.state.volume > 1.5 {
            st.state.volume = default_volume();
        }
        st.save();
        st
    }

    pub fn save(&self) {
        let path = config_path();
        let tmp = path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_string_pretty(self) {
            if fs::write(&tmp, text).is_ok() {
                let _ = fs::rename(&tmp, &path);
            }
        }
    }

    pub fn is_liked(&self, id: &str) -> bool {
        self.state.liked.iter().any(|x| x == id)
    }

    pub fn toggle_liked(&mut self, id: &str) -> bool {
        if let Some(p) = self.state.liked.iter().position(|x| x == id) {
            self.state.liked.remove(p);
            false
        } else {
            self.state.liked.push(id.to_string());
            true
        }
    }

    pub fn connected_ids(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.providers.yandex.token.is_empty() && self.providers.yandex.connected {
            out.push("yandex");
        }
        if !self.providers.vk.token.is_empty() {
            out.push("vk");
        }
        if self.providers.spotify.connected
            || !self.providers.spotify.access_token.is_empty()
            || !self.providers.spotify.refresh_token.is_empty()
        {
            out.push("spotify");
        }
        out
    }

    pub fn has_connected(&self) -> bool {
        !self.connected_ids().is_empty()
    }

    /// Все треки: провайдеры (яндекс, vk, spotify) и локальные файлы.
    pub fn all_tracks(&self) -> Vec<Track> {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for t in self.providers.yandex_lib.tracks.iter()
            .chain(self.providers.vk_lib.tracks.iter())
            .chain(self.providers.spotify_lib.tracks.iter())
            .chain(self.local.iter())
        {
            if !t.id.is_empty() && seen.insert(t.id.clone()) {
                out.push(t.clone());
            }
        }
        out
    }

    pub fn find_track(&self, id: &str) -> Option<Track> {
        for t in self.providers.yandex_lib.tracks.iter()
            .chain(self.providers.vk_lib.tracks.iter())
            .chain(self.providers.spotify_lib.tracks.iter())
            .chain(self.local.iter())
        {
            if t.id == id {
                return Some(t.clone());
            }
        }
        None
    }

    /// Все плейлисты провайдеров + локальные плейлисты (если появятся).
    pub fn all_playlists(&self) -> Vec<Playlist> {
        self.providers.yandex_lib.playlists.iter()
            .chain(self.providers.vk_lib.playlists.iter())
            .chain(self.providers.spotify_lib.playlists.iter())
            .cloned()
            .collect()
    }

    pub fn playlist_tracks(&self, pl: &Playlist) -> Vec<Track> {
        let map: HashMap<&str, &Track> = self.providers.yandex_lib.tracks.iter()
            .chain(self.providers.vk_lib.tracks.iter())
            .chain(self.providers.spotify_lib.tracks.iter())
            .map(|t| (t.id.as_str(), t))
            .collect();
        pl.track_ids.iter().filter_map(|id| map.get(id.as_str()).map(|t| (*t).clone())).collect()
    }

    pub fn liked_tracks(&self) -> Vec<Track> {
        self.state.liked.iter().filter_map(|id| self.find_track(id)).collect()
    }

    pub fn provider_tracks_from(&self, provider: &str) -> Vec<Track> {
        match provider {
            "yandex" => self.providers.yandex_lib.tracks.clone(),
            "vk" => self.providers.vk_lib.tracks.clone(),
            "spotify" => self.providers.spotify_lib.tracks.clone(),
            _ => Vec::new(),
        }
    }

    pub fn lib_mut(&mut self, provider: &str) -> &mut ProviderLib {
        match provider {
            "yandex" => &mut self.providers.yandex_lib,
            "vk" => &mut self.providers.vk_lib,
            _ => &mut self.providers.spotify_lib,
        }
    }
}

pub fn random_hex(bytes: usize) -> String {
    use rand::RngCore;
    let mut buf = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{:02x}", b)).collect()
}

// ------------------------------------------------------------------ миграция из WebView2

fn migrate_from_webview() -> Option<Store> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    let mut candidates = vec![
        base.join("Tishora").join("WebView2"),
        base.join("Novera").join("WebView2"),
    ];
    // Профиль мог быть перенесён из старого имени: ищем leveldb в обоих вариантах.
    let mut map: HashMap<String, String> = HashMap::new();
    let mut found_any = false;
    for prof in candidates.drain(..) {
        let dir = prof.join("EBWebView").join("Default").join("Local Storage").join("leveldb");
        if !dir.is_dir() {
            continue;
        }
        let mut files: Vec<PathBuf> = fs::read_dir(&dir).ok()?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.extension().and_then(|s| s.to_str()).map(|e| e == "ldb" || e == "log").unwrap_or(false)
            })
            .collect();
        files.sort();
        for f in files {
            if let Ok(data) = fs::read(&f) {
                let entries = if f.extension().and_then(|s| s.to_str()) == Some("log") {
                    log_entries(&data)
                } else {
                    table_entries(&data)
                };
                for (k, v) in entries {
                    if let Some((key, val)) = decode_localstorage(&k, &v) {
                        map.insert(key, val);
                        found_any = true;
                    }
                }
            }
        }
        if found_any {
            break;
        }
    }
    if !found_any {
        return None;
    }
    let get = |name: &str| -> Option<String> {
        map.get(name).cloned().or_else(|| map.get(&format!("novera.{}", &name[7..])).cloned())
    };
    let mut st = Store::default();

    if let Some(state_raw) = get("tishora.state") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&state_raw) {
            st.state.shuffle = v.get("shuffle").and_then(|x| x.as_bool()).unwrap_or(false);
            st.state.repeat = v.get("repeat").and_then(|x| x.as_str()).unwrap_or("off").to_string();
            st.state.volume = v.get("volume").and_then(|x| x.as_f64()).unwrap_or(0.7) as f32;
            st.state.muted = v.get("muted").and_then(|x| x.as_bool()).unwrap_or(false);
            st.state.theme = v.get("theme").and_then(|x| x.as_str()).unwrap_or("aurora").to_string();
            st.state.visualizer = v.get("visualizer").and_then(|x| x.as_str()).unwrap_or("off").to_string();
            st.state.bg_anim = v.get("bgAnim").and_then(|x| x.as_bool()).unwrap_or(true);
            st.state.liked = v.get("liked").and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            st.state.queue_ids = v.get("queueIds").and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            st.state.history = v.get("history").and_then(|x| x.as_array()).cloned().unwrap_or_default();
            st.crossfade = v.get("crossfade").and_then(|x| x.as_f64()).unwrap_or(0.0);
            st.eq = v.get("eq").and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
            st.eq_enabled = v.get("eqEnabled").and_then(|x| x.as_bool()).unwrap_or(false);
        }
    }
    if let Some(dev) = get("tishora.yandex.deviceId") {
        let s = dev.trim().trim_matches('"').to_string();
        if !s.is_empty() {
            st.yandex_device_id = s;
        }
    }
    // Яндекс
    if let Some(raw) = get("tishora.provider.yandex") {
        if let Ok(mut cfg) = serde_json::from_str::<YandexCfg>(&raw) {
            if !cfg.token.is_empty() {
                cfg.connected = true;
            }
            st.providers.yandex = cfg;
        }
    }
    if let Some(raw) = get("tishora.provider.yandex.imported") {
        if let Ok(lib) = serde_json::from_str::<ProviderLib>(&raw) {
            st.providers.yandex_lib = lib;
        }
    }
    if let Some(raw) = get("tishora.provider.yandex.synced") {
        if let Ok(n) = raw.trim().trim_matches('"').parse::<u64>() {
            st.providers.yandex_lib.synced = Some(n);
        }
    }
    // VK
    if let Some(raw) = get("tishora.provider.vk") {
        if let Ok(cfg) = serde_json::from_str::<VkCfg>(&raw) {
            st.providers.vk = cfg;
        }
    }
    if let Some(raw) = get("tishora.provider.vk.imported") {
        if let Ok(lib) = serde_json::from_str::<ProviderLib>(&raw) {
            st.providers.vk_lib = lib;
        }
    }
    if let Some(raw) = get("tishora.provider.vk.synced") {
        if let Ok(n) = raw.trim().trim_matches('"').parse::<u64>() {
            st.providers.vk_lib.synced = Some(n);
        }
    }
    // Spotify
    if let Some(raw) = get("tishora.provider.spotify") {
        if let Ok(cfg) = serde_json::from_str::<SpotifyCfg>(&raw) {
            st.providers.spotify = cfg;
        }
    }
    if let Some(raw) = get("tishora.provider.spotify.imported") {
        if let Ok(lib) = serde_json::from_str::<ProviderLib>(&raw) {
            st.providers.spotify_lib = lib;
        }
    }
    if let Some(raw) = get("tishora.provider.spotify.synced") {
        if let Ok(n) = raw.trim().trim_matches('"').parse::<u64>() {
            st.providers.spotify_lib.synced = Some(n);
        }
    }
    if st.providers.yandex.connected || !st.providers.vk.token.is_empty()
        || st.providers.spotify.connected || !st.state.liked.is_empty()
        || !st.providers.yandex_lib.tracks.is_empty() || !st.providers.vk_lib.tracks.is_empty()
    {
        Some(st)
    } else {
        None
    }
}

// ---- LevelDB Local Storage: ключ `_origin\0<enc><key>`, значение `<enc><value>`

fn decode_localstorage(k: &[u8], v: &[u8]) -> Option<(String, String)> {
    let nul = k.iter().position(|&b| b == 0)?;
    if k[0] != b'_' {
        return None;
    }
    let rest = &k[nul + 1..];
    if rest.is_empty() {
        return None;
    }
    let mut key = decode_storage_str(&rest[1..]);
    // Отрезаем служебный хвост LevelDB (8 байт sequence/type), если он попал в ключ.
    if let Some(pos) = key.find(|c: char| (c as u32) < 0x20) {
        key.truncate(pos);
    }
    if !(key.starts_with("tishora.") || key.starts_with("novera.")) {
        return None;
    }
    if v.is_empty() {
        return Some((key, String::new()));
    }
    Some((key, decode_storage_str(&v[1..])))
}

fn decode_storage_str(b: &[u8]) -> String {
    let utf16 = b.len() >= 4 && b.len() % 2 == 0
        && b.chunks(2).take(12).filter(|c| c[1] == 0 && c[0] != 0).count() >= 3;
    if utf16 {
        let units: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(b).into_owned()
    }
}

fn read_varint(b: &[u8], i: &mut usize) -> Option<u64> {
    let mut r: u64 = 0;
    let mut shift = 0;
    loop {
        let c = *b.get(*i)?;
        *i += 1;
        r |= ((c & 0x7f) as u64) << shift;
        if c < 0x80 {
            return Some(r);
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
}

// ---- SSTable (.ldb): блоки Snappy, index-блок, записи с общими префиксами ключей

fn table_entries(d: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    if d.len() < 48 {
        return out;
    }
    let footer = &d[d.len() - 48..];
    let magic = u64::from_le_bytes(footer[40..48].try_into().unwrap_or([0; 8]));
    if magic != 0xdb47_7524_8b80_fb57 {
        return out;
    }
    let mut i = 0usize;
    let mo = match read_varint(footer, &mut i) { Some(v) => v as usize, None => return out };
    let _ms = match read_varint(footer, &mut i) { Some(v) => v as usize, None => return out };
    let io = match read_varint(footer, &mut i) { Some(v) => v as usize, None => return out };
    let isz = match read_varint(footer, &mut i) { Some(v) => v as usize, None => return out };
    let _ = mo;
    let index = match read_block(d, io, isz) { Some(b) => b, None => return out };
    for (_, handle) in block_entries(&index) {
        let mut j = 0usize;
        let off = match read_varint(&handle, &mut j) { Some(v) => v as usize, None => continue };
        let size = match read_varint(&handle, &mut j) { Some(v) => v as usize, None => continue };
        if let Some(blk) = read_block(d, off, size) {
            out.extend(block_entries(&blk));
        }
    }
    out
}

fn read_block(d: &[u8], off: usize, size: usize) -> Option<Vec<u8>> {
    let raw = d.get(off..off.checked_add(size)?)?;
    let ctype = *d.get(off + size)?;
    match ctype {
        0 => Some(raw.to_vec()),
        1 => snap::raw::Decoder::new().decompress_vec(raw).ok(),
        _ => None,
    }
}

fn block_entries(block: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    if block.len() < 4 {
        return out;
    }
    let num = u32::from_le_bytes(block[block.len() - 4..].try_into().unwrap_or([0; 4])) as usize;
    let Some(end) = block.len().checked_sub(4 + 4 * num) else { return out };
    let mut i = 0usize;
    let mut key: Vec<u8> = Vec::new();
    while i < end {
        let shared = match read_varint(block, &mut i) { Some(v) => v as usize, None => break };
        let non_shared = match read_varint(block, &mut i) { Some(v) => v as usize, None => break };
        let vlen = match read_varint(block, &mut i) { Some(v) => v as usize, None => break };
        if shared > key.len() || i + non_shared + vlen > block.len() {
            break;
        }
        key.truncate(shared);
        key.extend_from_slice(&block[i..i + non_shared]);
        i += non_shared;
        let val = block[i..i + vlen].to_vec();
        i += vlen;
        out.push((key.clone(), val));
    }
    out
}

// ---- Write-Ahead Log (.log): физические записи по 32 КБ + WriteBatch

fn log_entries(d: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut buf: Vec<u8> = Vec::new();
    while pos + 7 <= d.len() {
        let block_off = pos % 32768;
        if block_off > 32768 - 7 {
            pos += 32768 - block_off;
            continue;
        }
        let len = u16::from_le_bytes([d[pos + 4], d[pos + 5]]) as usize;
        let typ = d[pos + 6];
        pos += 7;
        if typ == 0 {
            pos += (32768 - (pos % 32768)) % 32768;
            continue;
        }
        if pos + len > d.len() {
            break;
        }
        let frag = &d[pos..pos + len];
        pos += len;
        match typ {
            1 => process_batch(frag, &mut out),
            2 => {
                buf.clear();
                buf.extend_from_slice(frag);
            }
            3 => buf.extend_from_slice(frag),
            4 => {
                buf.extend_from_slice(frag);
                process_batch(&buf, &mut out);
                buf.clear();
            }
            _ => {}
        }
    }
    out
}

fn process_batch(b: &[u8], out: &mut Vec<(Vec<u8>, Vec<u8>)>) {
    if b.len() < 12 {
        return;
    }
    let count = u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as usize;
    let mut i = 12usize;
    for _ in 0..count {
        let Some(&typ) = b.get(i) else { break };
        i += 1;
        let klen = match read_varint(b, &mut i) { Some(v) => v as usize, None => break };
        if i + klen > b.len() {
            break;
        }
        let key = b[i..i + klen].to_vec();
        i += klen;
        if typ == 1 {
            let vlen = match read_varint(b, &mut i) { Some(v) => v as usize, None => break };
            if i + vlen > b.len() {
                break;
            }
            out.push((key, b[i..i + vlen].to_vec()));
            i += vlen;
        }
    }
}

/// Путь к папке данных (для настроек).
pub fn data_dir_display() -> String {
    data_dir().to_string_lossy().into_owned()
}

/// Удаляет устаревшие файлы после обновления (`Tishora.exe.old`).
pub fn cleanup_old_exe() {
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("exe.old");
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
    if let Ok(dir) = fs::read_dir(update_dir()) {
        for e in dir.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("part") {
                let _ = fs::remove_file(p);
            }
        }
    }
}

#[allow(dead_code)]
pub fn _unused(_p: &Path) {}
