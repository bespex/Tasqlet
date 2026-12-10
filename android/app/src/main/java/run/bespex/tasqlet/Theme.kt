package run.bespex.tasqlet

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

/** The colour roles of the click dummy, which follow the desktop's kit (A9). */
@Immutable
data class Palette(
    val page: Color,
    val surface: Color,
    val surface2: Color,
    val surface3: Color,
    val line: Color,
    val ink: Color,
    val muted: Color,
    val accent: Color,
    val accentSoft: Color,
    val onAccent: Color,
    val amber: Color,
    val amberSoft: Color,
    val ok: Color,
    val okSoft: Color,
)

private val Light = Palette(
    page = Color(0xFFF4F3EF), surface = Color(0xFFFFFFFF), surface2 = Color(0xFFF3F2EE),
    surface3 = Color(0xFFE9E8E3), line = Color(0xFFE6E4DE), ink = Color(0xFF1D1F23),
    muted = Color(0xFF6B6F76), accent = Color(0xFFD4432A), accentSoft = Color(0xFFFDEEE9),
    onAccent = Color(0xFFFFFFFF), amber = Color(0xFF9C600C), amberSoft = Color(0xFFFBEFD9),
    ok = Color(0xFF2F7D4F), okSoft = Color(0xFFE3F3E9),
)

private val Dark = Palette(
    page = Color(0xFF111215), surface = Color(0xFF1C1E23), surface2 = Color(0xFF262930),
    surface3 = Color(0xFF31343B), line = Color(0xFF2F3239), ink = Color(0xFFF0EFEC),
    muted = Color(0xFF9FA4AC), accent = Color(0xFFFF7D60), accentSoft = Color(0xFF3A231E),
    onAccent = Color(0xFF1A0D09), amber = Color(0xFFEAB762), amberSoft = Color(0xFF3A2F1B),
    ok = Color(0xFF6CC58F), okSoft = Color(0xFF1D3326),
)

val LocalPalette = staticCompositionLocalOf { Light }

/** Shortcut for the current palette. */
val tq: Palette @Composable get() = LocalPalette.current

@Composable
fun TasqletTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val p = if (dark) Dark else Light
    val scheme = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = p.accent, onPrimary = p.onAccent, background = p.page, onBackground = p.ink,
        surface = p.page, onSurface = p.ink, onSurfaceVariant = p.muted,
    )
    CompositionLocalProvider(LocalPalette provides p) {
        MaterialTheme(colorScheme = scheme, content = content)
    }
}
