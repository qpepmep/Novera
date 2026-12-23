//! Палитры восьми тем Tishora. Каждая тема меняет не только акцент, но и мягко
//! тонирует фон, панели, границы и дорожки плеера — интерфейс меняется целиком, но остаётся спокойным.

use eframe::egui::Color32;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub bg2: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub surface3: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub track: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub text3: Color32,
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

fn rgba_mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

impl Palette {
    /// Плавный переход между палитрами при смене темы.
    pub fn lerp(a: &Palette, b: &Palette, t: f32) -> Palette {
        let t = t.clamp(0.0, 1.0);
        let m = |x: Color32, y: Color32| mix(x, y, t);
        Palette {
            dark: if t >= 0.5 { b.dark } else { a.dark },
            bg: m(a.bg, b.bg),
            bg2: m(a.bg2, b.bg2),
            surface: m(a.surface, b.surface),
            surface2: m(a.surface2, b.surface2),
            surface3: m(a.surface3, b.surface3),
            border: m(a.border, b.border),
            border_strong: m(a.border_strong, b.border_strong),
            track: m(a.track, b.track),
            text: m(a.text, b.text),
            text2: m(a.text2, b.text2),
            text3: m(a.text3, b.text3),
            accent: m(a.accent, b.accent),
            accent2: m(a.accent2, b.accent2),
            on_accent: m(a.on_accent, b.on_accent),
        }
    }
}

/// Тёмная палитра с лёгким оттенком темы: фон, панели, границы и дорожки тонируются в тон акценту.
fn dark_tinted(
    accent: u32,
    accent2: u32,
    bg: u32,
    bg2: u32,
    surface: u32,
    surface2: u32,
    surface3: u32,
    border: u32,
    border_strong: u32,
    track: u32,
    on_accent: u32,
) -> Palette {
    Palette {
        dark: true,
        bg: hex(bg),
        bg2: hex(bg2),
        surface: hex(surface),
        surface2: hex(surface2),
        surface3: hex(surface3),
        border: hex(border),
        border_strong: hex(border_strong),
        track: hex(track),
        text: hex(0xf2f1f2),
        text2: hex(0xa3a4ab),
        text3: hex(0x70727a),
        accent: hex(accent),
        accent2: hex(accent2),
        on_accent: hex(on_accent),
    }
}

pub fn palette(name: &str) -> Palette {
    match name {
        "minimal" => Palette {
            dark: false,
            bg: hex(0xf4f3ef),
            bg2: hex(0xefede8),
            surface: hex(0xfbfaf8),
            surface2: hex(0xf0eee9),
            surface3: hex(0xe4e2db),
            border: hex(0xdedcd5),
            border_strong: hex(0xc8c6be),
            track: hex(0xdcdad3),
            text: hex(0x18181b),
            text2: hex(0x5e5f67),
            text3: hex(0x8a8b93),
            accent: hex(0x4d5cc7),
            accent2: hex(0x2f8fbf),
            on_accent: Color32::WHITE,
        },
        // Aurora — прохладный бирюзово-синий, основная тема.
        "aurora" => dark_tinted(
            0x9ad1c3, 0x8fb8de, 0x090d0e, 0x0e1416, 0x11191b, 0x182124, 0x212d30, 0x203034,
            0x31474b, 0x28383b, 0x081012,
        ),
        // Nebula — фиолетово-сиреневый космос.
        "nebula" => dark_tinted(
            0xb3a1e6, 0xd2a0c4, 0x0b0911, 0x100d18, 0x14111d, 0x1c1828, 0x272134, 0x262035,
            0x3b3150, 0x302942, 0x0c0914,
        ),
        // Neon — розовый неон с холодным голубым отливом.
        "neon" => dark_tinted(
            0xe88bb5, 0x86c7d6, 0x0e090d, 0x140f15, 0x191219, 0x221924, 0x2e222f, 0x2d2031,
            0x46324b, 0x392a3c, 0x120a11,
        ),
        // Vinyl — тёплый янтарь и дерево.
        "vinyl" => dark_tinted(
            0xd6a26a, 0xd18a80, 0x0d0a07, 0x14100b, 0x19130e, 0x221a13, 0x2e241a, 0x2e2318,
            0x483726, 0x3a2d21, 0x120c07,
        ),
        // Sakura — пудровая сакура.
        "sakura" => dark_tinted(
            0xdda0b3, 0xe0c3ca, 0x100a0c, 0x161013, 0x1b1316, 0x251a1f, 0x32242a, 0x322229,
            0x4b3640, 0x3e2c35, 0x140c0f,
        ),
        // Cyber — холодный бирюзово-стальной.
        "cyber" => dark_tinted(
            0x86cfb4, 0x89bfd4, 0x070c0d, 0x0c1314, 0x101818, 0x172222, 0x202e2f, 0x1e2d2e,
            0x2f4648, 0x26383a, 0x07100f,
        ),
        // Sunset — закатный терракотово-розовый.
        "sunset" => dark_tinted(
            0xdc977a, 0xcc8191, 0x0e0908, 0x140f0d, 0x191310, 0x231a15, 0x2f221c, 0x2f211a,
            0x4a352a, 0x3b2b22, 0x120b09,
        ),
        // Неизвестное имя — Aurora.
        _ => dark_tinted(
            0x9ad1c3, 0x8fb8de, 0x090d0e, 0x0e1416, 0x11191b, 0x182124, 0x212d30, 0x203034,
            0x31474b, 0x28383b, 0x081012,
        ),
    }
}

/// Цвета для точек выбора темы: (основной акцент, второй акцент, фон).
pub fn theme_swatch(name: &str) -> (Color32, Color32, Color32) {
    let p = palette(name);
    (p.accent, p.accent2, p.bg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_tint_surfaces_not_only_accent() {
        let a = palette("aurora");
        let n = palette("nebula");
        let v = palette("vinyl");
        assert_ne!(a.bg, n.bg);
        assert_ne!(a.surface, v.surface);
        assert_ne!(a.border, v.border);
        assert_ne!(a.track, n.track);
        assert_ne!(a.accent, n.accent);
        let m = palette("minimal");
        assert!(!m.dark);
        assert!(a.dark);
    }

    #[test]
    fn lerp_reaches_target() {
        let a = palette("aurora");
        let b = palette("sunset");
        let end = Palette::lerp(&a, &b, 1.0);
        assert_eq!(end.bg, b.bg);
        assert_eq!(end.accent, b.accent);
        let mid = Palette::lerp(&a, &b, 0.5);
        assert_ne!(mid.bg, a.bg);
        assert_ne!(mid.bg, b.bg);
    }
}
