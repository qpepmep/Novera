package com.qpepmep.tishora.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.qpepmep.tishora.data.Palette
import com.qpepmep.tishora.data.THEMES

val LocalTishoraPalette = staticCompositionLocalOf { THEMES[0] }

private val TishoraTypography = Typography(
    displaySmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Bold,
        fontSize = 32.sp,
        lineHeight = 38.sp,
        letterSpacing = (-0.6).sp,
    ),
    headlineMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Bold,
        fontSize = 26.sp,
        lineHeight = 32.sp,
        letterSpacing = (-0.3).sp,
    ),
    headlineSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 22.sp,
        lineHeight = 28.sp,
        letterSpacing = (-0.2).sp,
    ),
    titleLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 20.sp,
        lineHeight = 26.sp,
    ),
    titleMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 16.sp,
        lineHeight = 22.sp,
    ),
    titleSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    bodyLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Normal,
        fontSize = 15.sp,
        lineHeight = 22.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Normal,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    bodySmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Normal,
        fontSize = 12.sp,
        lineHeight = 17.sp,
    ),
    labelLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    labelMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 12.sp,
        lineHeight = 16.sp,
        letterSpacing = 0.2.sp,
    ),
    labelSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 11.sp,
        lineHeight = 14.sp,
        letterSpacing = 0.4.sp,
    ),
)

@Composable
fun TishoraTheme(palette: Palette, content: @Composable () -> Unit) {
    val scheme = if (palette.dark) {
        darkColorScheme(
            primary = palette.accent,
            onPrimary = palette.onAccent,
            primaryContainer = palette.surface3,
            onPrimaryContainer = palette.text,
            secondary = palette.accent2,
            onSecondary = palette.onAccent,
            secondaryContainer = palette.surface2,
            onSecondaryContainer = palette.text,
            tertiary = palette.accent2,
            onTertiary = palette.onAccent,
            background = palette.bg,
            onBackground = palette.text,
            surface = palette.surface,
            onSurface = palette.text,
            surfaceVariant = palette.surface2,
            onSurfaceVariant = palette.text2,
            outline = palette.borderStrong,
            outlineVariant = palette.border,
            error = Color(0xFFFF9A91),
            onError = Color(0xFF3B0906),
            errorContainer = Color(0xFF4B1B18),
            onErrorContainer = Color(0xFFFFDAD5),
            scrim = Color.Black,
            surfaceBright = palette.surface3,
            surfaceDim = palette.bg,
            surfaceContainerLowest = palette.bg,
            surfaceContainerLow = palette.bg2,
            surfaceContainer = palette.surface,
            surfaceContainerHigh = palette.surface2,
            surfaceContainerHighest = palette.surface3,
        )
    } else {
        lightColorScheme(
            primary = palette.accent,
            onPrimary = palette.onAccent,
            primaryContainer = palette.surface2,
            onPrimaryContainer = palette.text,
            secondary = palette.accent2,
            onSecondary = palette.onAccent,
            secondaryContainer = palette.surface2,
            onSecondaryContainer = palette.text,
            tertiary = palette.accent2,
            onTertiary = palette.onAccent,
            background = palette.bg,
            onBackground = palette.text,
            surface = palette.surface,
            onSurface = palette.text,
            surfaceVariant = palette.surface2,
            onSurfaceVariant = palette.text2,
            outline = palette.borderStrong,
            outlineVariant = palette.border,
            error = Color(0xFFB3261E),
            onError = Color.White,
            errorContainer = Color(0xFFFFDAD6),
            onErrorContainer = Color(0xFF410002),
            scrim = Color.Black,
            surfaceBright = palette.surface,
            surfaceDim = palette.surface2,
            surfaceContainerLowest = palette.surface,
            surfaceContainerLow = palette.bg,
            surfaceContainer = palette.surface,
            surfaceContainerHigh = palette.surface2,
            surfaceContainerHighest = palette.surface3,
        )
    }
    CompositionLocalProvider(LocalTishoraPalette provides palette) {
        MaterialTheme(
            colorScheme = scheme,
            typography = TishoraTypography,
            content = content,
        )
    }
}
