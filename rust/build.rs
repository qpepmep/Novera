//! Встраивает значок приложения в ресурсы `Tishora.exe`, чтобы он отображался
//! в Проводнике, на панели задач и в Диспетчере задач.

fn main() {
    let manifest_dir = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by Cargo"),
    );
    let icon = manifest_dir.join("../icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let icon = icon.to_str().expect("icon path is valid UTF-8");
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon);
    res.set("ProductName", "Tishora");
    res.set("FileDescription", "Tishora");
    res.set("OriginalFilename", "Tishora.exe");
    res.set("ProductVersion", &version);
    res.set("FileVersion", &version);
    res.compile()
        .expect("failed to embed icon.ico into Tishora.exe (check Windows SDK rc.exe)");
}
