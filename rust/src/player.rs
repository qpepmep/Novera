//! Аудиопоток Tishora: rodio (WASAPI) + загрузка потока в кэш `%LOCALAPPDATA%\Tishora\cache`.

use crate::api;
use crate::store;
use md5::{Digest, Md5};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Stopped,
    Loading,
    Playing,
    Paused,
}

#[derive(Clone, Debug, Default)]
pub struct Playback {
    pub id: Option<String>,
    pub state: State,
    pub pos: f64,
    pub duration: f64,
    pub error: Option<String>,
    pub finished_seq: u64,
    pub output_error: Option<String>,
}

pub enum AudioCmd {
    PlayUrl { id: String, cache_key: String, url: String, volume: f32, fallback_duration: f64 },
    PlayFile { id: String, path: String, volume: f32, fallback_duration: f64 },
    Pause,
    Resume,
    Stop,
    Seek(f64),
    SetVolume(f32),
}

pub struct AudioHandle {
    pub tx: Sender<AudioCmd>,
    pub shared: Arc<Mutex<Playback>>,
}

impl AudioHandle {
    pub fn spawn() -> AudioHandle {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        let shared = Arc::new(Mutex::new(Playback::default()));
        let sh = shared.clone();
        thread::Builder::new().name("tishora-audio".into()).spawn(move || audio_loop(rx, sh)).ok();
        AudioHandle { tx, shared }
    }

    pub fn snapshot(&self) -> Playback {
        self.shared.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn send(&self, cmd: AudioCmd) {
        let _ = self.tx.send(cmd);
    }
}

fn md5_hex(input: &str) -> String {
    let mut h = Md5::new();
    h.update(input.as_bytes());
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

fn cache_file(cache_key: &str) -> PathBuf {
    store::cache_dir().join(format!("{}.mp3", md5_hex(cache_key)))
}

fn set_error(shared: &Arc<Mutex<Playback>>, msg: String) {
    if let Ok(mut g) = shared.lock() {
        g.state = State::Stopped;
        g.id = None;
        g.pos = 0.0;
        g.error = Some(msg);
    }
}

fn friendly_stream_error(raw: &str) -> String {
    if raw.starts_with("Нет связи") {
        "Не удалось загрузить поток. Проверьте подключение к интернету и повторите попытку.".into()
    } else if raw.starts_with("HTTP 403") {
        "Сервис не разрешил воспроизведение (HTTP 403). Возможно, трек доступен только по подписке.".into()
    } else if raw.starts_with("HTTP 404") {
        "Поток трека не найден (HTTP 404). Возможно, он удалён или недоступен в вашем регионе.".into()
    } else {
        format!("Не удалось загрузить трек: {}", raw)
    }
}

fn open_and_play(
    handle: &OutputStreamHandle,
    sink: &mut Option<Sink>,
    path: &PathBuf,
    fallback_duration: f64,
    volume: f32,
    shared: &Arc<Mutex<Playback>>,
) -> bool {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            set_error(shared, format!("Не удалось открыть аудиофайл: {}", e));
            return false;
        }
    };
    let decoder = match Decoder::new(BufReader::new(file)) {
        Ok(d) => d,
        Err(_) => {
            set_error(shared, "Не удалось декодировать аудио. Формат файла не поддерживается.".into());
            return false;
        }
    };
    let dur = decoder.total_duration().map(|d| d.as_secs_f64()).filter(|d| *d > 0.0).unwrap_or(fallback_duration);
    let new_sink = match Sink::try_new(handle) {
        Ok(s) => s,
        Err(e) => {
            set_error(shared, format!("Не удалось открыть звуковое устройство: {}", e));
            return false;
        }
    };
    new_sink.set_volume(volume);
    new_sink.append(decoder);
    if let Ok(mut g) = shared.lock() {
        g.state = State::Playing;
        g.pos = 0.0;
        g.duration = dur;
        g.error = None;
    }
    // Старый Sink останавливается при замене.
    *sink = Some(new_sink);
    true
}

fn audio_loop(rx: Receiver<AudioCmd>, shared: Arc<Mutex<Playback>>) {
    let (stream, handle) = match OutputStream::try_default() {
        Ok(v) => v,
        Err(e) => {
            if let Ok(mut g) = shared.lock() {
                g.output_error = Some(format!("Звуковое устройство недоступно: {}", e));
            }
            while rx.recv().is_ok() {}
            return;
        }
    };
    let _stream = stream;
    let mut sink: Option<Sink> = None;
    let mut volume: f32;

    loop {
        let cmd = match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if let Some(cmd) = cmd {
            match cmd {
                AudioCmd::PlayUrl { id, cache_key, url, volume: vol, fallback_duration } => {
                    volume = vol;
                    if let Some(s) = sink.take() {
                        s.stop();
                    }
                    if let Ok(mut g) = shared.lock() {
                        g.id = Some(id.clone());
                        g.state = State::Loading;
                        g.pos = 0.0;
                        g.duration = fallback_duration;
                        g.error = None;
                    }
                    let path = cache_file(&cache_key);
                    let valid = fs::metadata(&path).map(|m| m.len() > 20_000).unwrap_or(false);
                    if !valid {
                        let _ = fs::remove_file(&path);
                        match api::http_bytes(&url, 90) {
                            Ok(bytes) if bytes.len() > 1024 => {
                                let part = path.with_extension("mp3.part");
                                if fs::write(&part, &bytes).is_ok() && fs::rename(&part, &path).is_ok() {
                                    // файл готов
                                } else {
                                    let _ = fs::remove_file(&part);
                                    set_error(&shared, "Не удалось сохранить трек в кэш. Проверьте свободное место на диске.".into());
                                    continue;
                                }
                            }
                            Ok(_) => {
                                set_error(&shared, "Сервис вернул пустой аудиопоток. Попробуйте ещё раз.".into());
                                continue;
                            }
                            Err(e) => {
                                set_error(&shared, friendly_stream_error(&e));
                                continue;
                            }
                        }
                    }
                    open_and_play(&handle, &mut sink, &path, fallback_duration, volume, &shared);
                }
                AudioCmd::PlayFile { id, path, volume: vol, fallback_duration } => {
                    volume = vol;
                    if let Some(s) = sink.take() {
                        s.stop();
                    }
                    if let Ok(mut g) = shared.lock() {
                        g.id = Some(id);
                        g.state = State::Loading;
                        g.pos = 0.0;
                        g.duration = fallback_duration;
                        g.error = None;
                    }
                    let pb = PathBuf::from(&path);
                    if !pb.is_file() {
                        set_error(&shared, "Файл не найден. Возможно, он был перемещён или удалён.".into());
                        continue;
                    }
                    open_and_play(&handle, &mut sink, &pb, fallback_duration, volume, &shared);
                }
                AudioCmd::Pause => {
                    if let Some(s) = sink.as_ref() {
                        s.pause();
                        if let Ok(mut g) = shared.lock() {
                            if g.state == State::Playing {
                                g.state = State::Paused;
                            }
                        }
                    }
                }
                AudioCmd::Resume => {
                    if let Some(s) = sink.as_ref() {
                        s.play();
                        if let Ok(mut g) = shared.lock() {
                            if g.state == State::Paused {
                                g.state = State::Playing;
                            }
                        }
                    }
                }
                AudioCmd::Stop => {
                    if let Some(s) = sink.take() {
                        s.stop();
                    }
                    if let Ok(mut g) = shared.lock() {
                        g.state = State::Stopped;
                        g.id = None;
                        g.pos = 0.0;
                    }
                }
                AudioCmd::Seek(secs) => {
                    if let Some(s) = sink.as_ref() {
                        let target = secs.max(0.0);
                        let _ = s.try_seek(Duration::from_secs_f64(target));
                    }
                }
                AudioCmd::SetVolume(v) => {
                    volume = v;
                    if let Some(s) = sink.as_ref() {
                        s.set_volume(v);
                    }
                }
            }
        }
        // Опрос состояния воспроизведения.
        if let Some(s) = sink.as_ref() {
            let (state, _pos, duration) = {
                match shared.lock() {
                    Ok(g) => (g.state, g.pos, g.duration),
                    Err(_) => (State::Stopped, 0.0, 0.0),
                }
            };
            if state == State::Playing || state == State::Paused {
                let new_pos = s.get_pos().as_secs_f64();
                if state == State::Playing && s.empty() {
                    sink = None;
                    if let Ok(mut g) = shared.lock() {
                        g.state = State::Stopped;
                        g.id = None;
                        g.pos = duration;
                        g.finished_seq = g.finished_seq.wrapping_add(1);
                    }
                } else if let Ok(mut g) = shared.lock() {
                    g.pos = new_pos;
                    if g.duration <= 0.0 {
                        g.duration = duration;
                    }
                }
            }
        }
    }
}
