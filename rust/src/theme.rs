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

/// Акцентные цвета режима Liquid Glass: спокойные варианты, различимые на тёмном фоне.
pub const GLASS_SWATCHES: [(&str, u32); 10] = [
    ("Мята", 0x8fe0c0),
    ("Лёд", 0x8ec9f0),
    ("Лаванда", 0xb9a3f2),
    ("Розовый", 0xe9a0c2),
    ("Коралл", 0xf18f83),
    ("Янтарь", 0xe8b86f),
    ("Лимон", 0xd4d875),
    ("Лайм", 0x9bd77f),
    ("Океан", 0x72c8cf),
    ("Серебро", 0xc3cbd2),
];

pub fn hex(v: u32) -> Color32 {
    Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    rgba_mix(a, b, t)
}

/// Возвращает непредумноженные RGB-компоненты цвета (egui хранит цвет с умноженной альфой).
fn unmultiplied(c: Color32) -> (u8, u8, u8) {
    let a = c.a();
    if a == 0 {
        return (0, 0, 0);
    }
    if a == 255 {
        return (c.r(), c.g(), c.b());
    }
    let k = 255.0 / a as f32;
    (
        (c.r() as f32 * k).round().clamp(0.0, 255.0) as u8,
        (c.g() as f32 * k).round().clamp(0.0, 255.0) as u8,
        (c.b() as f32 * k).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    let (r, g, b) = unmultiplied(c);
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Убирает прозрачность цвета. Нужно для текста и иконок поверх плотных заливок:
/// в Liquid Glass `bg`/`surface` полупрозрачные, и если использовать их как цвет текста,
/// надпись почти исчезает на кнопке.
pub fn opaque(c: Color32) -> Color32 {
    let (r, g, b) = unmultiplied(c);
    Color32::from_rgb(r, g, b)
}

fn linear_channel(v: u8) -> f32 {
    let s = v as f32 / 255.0;
    if s <= 0.03928 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(c: Color32) -> f32 {
    0.2126 * linear_channel(c.r()) + 0.7152 * linear_channel(c.g()) + 0.0722 * linear_channel(c.b())
}

fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Контрастный цвет текста/иконки для указанной заливки: тёмный на светлой, белый на тёмной.
pub fn readable_on(bg: Color32) -> Color32 {
    let dark = Color32::from_rgb(0x0d, 0x13, 0x18);
    if contrast_ratio(bg, dark) >= contrast_ratio(bg, Color32::WHITE) {
        dark
    } else {
        Color32::WHITE
    }
}

/// Для светлых тем пастельный акцент стекла почти сливается с белыми панелями.
/// Затемняем его к цвету текста, пока контраст с белым не станет не ниже 4.5:1.
fn readable_accent(tint: Color32, text: Color32) -> Color32 {
    if contrast_ratio(tint, Color32::WHITE) >= 4.5 {
        return tint;
    }
    for i in 1..=16 {
        let c = mix(tint, text, i as f32 * 0.05);
        if contrast_ratio(c, Color32::WHITE) >= 4.5 {
            return c;
        }
    }
    mix(tint, text, 0.8)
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

/// Накладывает выбранный стеклянный акцент на обычную палитру, сохраняя сдержанную прозрачность.
pub fn liquid_glass(mut base: Palette, color_index: u8, matte: u8, blur: u8) -> Palette {
    let tint = GLASS_SWATCHES
        .get(color_index as usize)
        .map(|(_, value)| hex(*value))
        .unwrap_or(base.accent);
    let dark_glass = base.dark;
    let orig_accent2 = base.accent2;
    let matte = matte.min(100) as f32 / 100.0;
    let blur = blur.min(100) as f32 / 100.0;
    // DWM applies a fixed-radius Acrylic blur. These alpha values control how
    // much of that blurred backdrop reaches each surface (and its perceived strength).
    let opacity = |clear: u8, matte_gain: u8, blur_gain: u8| {
        (clear as f32
            + matte_gain as f32 * matte
            + blur_gain as f32 * blur
            + if dark_glass { 46.0 } else { 0.0 })
            .round()
            .clamp(0.0, 210.0) as u8
    };

    base.bg = translucent(mix(base.bg, tint, 0.02), opacity(4, 48, 226));
    base.bg2 = translucent(mix(base.bg2, tint, 0.025), opacity(8, 50, 226));
    base.surface = translucent(mix(base.surface, tint, 0.03), opacity(12, 54, 232));
    base.surface2 = translucent(mix(base.surface2, tint, 0.04), opacity(18, 56, 232));
    base.surface3 = translucent(mix(base.surface3, tint, 0.05), opacity(24, 58, 232));
    base.border = Color32::from_rgba_unmultiplied(235, 246, 255, opacity(20, 34, 60));
    base.border_strong = Color32::from_rgba_unmultiplied(245, 250, 255, opacity(44, 34, 60));
    base.track = translucent(mix(base.track, tint, 0.16), 228);
    // В тёмной теме пастельный акцент хорошо читается на тёмном фоне.
    // В светлой теме его приходится затемнять, иначе акцентный текст и кнопки
    // (заголовок, выбранные чипы, иконки) теряются на светлых панелях.
    if dark_glass {
        base.accent = tint;
        base.accent2 = mix(tint, Color32::WHITE, 0.25);
        // В тёмном стекле полупрозрачный светлый штрих egui высветляет почти до
        // белой обводки. Поэтому границы здесь — приглушённые тёмно-синие линии:
        // они лишь слегка отделяют карточки и чипы, как на эталоне.
        base.border = Color32::from_rgba_unmultiplied(44, 54, 74, 46);
        base.border_strong = Color32::from_rgba_unmultiplied(82, 98, 126, 70);
    } else {
        base.accent = readable_accent(tint, base.text);
        base.accent2 = readable_accent(mix(tint, orig_accent2, 0.35), base.text);
    }
    // Цвет текста/иконок на акценте подбираем по яркости итогового акцента,
    // иначе белый текст на светло-мятной кнопке не читается.
    base.on_accent = readable_on(base.accent);
    base
}

/// Делает выбранную светлую палитру тёмной, сохраняя её акцент и характер цвета.
pub fn dark_variant(mut base: Palette) -> Palette {
    if base.dark {
        return base;
    }

    base.dark = true;
    // Нейтральный глубокий сине-графитовый ряд: как в эталоне тёмного Minimal
    // с Liquid Glass — панели почти чёрные, без зелёно-стального оттенка.
    base.bg = hex(0x0a0c11);
    base.bg2 = hex(0x0d1016);
    base.surface = hex(0x11141b);
    base.surface2 = hex(0x171b24);
    base.surface3 = hex(0x212633);
    base.border = hex(0x262c38);
    base.border_strong = hex(0x333b4b);
    base.track = hex(0x202532);
    base.text = hex(0xf2f4f6);
    base.text2 = hex(0xb1bac1);
    base.text3 = hex(0x818d96);
    base
}

fn translucent(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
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
    fn dark_variant_converts_minimal_and_preserves_accent() {
        let light = palette("minimal");
        let dark = dark_variant(light);
        assert!(dark.dark);
        assert_ne!(dark.bg, light.bg);
        assert_ne!(dark.text, light.text);
        assert_eq!(dark.accent, light.accent);
        assert_eq!(dark_variant(palette("aurora")).bg, palette("aurora").bg);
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

    #[test]
    fn glass_presets_keep_moderate_transparency_and_distinct_accents() {
        let base = palette("aurora");
        let mint = liquid_glass(base, 0, 35, 55);
        let ocean = liquid_glass(base, 8, 35, 55);
        let clear = liquid_glass(base, 0, 0, 0);
        let frosted = liquid_glass(base, 0, 100, 100);
        assert!(frosted.bg.a() > clear.bg.a());
        assert!(frosted.surface.a() > clear.surface.a());
        assert_ne!(mint.accent, ocean.accent);
        assert_eq!(mint.text, base.text);
        assert_eq!(liquid_glass(base, 10, 35, 55).accent, base.accent);
    }

    #[test]
    fn glass_keeps_text_readable_on_light_accents() {
        let light = palette("minimal");
        // В светлой теме Minimal стандартный акцент тёмно-синий — он остаётся собой.
        let std = liquid_glass(light, 10, 35, 55);
        assert_eq!(std.accent, light.accent);
        assert_eq!(std.on_accent, Color32::WHITE);
        // Пастельная мята на светлом фоне затемняется, чтобы акцентный текст читался.
        let mint = liquid_glass(light, 0, 35, 55);
        assert!(contrast_ratio(mint.accent, Color32::WHITE) >= 4.5);
        assert!(contrast_ratio(mint.accent, mint.on_accent) >= 4.0);
        // В тёмной теме мята остаётся светлой, а текст/иконки на ней — тёмные.
        let dark_mint = liquid_glass(dark_variant(light), 0, 35, 55);
        assert_eq!(dark_mint.accent, hex(GLASS_SWATCHES[0].1));
        assert!(relative_luminance(dark_mint.on_accent) < 0.2);
        assert!(contrast_ratio(dark_mint.accent, dark_mint.on_accent) >= 4.5);
        assert_eq!(opaque(alpha(Color32::WHITE, 0.2)), Color32::WHITE);
    }
}
