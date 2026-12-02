package com.communitywatch.app.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

// Neighbourhood-watch palette: deep indigo + a safety-orange accent.
private val Indigo = Color(0xFF3F51B5)
private val SafetyOrange = Color(0xFFFF6D00)

/** Pale sky-blue app background used on the Home tab. */
val SkyBlue = Color(0xFFE3F2FD)

/** Green used for the one-tap Alert action. */
val AlertGreen = Color(0xFF2E7D32)

/** Darker green shown while the Alert button is pressed. */
val AlertGreenPressed = Color(0xFF1B5E20)

private val LightColors = lightColorScheme(
    primary = Indigo,
    secondary = SafetyOrange,
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFF9FA8DA),
    secondary = SafetyOrange,
)

/**
 * App theme. Uses Material You dynamic colour on Android 12+ where available,
 * falling back to the CommunityWatch palette.
 */
@Composable
fun CommunityWatchTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = true,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        }
        darkTheme -> DarkColors
        else -> LightColors
    }
    MaterialTheme(colorScheme = colorScheme, content = content)
}