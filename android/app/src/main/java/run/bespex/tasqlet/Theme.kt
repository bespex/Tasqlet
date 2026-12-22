package run.bespex.tasqlet

import android.view.HapticFeedbackConstants
import androidx.compose.ui.platform.LocalView
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.runtime.remember
import androidx.compose.runtime.getValue
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.background
import androidx.compose.foundation.border

/** The colour roles of the click dummy, which follow the desktop's kit (A9). */
@Immutable
data class Palette(
    val dark: Boolean,
    val page: Color,
    val surface: Color,
    val surface2: Color,
    val surface3: Color,
    val line: Color,
    val ink: Color,
    val muted: Color,
    /** Softer than [muted]: placeholders, hints and quiet metadata such as timestamps. */
    val faint: Color,
    val accent: Color,
    val accentSoft: Color,
    val onAccent: Color,
    val amber: Color,
    val amberSoft: Color,
    val ok: Color,
    val okSoft: Color,
    val onOk: Color,
    /** "Sicher?" before deleting (A48). */
    val danger: Color,
    /** Upper and lower edge of a card: light from above, a darker rim below. */
    val edgeTop: Color,
    val edgeBottom: Color,
    val shadow: Color,
    /** The notice at the bottom, dark in both modes as in the click dummy. */
    val toast: Color,
    val onToast: Color,
    val toastAction: Color,
)

private val Light = Palette(
    dark = false,
    page = Color(0xFFF3F1EB), surface = Color(0xFFFCFBF8), surface2 = Color(0xFFEEECE5),
    surface3 = Color(0xFFE4E1D9), line = Color(0xFFE5E2DA), ink = Color(0xFF181A1E),
    muted = Color(0xFF61656D), faint = Color(0xFF8F939A), accent = Color(0xFFCF3D24), accentSoft = Color(0xFFFDEDE8),
    onAccent = Color(0xFFFFFFFF), amber = Color(0xFF8A5409), amberSoft = Color(0xFFFAEBD0),
    ok = Color(0xFF2A7748), okSoft = Color(0xFFE1F2E7), onOk = Color(0xFFFFFFFF), danger = Color(0xFFB3261E),
    edgeTop = Color(0xFFFFFFFF), edgeBottom = Color(0xFFDFDCD3), shadow = Color(0xFF3A3020),
    toast = Color(0xFF25272C), onToast = Color(0xFFFFFFFF), toastAction = Color(0xFFFFB09F),
)

private val Dark = Palette(
    dark = true,
    page = Color(0xFF0E0F12), surface = Color(0xFF181A1F), surface2 = Color(0xFF22252B),
    surface3 = Color(0xFF2E3139), line = Color(0xFF262930), ink = Color(0xFFF3F2EF),
    muted = Color(0xFF9FA4AC), faint = Color(0xFF62676F), accent = Color(0xFFFF7D60), accentSoft = Color(0xFF36221D),
    onAccent = Color(0xFF1A0D09), amber = Color(0xFFEDBD6B), amberSoft = Color(0xFF3A2F1B),
    ok = Color(0xFF6CC58F), okSoft = Color(0xFF1C3225), onOk = Color(0xFF0B2115), danger = Color(0xFFC9302C),
    edgeTop = Color(0x18FFFFFF), edgeBottom = Color(0x06FFFFFF), shadow = Color(0xFF000000),
    toast = Color(0xFF2A2D33), onToast = Color(0xFFFFFFFF), toastAction = Color(0xFFFFB09F),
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

/**
 * A card that stands out from the page: a soft shadow below it (a coloured glow if [glow] is
 * given), the surface, and a rim that is lighter at the top than at the bottom ([rimTop]
 * replaces the light top, e.g. with the accent).
 */
@Composable
fun Modifier.card(
    shape: Shape,
    lift: Dp = 4.dp,
    glow: Color? = null,
    rimTop: Color? = null,
    color: Color = tq.surface,
): Modifier {
    val p = tq
    val shade = glow ?: p.shadow.copy(alpha = if (p.dark) 0.45f else 0.06f)
    return this
        .dropShadow(shape, Shadow(radius = lift * 2f, color = shade, offset = DpOffset(0.dp, lift / 2)))
        .clip(shape)
        .background(color)
        .border(1.dp, if (rimTop != null) Brush.verticalGradient(listOf(rimTop, p.line)) else SolidColor(p.line), shape)
}

/**
 * A raised drop of [color], lit from above, with a fine light rim and a soft [glow] below: the
 * look of the "+" and of the targets of "Neu" (A35).
 */
@Composable
fun Modifier.drop(shape: Shape, color: Color, glow: Color, shade: Float = 0.18f): Modifier {
    val rim = if (tq.dark) 0.28f else 0.6f
    return this
        .dropShadow(shape, Shadow(radius = 18.dp, color = glow, offset = DpOffset(0.dp, 6.dp)))
        .clip(shape)
        .background(Brush.verticalGradient(listOf(lerp(color, Color.White, if (tq.dark) 0.12f else 0.22f), lerp(color, Color.Black, shade))))
        .border(1.dp, Brush.verticalGradient(listOf(Color.White.copy(alpha = rim), Color.Transparent)), shape)
}

/** The short impulse of an action that settles something: now, saved, moved (A37). */
@Composable
fun rememberImpulse(): () -> Unit {
    val view = LocalView.current
    return remember(view) { { view.performHapticFeedback(HapticFeedbackConstants.CONTEXT_CLICK) } }
}

/** The impulse "confirmed": only for finishing a task, nowhere else, so it means exactly that (A45, R7). */
@Composable
fun rememberConfirm(): () -> Unit {
    val view = LocalView.current
    return remember(view) { { view.performHapticFeedback(HapticFeedbackConstants.CONFIRM) } }
}

/** A lighter tick for choosing: a tab, a step. */
@Composable
fun rememberTick(): () -> Unit {
    val view = LocalView.current
    return remember(view) { { view.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK) } }
}

/** Gives a little under the finger and springs back when let go (A37). */
@Composable
fun Modifier.springy(source: InteractionSource): Modifier {
    val pressed by source.collectIsPressedAsState()
    val scale by animateFloatAsState(
        if (pressed) 0.93f else 1f, spring(dampingRatio = 0.38f, stiffness = 520f), label = "press",
    )
    return graphicsLayer { scaleX = scale; scaleY = scale }
}

/** Whether the user turned animations off in the system: then nothing glides, the rest stays (R7). */
@Composable
fun rememberReducedMotion(): Boolean {
    val context = androidx.compose.ui.platform.LocalContext.current
    return remember(context) {
        android.provider.Settings.Global.getFloat(context.contentResolver, android.provider.Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
    }
}
