//! Tishora 0.1.7 — нативный музыкальный плеер на Rust (egui/eframe, без WebView).
//!
//! Режимы запуска:
//!   Tishora.exe                         — обычный запуск
//!   Tishora.exe --after-update [--wait-pid N] — запуск после обновления (ждёт выхода старого процесса)
//!   Tishora.exe --apply-update <путь> [--wait-pid N] — замена exe на месте, если старая копия ещё работает

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod discord;
mod player;
mod store;
mod theme;
mod ui;
mod wave;

use std::time::Duration;

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

fn wait_pid(pid: u32, max_wait: Duration) {
    if pid == 0 {
        return;
    }
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};
    const SYNCHRONIZE: u32 = 0x0010_0000;
    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            let _ = WaitForSingleObject(h, max_wait.as_millis() as u32);
            CloseHandle(h);
        }
    }
}

fn copy_with_retry(from: &std::path::Path, to: &std::path::Path) -> bool {
    for _ in 0..40 {
        if std::fs::copy(from, to).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

fn apply_update_mode(target: &str, pid: u32) -> bool {
    wait_pid(pid, Duration::from_secs(20));
    let Ok(me) = std::env::current_exe() else { return false };
    let target = std::path::PathBuf::from(target);
    // Копируем через временный файл рядом с целью, затем переименовываем.
    let tmp = target.with_extension("exe.new");
    let ok = copy_with_retry(&me, &tmp) && std::fs::rename(&tmp, &target).is_ok();
    if !ok {
        let _ = std::fs::remove_file(&tmp);
        // Последний шанс: прямая перезапись (файл мог освободиться).
        let _ = copy_with_retry(&me, &target);
    }
    let _ = std::process::Command::new(&target).arg("--after-update").spawn();
    true
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wait = arg_value(&args, "--wait-pid").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);

    if let Some(target) = arg_value(&args, "--apply-update") {
        apply_update_mode(&target, wait);
        return;
    }
    if args.iter().any(|a| a == "--after-update") {
        wait_pid(wait, Duration::from_secs(20));
    }
    store::cleanup_old_exe();

    let options = eframe::NativeOptions {
        viewport: ui::viewport_builder(),
        centered: true,
        ..Default::default()
    };
    let res = eframe::run_native(
        "Tishora",
        options,
        Box::new(|cc| Ok(Box::new(ui::TishoraApp::new(cc)))),
    );
    if let Err(e) = res {
        eprintln!("Tishora: не удалось запустить окно: {}", e);
    }
}
