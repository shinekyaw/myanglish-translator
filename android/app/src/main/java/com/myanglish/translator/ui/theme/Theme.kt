package com.myanglish.translator.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

val JadePrimary = Color(0xFF006A60) // Myanglish Teal (brand)
val JadeOnPrimary = Color(0xFFFFFFFF)
val JadeContainer = Color(0xFF9CF2E4) // Mint (brand)
val JadeOnContainer = Color(0xFF00201C) // Deep Ink (brand)

val AmberSecondary = Color(0xFFB86E00)
val AmberContainer = Color(0xFFFFE0B2)
val AmberOnContainer = Color(0xFF3A2000)

val SlateTertiary = Color(0xFF3E5F6E)
val LightSurface = Color(0xFFF6F9F8)
val LightSurfaceVariant = Color(0xFFE8EFED)

val DarkJadePrimary = Color(0xFF6ED8C5)
val DarkJadeOnPrimary = Color(0xFF003830)
val DarkJadeContainer = Color(0xFF005046)
val DarkJadeOnContainer = Color(0xFFC8EFE6)

val DarkAmberSecondary = Color(0xFFFFB95C)
val DarkAmberContainer = Color(0xFF5D3700)
val DarkAmberOnContainer = Color(0xFFFFE0B2)

private val LightColors = lightColorScheme(
    primary = JadePrimary,
    onPrimary = JadeOnPrimary,
    primaryContainer = JadeContainer,
    onPrimaryContainer = JadeOnContainer,
    secondary = AmberSecondary,
    secondaryContainer = AmberContainer,
    onSecondaryContainer = AmberOnContainer,
    tertiary = SlateTertiary,
    background = LightSurface,
    surface = LightSurface,
    surfaceVariant = Color(0xFFE8EFED),
)

private val DarkColors = darkColorScheme(
    primary = DarkJadePrimary,
    onPrimary = DarkJadeOnPrimary,
    primaryContainer = DarkJadeContainer,
    onPrimaryContainer = DarkJadeOnContainer,
    secondary = DarkAmberSecondary,
    secondaryContainer = DarkAmberContainer,
    onSecondaryContainer = DarkAmberOnContainer,
    background = Color(0xFF0F1413),
    surface = Color(0xFF0F1413),
    surfaceVariant = Color(0xFF1B2422),
)

private val AppTypography = Typography(
    headlineSmall = TextStyle(
        fontSize = 22.sp,
        lineHeight = 34.sp,
        fontWeight = FontWeight.Medium,
    ),
    titleLarge = TextStyle(
        fontSize = 20.sp,
        lineHeight = 30.sp,
        fontWeight = FontWeight.SemiBold,
    ),
    titleMedium = TextStyle(
        fontSize = 17.sp,
        lineHeight = 26.sp,
        fontWeight = FontWeight.Medium,
    ),
    bodyLarge = TextStyle(
        fontSize = 17.sp,
        lineHeight = 27.sp,
    ),
    bodyMedium = TextStyle(
        fontSize = 14.sp,
        lineHeight = 21.sp,
    ),
)

@Composable
fun MyanglishTranslatorTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = false,
    content: @Composable () -> Unit,
) {
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            val ctx = LocalContext.current
            if (darkTheme) dynamicDarkColorScheme(ctx) else dynamicLightColorScheme(ctx)
        }
        darkTheme -> DarkColors
        else -> LightColors
    }

    MaterialTheme(
        colorScheme = colorScheme,
        typography = AppTypography,
        content = content,
    )
}
