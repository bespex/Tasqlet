package run.bespex.tasqlet

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// The shared look of the bespex apps (A42): the symbols of the shared concept, drawn from the
// same 24-unit paths as `../../../kit/docs/bedienkonzept/index.html`, and the logo that opens the search.

private val parsed = HashMap<String, Path>()

/** An SVG path on the 24-unit grid, parsed once. */
private fun path(d: String): Path = parsed.getOrPut(d) { PathParser().parsePathString(d).toPath() }

/** Draws the SVG path [d] (24-unit grid) as a fine line with round ends, or filled. */
private fun DrawScope.line(d: String, color: Color, width: Float, fill: Boolean = false) {
    val u = size.width / 24f
    withTransform({ scale(u, u, pivot = Offset.Zero) }) {
        if (fill) drawPath(path(d), color, style = androidx.compose.ui.graphics.drawscope.Fill)
        drawPath(path(d), color, style = Stroke(width / u, cap = StrokeCap.Round, join = StrokeJoin.Round))
    }
}

/** A symbol: [ink] for the line, [mark] for the one part that "lives" (the accent when open). */
typealias Symbol = DrawScope.(ink: Color, mark: Color, width: Float) -> Unit

/** "Im Blick": viewfinder corners, the dot is the focus. */
val NavInView: Symbol = { ink, mark, w ->
    line("M4 9V6a2 2 0 0 1 2-2h3M15 4h3a2 2 0 0 1 2 2v3M20 15v3a2 2 0 0 1-2 2h-3M9 20H6a2 2 0 0 1-2-2v-3", ink, w)
    line("M14.6 12a2.6 2.6 0 1 1-5.2 0 2.6 2.6 0 0 1 5.2 0z", mark, w, fill = true)
}

/** "Ideen": a bulb whose filament lights up. */
val NavIdeas: Symbol = { ink, mark, w ->
    line("M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z", ink, w)
    line("M10 12.6l2-3.2 2 3.2", mark, w)
}

/** "Einstellungen": two sliders, one knob in the accent. */
val NavSettings: Symbol = { ink, mark, w ->
    line("M4 7h9M19 7h1M4 17h1M11 17h9", ink, w)
    line("M10.2 17a2.2 2.2 0 1 1-4.4 0 2.2 2.2 0 0 1 4.4 0z", ink, w)
    line("M18.2 7a2.2 2.2 0 1 1-4.4 0 2.2 2.2 0 0 1 4.4 0z", mark, w)
}

/** "In den Fokus nehmen": a ring with a dot. */
val FocusMark: Symbol = { ink, _, w ->
    line("M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z", ink, w)
    line("M14.6 12a2.6 2.6 0 1 1-5.2 0 2.6 2.6 0 0 1 5.2 0z", ink, w, fill = true)
}

/** "Danach": a list. */
val ListMark: Symbol = { ink, _, w -> line("M5 7h14M5 12h14M5 17h9", ink, w) }

/** "Zu Ideen" and "Idee": the bulb. */
val BulbMark: Symbol = { ink, _, w ->
    line("M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z", ink, w)
}

/** "Erledigt": a tick. */
val TickMark: Symbol = { ink, _, w -> line("M5 12.5l4.5 4.5L19 7", ink, w) }

/** "Wartet": an hourglass. */
val HourglassMark: Symbol = { ink, _, w ->
    line("M5 22h14M5 2h14M17 22v-4.172a2 2 0 0 0-.586-1.414L12 12l-4.414 4.414A2 2 0 0 0 7 17.828V22M7 2v4.172a2 2 0 0 0 .586 1.414L12 12l4.414-4.414A2 2 0 0 0 17 6.172V2", ink, w)
}

/** "In Aufgabe umwandeln": a box with a tick (A48). */
val TaskMark: Symbol = { ink, _, w -> line("M5 5h14v14H5zM8.5 12.2l2.4 2.4 4.6-5", ink, w) }

/** "Zurückstellen": down to the end of the list (A48). */
val ParkMark: Symbol = { ink, _, w -> line("M12 4v11M7.5 10.5 12 15l4.5-4.5M5 20h14", ink, w) }

/** "Löschen": a bin. */
val TrashMark: Symbol = { ink, _, w -> line("M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3", ink, w) }

/** The previous and the next entry. */
val PrevMark: Symbol = { ink, _, w -> line("M15 5l-7 7 7 7", ink, w) }
val NextMark: Symbol = { ink, _, w -> line("M9 5l7 7-7 7", ink, w) }

/** "Mehr": three dots. */
val MoreMark: Symbol = { ink, _, w -> line("M5 12h.01M12 12h.01M19 12h.01", ink, w * 1.8f) }

/** "Kaffeepause": a cup with steam (A48). */
val CupMark: Symbol = { ink, _, w ->
    line("M5 9h11v5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5zM16 10.5h1.5a2.5 2.5 0 0 1 0 5H16M8 3.5c-.6.8.6 1.7 0 2.5M11.5 3.5c-.6.8.6 1.7 0 2.5", ink, w)
}

/** Density of the lists (A50): only the title, one line, two lines of preview. */
val DensityCompact: Symbol = { ink, _, w -> line("M3 7h18M3 12h18M3 17h18", ink, w) }
val DensityNormal: Symbol = { ink, _, w -> line("M3 5h18M3 9.5h12M3 14.5h18M3 19h12", ink, w) }
val DensityFull: Symbol = { ink, _, w -> line("M3 4h18M3 7.5h13M3 11h13M3 15h18M3 18.5h13", ink, w) }

/** "Bearbeiten": a pencil. */
val EditMark: Symbol = { ink, _, w -> line("M4 20l1-4L16 5l3 3L8 19zM14 7l3 3", ink, w) }

/** A resource link: two interlocked chain rings. */
val LinkMark: Symbol = { ink, _, w ->
    line("M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71", ink, w)
    line("M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71", ink, w)
}

/** A drawn [symbol] of [size]; one colour unless [mark] differs. */
@Composable
fun SymbolIcon(symbol: Symbol, ink: Color, modifier: Modifier = Modifier, mark: Color = ink, size: androidx.compose.ui.unit.Dp = 24.dp, stroke: Float = 1.7f) {
    val u = with(LocalDensity.current) { size.toPx() / 24f }
    Canvas(modifier.then(Modifier.width(size).height(size))) { symbol(ink, mark, stroke * u) }
}

/**
 * The logo of the app as the kit draws it: the magnifier before the name, the stroke under "TASQ" (not under "LET"),
 * both in the accent colour. The name is a path, not text, so it looks the same on every phone (`kit/docs/bedienkonzept/logo/tasqlet.svg`, made by `kit/tools/logo-paths.py`). It is the field of the search:
 * at least 48 dp high, with a springy tap and a description for screen readers. [name] is only the word the description
 * is about; the drawing is the one of this app.
 */
@Composable
fun Logo(name: String, description: String, modifier: Modifier = Modifier, back: Boolean = false, onClick: () -> Unit) {
    val ink = tq.ink
    val accent = tq.accent
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val word = remember { PathParser().parsePathString(LOGO_NAME).toPath() }
    Box(
        modifier.heightIn(min = LOGO_BOX).springy(press)
            .clickable(interactionSource = press, indication = null, role = Role.Button) { tick(); onClick() }
            .semantics { contentDescription = description },
        contentAlignment = Alignment.CenterStart,
    ) {
        // The drawing is 372 by 112 units, 40 dp high; the name is moved right by 68 units to leave room for the magnifier.
        Canvas(Modifier.width((372f / 112f * LOGO_HEIGHT.value).dp).height(LOGO_HEIGHT)) {
            val s = size.height / 112f
            val w = 6.5f * s
            withTransform({ scale(s, s, pivot = Offset.Zero); translate(68f, 0f) }) { drawPath(word, ink, style = androidx.compose.ui.graphics.drawscope.Fill) }
            // Written as the kit's file does: the lens, its handle and the stroke under "TASQ".
            if (back) {
                // On a sub view the angle "‹" stands where the magnifier is, from the capitals to the stroke (A48).
                drawLine(accent, Offset(50f * s, 24f * s), Offset(26f * s, 52f * s), w, StrokeCap.Round)
                drawLine(accent, Offset(26f * s, 52f * s), Offset(50f * s, 80f * s), w, StrokeCap.Round)
            } else {
                drawCircle(accent, 23f * s, Offset(34f * s, 45f * s), style = Stroke(w))
                drawLine(accent, Offset(50.3f * s, 61.3f * s), Offset(66f * s, 77f * s), w, StrokeCap.Round)
            }
            drawLine(accent, Offset(79.8f * s, 80f * s), Offset(237.7f * s, 80f * s), w, StrokeCap.Round)
        }
    }
}

/**
 * The logo for the rail of a wide window (A54, kit `BREITE-FENSTER.md`): only the sign (magnifier, or the angle with [back]),
 * with [name] the word drawn small below it with its accent stroke. Same tap and description as [Logo].
 */
@Composable
fun RailLogo(description: String, modifier: Modifier = Modifier, back: Boolean = false, name: Boolean = false, onClick: () -> Unit) {
    val ink = tq.ink
    val accent = tq.accent
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val word = remember { PathParser().parsePathString(LOGO_NAME).toPath() }
    Box(
        modifier.heightIn(min = LOGO_BOX).width(if (name) 72.dp else LOGO_BOX).springy(press)
            .clickable(interactionSource = press, indication = null, role = Role.Button) { tick(); onClick() }
            .semantics { contentDescription = description },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.width(if (name) 64.dp else 28.dp).height(if (name) 44.dp else 28.dp)) {
            // The sign spans x 11…66 and y 22…80 of the drawing; it is scaled to [sign] and centred at the top.
            val sign = if (name) 26.dp.toPx() else size.height
            val s = sign / 58f
            val ox = size.width / 2 - 38.5f * s
            val oy = -22f * s
            val w = 6.5f * s
            fun p(x: Float, y: Float) = Offset(ox + x * s, oy + y * s)
            if (back) {
                val angle = Path().apply { moveTo(p(62f, 22f).x, p(62f, 22f).y); lineTo(p(33f, 51f).x, p(33f, 51f).y); lineTo(p(62f, 80f).x, p(62f, 80f).y) }
                drawPath(angle, accent, style = Stroke(w, cap = StrokeCap.Round, join = StrokeJoin.Round))
            } else {
                drawCircle(accent, 23f * s, p(34f, 45f), style = Stroke(w))
                drawLine(accent, p(50.3f, 61.3f), p(66f, 77f), w, StrokeCap.Round)
            }
            if (name) {
                // The word spans x 8.5…294.5 and y 24…64 of the drawing (before it is moved right for the sign).
                val n = size.width / 292f
                val nx = (size.width - 286f * n) / 2 - 8.5f * n
                val ny = size.height - 83f * n
                withTransform({ translate(nx, ny); scale(n, n, pivot = Offset.Zero) }) { drawPath(word, ink, style = androidx.compose.ui.graphics.drawscope.Fill) }
                drawLine(accent, Offset(nx + 11.8f * n, ny + 80f * n), Offset(nx + 169.7f * n, ny + 80f * n), 6.5f * n, StrokeCap.Round)
            }
        }
    }
}

/** Height of the drawing and of its tap area; the logo is centred in the area. */
val LOGO_HEIGHT = 40.dp
val LOGO_BOX = 48.dp
/** Distance from the top of the tap area to the line the name stands on: titles beside the logo stand on it too. */
val LOGO_BASELINE = (LOGO_BOX - LOGO_HEIGHT) / 2 + LOGO_HEIGHT * (64f / 112f)

/** The name of the logo as a path in the units of the drawing (from the kit's SVG). */
private const val LOGO_NAME = "M26.09 64H21.05V28.44H8.56V24.02H38.52V28.44H26.09ZM78.66 64 73.84 51.62H57.99L53.23 64H48.14L63.76 23.85H68.3L83.86 64ZM67.85 35.05Q67.68 34.6 67.29 33.42Q66.9 32.25 66.53 30.99Q66.17 29.73 65.94 29.06Q65.55 30.79 65.05 32.44Q64.54 34.1 64.21 35.05L59.67 47.14H72.33ZM121.03 53.3Q121.03 58.62 117.17 61.59Q113.3 64.56 106.75 64.56Q103.39 64.56 100.54 64.06Q97.68 63.55 95.78 62.66V57.84Q97.79 58.74 100.79 59.46Q103.78 60.19 106.98 60.19Q111.46 60.19 113.72 58.46Q115.99 56.72 115.99 53.75Q115.99 51.79 115.15 50.45Q114.31 49.1 112.27 47.96Q110.22 46.81 106.58 45.52Q101.49 43.67 98.88 40.98Q96.28 38.3 96.28 33.65Q96.28 30.46 97.9 28.19Q99.53 25.92 102.41 24.69Q105.3 23.46 109.05 23.46Q112.35 23.46 115.1 24.07Q117.84 24.69 120.08 25.7L118.51 30.01Q116.44 29.11 114 28.5Q111.57 27.88 108.94 27.88Q105.18 27.88 103.28 29.48Q101.38 31.07 101.38 33.7Q101.38 35.72 102.22 37.06Q103.06 38.41 104.96 39.47Q106.86 40.54 110.11 41.77Q113.64 43.06 116.08 44.54Q118.51 46.02 119.77 48.1Q121.03 50.17 121.03 53.3ZM172.98 43.95Q172.98 51.29 170.04 56.44Q167.1 61.59 161.34 63.55L170.91 73.52H163.69L155.96 64.5Q155.62 64.5 155.26 64.53Q154.9 64.56 154.56 64.56Q148.34 64.56 144.23 61.98Q140.11 59.41 138.1 54.76Q136.08 50.11 136.08 43.9Q136.08 37.74 138.1 33.14Q140.11 28.55 144.23 25.98Q148.34 23.4 154.62 23.4Q160.61 23.4 164.7 25.95Q168.78 28.5 170.88 33.12Q172.98 37.74 172.98 43.95ZM141.4 43.95Q141.4 51.51 144.59 55.85Q147.78 60.19 154.56 60.19Q161.39 60.19 164.53 55.85Q167.66 51.51 167.66 43.95Q167.66 36.39 164.53 32.11Q161.39 27.82 154.62 27.82Q147.84 27.82 144.62 32.11Q141.4 36.39 141.4 43.95ZM190.83 64V24.02H195.87V59.52H213.34V64ZM251.52 64H229.18V24.02H251.52V28.44H234.22V40.93H250.51V45.3H234.22V59.58H251.52ZM281.97 64H276.93V28.44H264.44V24.02H294.4V28.44H281.97Z"
