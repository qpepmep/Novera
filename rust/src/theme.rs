//! Палитры восьми тем Tishora (те же цвета, что в веб-версии).

use eframe::egui::Color32;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub bg2: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub accent: Color32,
    pub accent2: Color32,
    pub on_accent: Color32,
}

pub fn hex(v: u32) -> Color32 {
    Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn palette(name: &str) -> Palette {
    let (bg, bg2, accent, accent2) = match name {
        "nebula" => (0x080512, 0x150c2a, 0xc084fc, 0xf472b6),
        "neon" => (0x05050f, 0x10102a, 0xff2e97, 0x00e5ff),
        "vinyl" => (0x0d0805, 0x1e120a, 0xf59e0b, 0xfb7185),
        "sakura" => (0x0f0710, 0x22101f, 0xff8fb3, 0xffd1dc),
        "cyber" => (0x020908, 0x05191a, 0x00ff9d, 0x00c2ff),
        "sunset" => (0x0e0610, 0x260c1f, 0xff7a45, 0xff3d81),
        "minimal" => (0xf2f1ec, 0xe7e5f6, 0x4f46e5, 0x0ea5e9),
        _ => (0x05070f, 0x0a1420, 0x3ef0c2, 0x38bdf8),
    };
    if name == "minimal" {
        return Palette {
            dark: false,
            bg: hex(bg),
            bg2: hex(bg2),
            surface: hex(0xffffff),
            surface2: hex(0xe9e8f2),
            border: Color32::from_rgba_unmultiplied(17, 18, 26, 26),
            text: hex(0x11121a),
            text2: Color32::from_rgba_unmultiplied(17, 18, 26, 168),
            accent: hex(accent),
            accent2: hex(accent2),
            on_accent: Color32::WHITE,
        };
    }
    let bg = hex(bg);
    let bg2 = hex(bg2);
    Palette {
        dark: true,
        bg,
        bg2,
        surface: mix(bg, bg2, 0.55),
        surface2: mix(bg, Color32::WHITE, 0.07),
        border: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
        text: hex(0xf1f1ee),
        text2: Color32::from_rgba_unmultiplied(241, 241, 238, 168),
        accent: hex(accent),
        accent2: hex(accent2),
        on_accent: hex(0x07090c),
    }
}
