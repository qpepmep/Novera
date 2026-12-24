package com.qpepmep.tishora.data

import androidx.compose.ui.graphics.Color

/** Палитра Tishora. Повторяет восемь тем десктопной версии (rust/src/theme.rs). */
data class Palette(
    val id: String,
    val title: String,
    val dark: Boolean,
    val bg: Color,
    val bg2: Color,
    val surface: Color,
    val surface2: Color,
    val surface3: Color,
    val border: Color,
    val borderStrong: Color,
    val track: Color,
    val text: Color,
    val text2: Color,
    val text3: Color,
    val accent: Color,
    val accent2: Color,
    val onAccent: Color,
)

private fun c(hex: Long): Color = Color(0xFF000000L or hex)

private fun tinted(
    id: String,
    title: String,
    accent: Long,
    accent2: Long,
    bg: Long,
    bg2: Long,
    surface: Long,
    surface2: Long,
    surface3: Long,
    border: Long,
    borderStrong: Long,
    track: Long,
    onAccent: Long,
) = Palette(
    id = id,
    title = title,
    dark = true,
    bg = c(bg),
    bg2 = c(bg2),
    surface = c(surface),
    surface2 = c(surface2),
    surface3 = c(surface3),
    border = c(border),
    borderStrong = c(borderStrong),
    track = c(track),
    text = c(0xf2f1f2),
    text2 = c(0xa3a4ab),
    text3 = c(0x70727a),
    accent = c(accent),
    accent2 = c(accent2),
    onAccent = c(onAccent),
)

val THEMES: List<Palette> = listOf(
    tinted("aurora", "Aurora", 0x9ad1c3, 0x8fb8de, 0x090d0e, 0x0e1416, 0x11191b, 0x182124, 0x212d30, 0x203034, 0x31474b, 0x28383b, 0x081012),
    tinted("nebula", "Nebula", 0xb3a1e6, 0xd2a0c4, 0x0b0911, 0x100d18, 0x14111d, 0x1c1828, 0x272134, 0x262035, 0x3b3150, 0x302942, 0x0c0914),
    tinted("neon", "Neon", 0xe88bb5, 0x86c7d6, 0x0e090d, 0x140f15, 0x191219, 0x221924, 0x2e222f, 0x2d2031, 0x46324b, 0x392a3c, 0x120a11),
    tinted("vinyl", "Vinyl", 0xd6a26a, 0xd18a80, 0x0d0a07, 0x14100b, 0x19130e, 0x221a13, 0x2e241a, 0x2e2318, 0x483726, 0x3a2d21, 0x120c07),
    tinted("sakura", "Sakura", 0xdda0b3, 0xe0c3ca, 0x100a0c, 0x161013, 0x1b1316, 0x251a1f, 0x32242a, 0x322229, 0x4b3640, 0x3e2c35, 0x140c0f),
    tinted("cyber", "Cyber", 0x86cfb4, 0x89bfd4, 0x070c0d, 0x0c1314, 0x101818, 0x172222, 0x202e2f, 0x1e2d2e, 0x2f4648, 0x26383a, 0x07100f),
    tinted("sunset", "Sunset", 0xdc977a, 0xcc8191, 0x0e0908, 0x140f0d, 0x191310, 0x231a15, 0x2f221c, 0x2f211a, 0x4a352a, 0x3b2b22, 0x120b09),
    Palette(
        id = "minimal",
        title = "Minimal",
        dark = false,
        bg = c(0xf4f3ef),
        bg2 = c(0xefede8),
        surface = c(0xfbfaf8),
        surface2 = c(0xf0eee9),
        surface3 = c(0xe4e2db),
        border = c(0xdedcd5),
        borderStrong = c(0xc8c6be),
        track = c(0xdcdad3),
        text = c(0x18181b),
        text2 = c(0x5e5f67),
        text3 = c(0x8a8b93),
        accent = c(0x4d5cc7),
        accent2 = c(0x2f8fbf),
        onAccent = Color.White,
    ),
)

fun paletteFor(id: String): Palette = THEMES.firstOrNull { it.id == id } ?: THEMES[0]

fun Palette.softAccent(alpha: Float): Color = accent.copy(alpha = alpha)
