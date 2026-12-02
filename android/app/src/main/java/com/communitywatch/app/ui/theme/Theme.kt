package com.communitywatch.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// ---------------------------------------------------------------------------
// CommunityWatch palette
// ---------------------------------------------------------------------------
/** Main app background (used everywhere). */
val SkyBlue = Color(0xFF87CEEB)

/** Top app bar and bottom navigation bar. */
val TopBarBlue = Color(0xFFE7F5FB)

/** Cards, chips and surface elements. */
val SurfaceBlue = Color(0xFFBDE4F4)

/** Primary accent: ALERT button (idle), selected nav, icons. */
val AccentTeal = Color(0xFF6194A9)

/** ALERT button colour shown for ~2s after it is pressed. */
val AlertPressed = Color(0xFF3D5D6A)

/** Dark ink for text on the light scheme. */
val DarkInk = Color(0xFF1E2E36)

private val LightColors = lightColorScheme(
    primary = AccentTeal,
    onPrimary = Color.White,
    secondary = AlertPressed,
    onSecondary = Color.White,
    background = SkyBlue,
    onBackground = DarkInk,
    surface = TopBarBlue,
    onSurface = DarkInk,
    surfaceVariant = SurfaceBlue,
    onSurfaceVariant = DarkInk,
    primaryContainer = SurfaceBlue,
    onPrimaryContainer = DarkInk,
)

private val DarkColors = darkColorScheme(
    primary = AccentTeal,
    onPrimary = Color.White,
    secondary = SurfaceBlue,
    onSecondary = DarkInk,
)

/**
 * App theme. Uses the fixed CommunityWatch palette (dynamic/Material-You colour
 * is disabled) so the brand scheme is identical on every device.
 */
@Composable
fun CommunityWatchTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    MaterialTheme(
        colorScheme = if (darkTheme) DarkColors else LightColors,
        content = content,
    )
}