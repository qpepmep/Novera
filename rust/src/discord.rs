//! Discord Rich Presence через локальный IPC (named pipe).
//!
//! Соединение и обновления идут в отдельном потоке: если Discord не запущен,
//! закрылся или отклонил Application ID, плеер продолжает работать без задержек.
//! Настройка Client ID хранится в `AppState`; сам Client ID — это Application ID
//! приложения из Discord Developer Portal.

use crate::player::State as PlayState;
use crate::store::{now_ms, Track};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::io::AsRawHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::Pipes::PeekNamedPipe;

/// Application ID приложения «Tishora Media» из Discord Developer Portal.
pub const DEFAULT_CLIENT_ID: &str = "1585588773876539434";

const MAX_TEXT_BYTES: usize = 128;
const MAX_URL_BYTES: usize = 512;
const TICK: Duration = Duration::from_millis(150);
const MIN_SEND_INTERVAL: Duration = Duration::from_millis(1200);
/// Discord ограничивает SET_ACTIVITY пятью обновлениями за 20 секунд.
const RATE_WINDOW: Duration = Duration::from_secs(20);
const RATE_MAX_UPDATES: usize = 5;
const RETRY_AFTER_ERROR: Duration = Duration::from_secs(10);
const CONNECT_RETRY: Duration = Duration::from_secs(4);

#[derive(Clone, Debug, Default)]
pub struct Shared {
    pub enabled: bool,
    pub client_id: String,
    pub track: Option<Track>,
    pub state: PlayState,
    pub pos: f64,
    pub duration: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Disabled,
    MissingClientId,
    InvalidClientId,
    Connecting,
    DiscordNotRunning,
    /// Подключение есть, но сейчас ничего не воспроизводится.
    Idle,
    /// Подключение есть, статус трека отправлен.
    Connected,
    /// Discord отклонил Client ID или payload.
    Rejected(String),
    Error(String),
}

impl Status {
    pub fn text_ru(&self) -> String {
        match self {
            Status::Disabled => "Выключено".into(),
            Status::MissingClientId => "Укажите Application ID приложения Discord".into(),
            Status::InvalidClientId => "Application ID должен быть числом из 15–25 цифр".into(),
            Status::Connecting => "Подключаемся к Discord…".into(),
            Status::DiscordNotRunning => "Discord не запущен — подключимся автоматически".into(),
            Status::Idle => "Подключено · ничего не воспроизводится".into(),
            Status::Connected => "Подключено · статус обновляется".into(),
            Status::Rejected(msg) => format!("Discord отклонил запрос: {}", msg),
            Status::Error(msg) => format!("Ошибка подключения: {}", msg),
        }
    }

    pub fn is_connected(&self) -> bool {
        matches!(self, Status::Idle | Status::Connected)
    }

    pub fn is_problem(&self) -> bool {
        matches!(self, Status::Rejected(_) | Status::Error(_))
    }
}

pub struct DiscordRpc {
    shared: Arc<Mutex<Shared>>,
    status: Arc<Mutex<Status>>,
    stop: Arc<AtomicBool>,
    _join: Option<JoinHandle<()>>,
}

impl DiscordRpc {
    pub fn spawn() -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let status = Arc::new(Mutex::new(Status::Disabled));
        let stop = Arc::new(AtomicBool::new(false));
        let sh = shared.clone();
        let st = status.clone();
        let sp = stop.clone();
        let join = thread::Builder::new()
            .name("tishora-discord".into())
            .spawn(move || worker_loop(sh, st, sp))
            .ok();
        DiscordRpc {
            shared,
            status,
            stop,
            _join: join,
        }
    }

    /// Передаёт фоновому потоку актуальный снимок состояния плеера.
    pub fn set(&self, snapshot: Shared) {
        if let Ok(mut g) = self.shared.lock() {
            *g = snapshot;
        }
    }

    pub fn status(&self) -> Status {
        self.status.lock().map(|g| g.clone()).unwrap_or(Status::Disabled)
    }
}

impl Drop for DiscordRpc {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

// ------------------------------------------------------------------ протокол

struct Connection {
    file: File,
    pending: Vec<u8>,
    queue: VecDeque<Value>,
    client_id: String,
}

impl Connection {
    fn write_frame(&mut self, opcode: u32, payload: &Value) -> Result<(), String> {
        let text = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
        let mut frame = Vec::with_capacity(8 + text.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&(text.len() as u32).to_le_bytes());
        frame.extend_from_slice(&text);
        self.file.write_all(&frame).map_err(|e| e.to_string())?;
        self.file.flush().map_err(|e| e.to_string())
    }

    /// Читает из named pipe только уже доступные байты, чтобы никогда не
    /// блокировать фоновый поток ожиданием ответа Discord.
    fn pump(&mut self) -> Result<(), String> {
        loop {
            self.parse_pending();
            let mut available: u32 = 0;
            let ok = unsafe {
                PeekNamedPipe(
                    self.file.as_raw_handle() as HANDLE,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    &mut available,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                // Discord может прислать CLOSE-кадр и сразу закрыть pipe:
                // сначала отдаём то, что уже прочитали, и только потом ошибку.
                if self.queue.is_empty() {
                    return Err("Discord закрыл подключение".into());
                }
                break;
            }
            if available == 0 {
                break;
            }
            let want = (available as usize).min(64 * 1024).max(8);
            let mut buf = vec![0u8; want];
            let n = self.file.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                return Err("Discord закрыл подключение".into());
            }
            self.pending.extend_from_slice(&buf[..n]);
        }
        Ok(())
    }

    fn parse_pending(&mut self) {
        while self.pending.len() >= 8 {
            let opcode = u32::from_le_bytes(self.pending[0..4].try_into().unwrap_or([0; 4]));
            let len = u32::from_le_bytes(self.pending[4..8].try_into().unwrap_or([0; 4])) as usize;
            if len > 1_048_576 {
                self.pending.clear();
                break;
            }
            if self.pending.len() < 8 + len {
                break;
            }
            let body: Vec<u8> = self.pending[8..8 + len].to_vec();
            self.pending.drain(..8 + len);
            // opcode 1 — FRAME (ответ/событие), opcode 2 — CLOSE с причиной
            // (например, {"code":4000,"message":"Invalid Client ID"}).
            if opcode == 1 || opcode == 2 {
                if let Ok(value) = serde_json::from_slice::<Value>(&body) {
                    self.queue.push_back(value);
                }
            }
        }
    }

    fn next_message(&mut self) -> Result<Option<Value>, String> {
        if let Some(value) = self.queue.pop_front() {
            return Ok(Some(value));
        }
        self.pump()?;
        Ok(self.queue.pop_front())
    }

    fn wait_message(&mut self, timeout: Duration) -> Result<Option<Value>, String> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(value) = self.next_message()? {
                return Ok(Some(value));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(Duration::from_millis(15));
        }
    }

    fn drain(&mut self) -> Result<Vec<Value>, String> {
        self.pump()?;
        let mut out = Vec::new();
        while let Some(value) = self.queue.pop_front() {
            out.push(value);
        }
        Ok(out)
    }
}

enum ConnectError {
    NotRunning,
    InvalidClientId,
    Rejected(String),
    Other(String),
}

fn open_pipe() -> Option<File> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{}", i);
        if let Ok(file) = OpenOptions::new().read(true).write(true).open(&path) {
            return Some(file);
        }
    }
    None
}

fn connect(client_id: &str) -> Result<Connection, ConnectError> {
    let file = open_pipe().ok_or(ConnectError::NotRunning)?;
    let mut conn = Connection {
        file,
        pending: Vec::new(),
        queue: VecDeque::new(),
        client_id: client_id.to_string(),
    };
    conn.write_frame(0, &json!({ "v": 1, "client_id": client_id }))
        .map_err(ConnectError::Other)?;
    match conn.wait_message(Duration::from_secs(3)) {
        Ok(Some(value)) => {
            if let Some(code) = value.get("code").and_then(Value::as_i64) {
                let message = value
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("ошибка подключения");
                if code == 4000 {
                    return Err(ConnectError::InvalidClientId);
                }
                return Err(ConnectError::Rejected(format!("{} (код {})", message, code)));
            }
            Ok(conn)
        }
        Ok(None) => Err(ConnectError::Other("Discord не ответил на подключение".into())),
        Err(e) => Err(ConnectError::Other(e)),
    }
}

enum SendError {
    Disconnected,
    Rejected(String),
}

fn set_activity(conn: &mut Connection, activity: Option<Value>, nonce: &mut u64) -> Result<(), SendError> {
    *nonce = nonce.wrapping_add(1);
    let payload = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": activity,
        },
        "nonce": format!("tishora-{}-{}", std::process::id(), nonce),
    });
    conn.write_frame(1, &payload).map_err(|_| SendError::Disconnected)?;
    // Ждём ответ недолго: подтверждение нужно, чтобы поймать ошибку payload
    // или разрыв соединения, но задержка не должна копиться в фоновом потоке.
    let deadline = Instant::now() + Duration::from_millis(700);
    loop {
        match conn.next_message() {
            Ok(Some(value)) => {
                if let Some(code) = value.get("code").and_then(Value::as_i64) {
                    let message = value
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("Discord отклонил статус");
                    return Err(SendError::Rejected(format!("{} (код {})", message, code)));
                }
                if value.get("cmd").and_then(Value::as_str) == Some("SET_ACTIVITY") {
                    return Ok(());
                }
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return Err(SendError::Disconnected),
        }
    }
}

// ------------------------------------------------------------------ presence

pub fn is_valid_client_id(raw: &str) -> bool {
    let id = raw.trim();
    (15..=25).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

/// Сохранённый пользователем ID или встроенный Application ID Tishora Media.
pub fn effective_client_id(raw: &str) -> String {
    let id = raw.trim();
    if id.is_empty() {
        DEFAULT_CLIENT_ID.to_string()
    } else {
        id.to_string()
    }
}

/// Обрезает строку до `max` байт по границе UTF-8, добавляя многоточие.
fn clip(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.len() <= max {
        return text.to_string();
    }
    let ellipsis = '…';
    let budget = max.saturating_sub(ellipsis.len_utf8());
    let mut end = budget;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = text[..end].trim_end().to_string();
    out.push(ellipsis);
    out
}

fn safe_button_url(url: &str) -> Option<String> {
    let url = url.trim();
    if url.len() > MAX_URL_BYTES {
        return None;
    }
    if url.starts_with("https://") || url.starts_with("http://") {
        Some(url.to_string())
    } else {
        None
    }
}

#[derive(Clone, PartialEq, Eq)]
struct ActivityKey {
    id: String,
    title: String,
    artist: String,
    album: String,
    url: Option<String>,
    paused: bool,
    duration_ms: i64,
}

impl ActivityKey {
    fn new(track: &Track, paused: bool, duration: f64) -> Self {
        ActivityKey {
            id: track.id.clone(),
            title: track.title.trim().to_string(),
            artist: track.artist.trim().to_string(),
            album: track.album.trim().to_string(),
            url: track.external_url.as_deref().and_then(safe_button_url),
            paused,
            duration_ms: if duration.is_finite() && duration > 0.0 {
                (duration * 1000.0).round() as i64
            } else {
                0
            },
        }
    }
}

fn build_activity(track: &Track, paused: bool, pos: f64, duration: f64, now: u64) -> Value {
    let title = track.title.trim();
    let details = if title.is_empty() {
        "Tishora".to_string()
    } else {
        clip(title, MAX_TEXT_BYTES)
    };
    let artist_album = [track.artist.trim(), track.album.trim()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let state_text = if paused {
        if artist_album.is_empty() {
            "Пауза".to_string()
        } else {
            clip(&format!("Пауза · {}", artist_album), MAX_TEXT_BYTES)
        }
    } else if artist_album.is_empty() {
        "Tishora".to_string()
    } else {
        clip(&artist_album, MAX_TEXT_BYTES)
    };

    // type 2 — «Listening to»: для музыки Discord показывает прогресс-бар,
    // если переданы start и end.
    let mut activity = json!({
        "type": 2,
        "details": details,
        "state": state_text,
        "instance": false,
    });
    if !paused {
        let pos = if pos.is_finite() { pos.max(0.0) } else { 0.0 };
        let start = now as i64 - (pos * 1000.0).round() as i64;
        let mut timestamps = json!({ "start": start });
        if duration.is_finite() && duration > 0.0 {
            let end = start + (duration * 1000.0).round() as i64;
            if end > now as i64 {
                timestamps["end"] = json!(end);
            }
        }
        activity["timestamps"] = timestamps;
    }
    if let Some(url) = track.external_url.as_deref().and_then(safe_button_url) {
        activity["buttons"] = json!([{ "label": "Открыть трек", "url": url }]);
    }
    activity
}

// ------------------------------------------------------------------ фоновый поток

fn set_status(target: &Arc<Mutex<Status>>, next: Status) {
    if let Ok(mut g) = target.lock() {
        if *g != next {
            *g = next;
        }
    }
}

/// Скользящее окно отправок: не больше пяти SET_ACTIVITY за 20 секунд,
/// чтобы быстрое переключение треков не приводило к отказу Discord.
fn rate_allows(history: &mut VecDeque<Instant>, now: Instant) -> bool {
    while let Some(&sent) = history.front() {
        if now.saturating_duration_since(sent) >= RATE_WINDOW {
            history.pop_front();
        } else {
            break;
        }
    }
    history.len() < RATE_MAX_UPDATES
}

fn worker_loop(shared: Arc<Mutex<Shared>>, status: Arc<Mutex<Status>>, stop: Arc<AtomicBool>) {
    let mut conn: Option<Connection> = None;
    let mut last_key: Option<ActivityKey> = None;
    // true, когда Discord подтвердил текущий activity (или мы его только что
    // отправили) и перед новым обновлением нужно очистить/заменить статус.
    let mut activity_sent = false;
    let mut last_sent_pos = 0.0f64;
    let mut last_sent_at: Option<Instant> = None;
    let mut last_sent_playing = false;
    let mut last_send_at: Option<Instant> = None;
    let mut next_connect = Instant::now();
    let mut last_client_id = String::new();
    let mut nonce = 0u64;
    let mut send_times: VecDeque<Instant> = VecDeque::new();
    let mut first_tick = true;

    while !stop.load(Ordering::Relaxed) {
        if !first_tick {
            thread::sleep(TICK);
        }
        first_tick = false;

        let snap = shared.lock().map(|g| g.clone()).unwrap_or_default();
        let client_id = effective_client_id(&snap.client_id);
        let enabled = snap.enabled;
        let valid_id = is_valid_client_id(&client_id);

        if !enabled || !valid_id {
            if let Some(mut c) = conn.take() {
                if activity_sent {
                    let _ = set_activity(&mut c, None, &mut nonce);
                }
            }
            activity_sent = false;
            last_key = None;
            last_sent_at = None;
            last_sent_playing = false;
            last_send_at = None;
            next_connect = Instant::now();
            let next = if !enabled {
                Status::Disabled
            } else if client_id.is_empty() {
                Status::MissingClientId
            } else {
                Status::InvalidClientId
            };
            set_status(&status, next);
            continue;
        }

        // Сменился Application ID — старое соединение больше не подходит.
        if conn.as_ref().map(|c| c.client_id != client_id).unwrap_or(false) {
            if let Some(mut c) = conn.take() {
                if activity_sent {
                    let _ = set_activity(&mut c, None, &mut nonce);
                }
            }
            activity_sent = false;
            last_key = None;
            last_sent_at = None;
            last_sent_playing = false;
            last_send_at = None;
            next_connect = Instant::now();
        }
        // Новый Application ID пробуем сразу, не дожидаясь паузы после
        // предыдущей неудачной попытки со старым ID.
        if last_client_id != client_id {
            last_client_id = client_id.clone();
            next_connect = Instant::now();
        }

        if conn.is_none() {
            if Instant::now() < next_connect {
                continue;
            }
            set_status(&status, Status::Connecting);
            match connect(&client_id) {
                Ok(c) => {
                    conn = Some(c);
                    activity_sent = false;
                    last_key = None;
                    last_sent_at = None;
                    last_send_at = None;
                }
                Err(ConnectError::NotRunning) => {
                    set_status(&status, Status::DiscordNotRunning);
                    next_connect = Instant::now() + CONNECT_RETRY;
                    continue;
                }
                Err(ConnectError::InvalidClientId) => {
                    set_status(&status, Status::InvalidClientId);
                    next_connect = Instant::now() + RETRY_AFTER_ERROR;
                    continue;
                }
                Err(ConnectError::Rejected(msg)) => {
                    set_status(&status, Status::Rejected(msg));
                    next_connect = Instant::now() + RETRY_AFTER_ERROR;
                    continue;
                }
                Err(ConnectError::Other(msg)) => {
                    set_status(&status, Status::Error(msg));
                    next_connect = Instant::now() + CONNECT_RETRY;
                    continue;
                }
            }
        }

        // Забираем накопившиеся ответы/события; ошибка чтения означает разрыв.
        if let Some(c) = conn.as_mut() {
            match c.drain() {
                Ok(messages) => {
                    let mut rejected: Option<String> = None;
                    for message in messages {
                        if let Some(code) = message.get("code").and_then(Value::as_i64) {
                            let text = message
                                .get("message")
                                .and_then(Value::as_str)
                                .unwrap_or("ошибка Discord");
                            rejected = Some(format!("{} (код {})", text, code));
                        }
                    }
                    if let Some(msg) = rejected {
                        conn = None;
                        activity_sent = false;
                        last_key = None;
                        set_status(&status, Status::Rejected(msg));
                        next_connect = Instant::now() + RETRY_AFTER_ERROR;
                        continue;
                    }
                }
                Err(_) => {
                    conn = None;
                    activity_sent = false;
                    last_key = None;
                    set_status(&status, Status::DiscordNotRunning);
                    next_connect = Instant::now() + Duration::from_secs(2);
                    continue;
                }
            }
        }

        let active_track = if matches!(snap.state, PlayState::Playing | PlayState::Paused) {
            snap.track.as_ref()
        } else {
            None
        };

        let Some(track) = active_track else {
            // Ничего не играет: убираем статус из профиля, но соединение оставляем,
            // чтобы следующий трек появился без задержки на переподключение.
            if activity_sent {
                if let Some(t) = last_send_at {
                    if t.elapsed() < MIN_SEND_INTERVAL {
                        continue;
                    }
                }
                if !rate_allows(&mut send_times, Instant::now()) {
                    continue;
                }
                if let Some(c) = conn.as_mut() {
                    send_times.push_back(Instant::now());
                    match set_activity(c, None, &mut nonce) {
                        Ok(()) => {
                            activity_sent = false;
                            last_key = None;
                            last_sent_at = None;
                            last_sent_playing = false;
                            last_send_at = Some(Instant::now());
                            set_status(&status, Status::Idle);
                        }
                        Err(SendError::Disconnected) => {
                            conn = None;
                            activity_sent = false;
                            last_key = None;
                            set_status(&status, Status::DiscordNotRunning);
                            next_connect = Instant::now() + Duration::from_secs(2);
                        }
                        Err(SendError::Rejected(msg)) => {
                            last_send_at = Some(Instant::now());
                            set_status(&status, Status::Rejected(msg));
                        }
                    }
                }
            } else {
                set_status(&status, Status::Idle);
            }
            continue;
        };

        let paused = snap.state == PlayState::Paused;
        let key = ActivityKey::new(track, paused, snap.duration);
        let changed = last_key.as_ref() != Some(&key);
        // Пользователь перемотал трек или включил повтор — таймер нужно пересчитать.
        let seeked = activity_sent
            && !changed
            && last_sent_playing
            && !paused
            && last_sent_at
                .map(|sent| {
                    let expected = last_sent_pos + sent.elapsed().as_secs_f64();
                    (snap.pos - expected).abs() > 1.5
                })
                .unwrap_or(false);
        let retry_due = !activity_sent
            && last_send_at
                .map(|t| t.elapsed() >= RETRY_AFTER_ERROR)
                .unwrap_or(true);
        let should_send = if activity_sent {
            changed || seeked
        } else {
            changed || retry_due
        };
        if !should_send {
            if activity_sent {
                set_status(&status, Status::Connected);
            }
            continue;
        }
        if let Some(t) = last_send_at {
            if t.elapsed() < MIN_SEND_INTERVAL {
                continue;
            }
        }
        if !rate_allows(&mut send_times, Instant::now()) {
            continue;
        }

        let activity = build_activity(track, paused, snap.pos, snap.duration, now_ms());
        if let Some(c) = conn.as_mut() {
            send_times.push_back(Instant::now());
            match set_activity(c, Some(activity), &mut nonce) {
                Ok(()) => {
                    activity_sent = true;
                    last_key = Some(key);
                    last_sent_pos = snap.pos;
                    last_sent_at = Some(Instant::now());
                    last_sent_playing = !paused;
                    last_send_at = Some(Instant::now());
                    set_status(&status, Status::Connected);
                }
                Err(SendError::Disconnected) => {
                    conn = None;
                    activity_sent = false;
                    last_key = None;
                    set_status(&status, Status::DiscordNotRunning);
                    next_connect = Instant::now() + Duration::from_secs(2);
                }
                Err(SendError::Rejected(msg)) => {
                    activity_sent = false;
                    last_key = Some(key);
                    last_sent_pos = snap.pos;
                    last_sent_at = Some(Instant::now());
                    last_sent_playing = !paused;
                    last_send_at = Some(Instant::now());
                    set_status(&status, Status::Rejected(msg));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_track() -> Track {
        Track {
            id: "yandex:1".into(),
            provider: "yandex".into(),
            title: "Ночной город".into(),
            artist: "Исполнитель".into(),
            album: "Альбом".into(),
            duration: 210.0,
            external_url: Some("https://music.yandex.ru/track/1".into()),
            ..Default::default()
        }
    }

    #[test]
    fn client_id_validation() {
        assert!(is_valid_client_id("123456789012345678"));
        assert!(!is_valid_client_id("12345"));
        assert!(!is_valid_client_id("12345678901234567a"));
        assert!(!is_valid_client_id(""));
    }

    #[test]
    fn effective_client_id_defaults_to_tishora_media() {
        assert_eq!(effective_client_id(""), DEFAULT_CLIENT_ID);
        assert_eq!(effective_client_id("   "), DEFAULT_CLIENT_ID);
        assert_eq!(effective_client_id(" 123456789012345678 "), "123456789012345678");
        assert!(is_valid_client_id(DEFAULT_CLIENT_ID));
    }

    #[test]
    fn clip_respects_byte_limit_and_utf8() {
        let long = "Очень длинное название трека ".repeat(20);
        let cut = clip(&long, MAX_TEXT_BYTES);
        assert!(cut.len() <= MAX_TEXT_BYTES);
        assert!(cut.ends_with('…'));
        assert_eq!(clip("  Коротко  ", MAX_TEXT_BYTES), "Коротко");
    }

    #[test]
    fn playing_activity_has_timestamps_and_button() {
        let track = sample_track();
        let activity = build_activity(&track, false, 30.0, 210.0, 1_000_000);
        assert_eq!(activity["type"], 2);
        assert_eq!(activity["details"], "Ночной город");
        assert_eq!(activity["state"], "Исполнитель · Альбом");
        assert_eq!(activity["timestamps"]["start"], 1_000_000i64 - 30_000);
        assert_eq!(activity["timestamps"]["end"], 1_000_000i64 - 30_000 + 210_000);
        assert_eq!(activity["buttons"][0]["url"], "https://music.yandex.ru/track/1");
    }

    #[test]
    fn paused_activity_has_no_timestamps_and_marks_pause() {
        let track = sample_track();
        let activity = build_activity(&track, true, 30.0, 210.0, 1_000_000);
        assert!(activity.get("timestamps").is_none());
        assert_eq!(activity["state"], "Пауза · Исполнитель · Альбом");
    }

    #[test]
    fn non_http_url_is_not_exposed_as_button() {
        let mut track = sample_track();
        track.external_url = Some("javascript:alert(1)".into());
        let activity = build_activity(&track, false, 0.0, 0.0, 0);
        assert!(activity.get("buttons").is_none());
    }

    #[test]
    #[ignore = "requires a running Discord client"]
    fn live_worker_reports_invalid_id_and_disables() {
        let rpc = DiscordRpc::spawn();
        rpc.set(Shared {
            enabled: true,
            client_id: "123456789012345678".into(),
            ..Default::default()
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let s = rpc.status();
            if matches!(s, Status::InvalidClientId) {
                break;
            }
            assert!(Instant::now() < deadline, "unexpected status: {:?}", s);
            thread::sleep(Duration::from_millis(50));
        }
        rpc.set(Shared::default());
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if rpc.status() == Status::Disabled {
                break;
            }
            assert!(Instant::now() < deadline, "worker did not become disabled: {:?}", rpc.status());
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn wait_for_status(rpc: &DiscordRpc, timeout: Duration, wanted: impl Fn(&Status) -> bool) -> Status {
        let deadline = Instant::now() + timeout;
        loop {
            let status = rpc.status();
            if wanted(&status) {
                return status;
            }
            assert!(Instant::now() < deadline, "timeout waiting for Discord status, last: {:?}", status);
            thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    #[ignore = "connects to the running Discord client"]
    fn live_tishora_media_presence_roundtrip() {
        let rpc = DiscordRpc::spawn();
        let track = Track {
            id: "test:rpc".into(),
            provider: "local".into(),
            title: "Tishora Media".into(),
            artist: "Rich Presence test".into(),
            ..Default::default()
        };
        rpc.set(Shared {
            enabled: true,
            client_id: String::new(),
            track: Some(track),
            state: PlayState::Playing,
            pos: 12.0,
            duration: 210.0,
        });
        wait_for_status(&rpc, Duration::from_secs(8), |s| *s == Status::Connected);
        rpc.set(Shared {
            enabled: true,
            client_id: String::new(),
            track: None,
            state: PlayState::Stopped,
            pos: 0.0,
            duration: 0.0,
        });
        wait_for_status(&rpc, Duration::from_secs(4), |s| *s == Status::Idle);
        rpc.set(Shared::default());
        wait_for_status(&rpc, Duration::from_secs(4), |s| *s == Status::Disabled);
    }

    #[test]
    #[ignore = "requires a running Discord client"]
    fn live_handshake_with_invalid_client_id() {
        match connect("123456789012345678") {
            Err(ConnectError::InvalidClientId) => {}
            Err(ConnectError::Rejected(msg)) => assert!(msg.contains("Invalid Client ID")),
            Err(ConnectError::NotRunning) => eprintln!("Discord is not running; skipping live check"),
            Err(ConnectError::Other(msg)) => panic!("unexpected IPC error: {}", msg),
            Ok(_) => panic!("invalid client id was accepted"),
        }
    }
}
