package run.bespex.tasqlet

import run.bespex.tasqlet.kit.LocalWide

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** The colours of the picture, light and dark. */
private class Scene(
    val sky1: Color, val sky2: Color, val sun: Color, val hill1: Color, val hill2: Color, val hill3: Color,
    val cup: Color, val line: Color, val coffee: Color, val steam: Color,
)

private val LightScene = Scene(
    Color(0xFFF7E4D4), Color(0xFFFCF5EC), Color(0xFFF0AF8A), Color(0xFFEBD3C0), Color(0xFFDFBBA2), Color(0xFFD3A88C),
    Color(0xFFFFFFFF), Color(0xFF3B3530), Color(0xFF7A4B2E), Color(0xFFB7A497),
)
private val DarkScene = Scene(
    Color(0xFF231C22), Color(0xFF14121A), Color(0xFF8E4A37), Color(0xFF33262A), Color(0xFF2A1F23), Color(0xFF21191C),
    Color(0xFFECE6DD), Color(0xFF3B3530), Color(0xFF6B3F25), Color(0xFF8E8379),
)

/**
 * The coffee break (A48): a rest without tasks, a calm picture (a cup with steam before an evening
 * landscape) and "Weiter". The cup in the head or "Weiter" leads back. It is a view of the phone; the
 * tasks stay as they are.
 */
@Composable
fun PauseScreen(padding: PaddingValues, back: () -> Unit) {
    BackHandler(onBack = back)
    Column(Modifier.fillMaxSize().background(tq.page).padding(top = padding.calculateTopPadding()).padding(horizontal = 16.dp)) {
        Header(
            stringResource(R.string.pause_head), null,
            trailing = {
                val label = stringResource(R.string.pause_end)
                Box(
                    Modifier.size(44.dp).clip(RoundedCornerShape(14.dp)).background(tq.accentSoft).clickable(onClickLabel = label, onClick = back),
                    contentAlignment = Alignment.Center,
                ) { SymbolIcon(CupMark, tq.accent, size = 24.dp, stroke = 1.6f) }
            },
        )
        val words = @androidx.compose.runtime.Composable {
        Text(
            stringResource(R.string.pause_title), fontFamily = TitleFont, fontSize = 27.sp, fontWeight = FontWeight.Medium,
            modifier = Modifier.padding(top = 18.dp),
        )
        Text(
            stringResource(R.string.pause_text), color = tq.muted, fontSize = 15.sp, textAlign = TextAlign.Center,
            modifier = Modifier.padding(top = 6.dp, bottom = 26.dp),
        )
        Row(
            Modifier.clip(RoundedCornerShape(18.dp)).background(tq.accent).clickable(onClick = back).padding(horizontal = 34.dp, vertical = 15.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("▷  " + stringResource(R.string.pause_end), color = tq.onAccent, fontWeight = FontWeight.Bold, fontSize = 16.sp)
        }
        }
        // Wide (A54): the window is low, so the picture stands beside the words instead of above them.
        if (LocalWide.current) Row(
            Modifier.weight(1f).fillMaxWidth().padding(bottom = padding.calculateBottomPadding() + 16.dp),
            horizontalArrangement = Arrangement.spacedBy(40.dp, Alignment.CenterHorizontally), verticalAlignment = Alignment.CenterVertically,
        ) {
            CoffeePicture(Modifier.size(220.dp))
            Column(horizontalAlignment = Alignment.CenterHorizontally) { words() }
        } else Column(
            Modifier.weight(1f).fillMaxWidth().padding(bottom = padding.calculateBottomPadding() + 40.dp),
            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center,
        ) {
            CoffeePicture(Modifier.size(280.dp))
            words()
        }
    }
}

private val parsedScene = HashMap<String, Path>()
private fun scenePath(d: String): Path = parsedScene.getOrPut(d) { PathParser().parsePathString(d).toPath() }

/** The picture on a 300-unit grid; the steam rises slowly unless motion is reduced. */
@Composable
private fun CoffeePicture(modifier: Modifier) {
    val c = if (tq.dark) DarkScene else LightScene
    val band = tq.accent.copy(alpha = 0.75f)
    val reduced = rememberReducedMotion()
    val time = rememberInfiniteTransition(label = "steam")
    val t by time.animateFloat(0f, 1f, infiniteRepeatable(tween(7000, easing = LinearEasing), RepeatMode.Restart), label = "t")
    val round = remember { Path().apply { addOval(androidx.compose.ui.geometry.Rect(Offset(22f, 12f), Size(256f, 256f))) } }
    Canvas(modifier) {
        val u = size.width / 300f
        withTransform({ scale(u, u, pivot = Offset.Zero) }) {
            clipPath(round) {
                drawRect(Brush.verticalGradient(listOf(c.sky1, c.sky2), 0f, 300f), size = Size(300f, 300f))
                drawCircle(Brush.radialGradient(listOf(c.sun.copy(alpha = 0.55f), c.sun.copy(alpha = 0f)), Offset(196f, 128f), 70f), 70f, Offset(196f, 128f))
                drawCircle(c.sun, 26f, Offset(196f, 128f))
                fill("M0 176c40-22 80-30 120-20s70 18 100 6 60-22 80-18v156H0z", c.hill1)
                fill("M0 206c50-16 96-12 140 0s92 10 160-14v108H0z", c.hill2)
                fill("M0 236c70-12 140-8 200 4 40 8 70 4 100-4v64H0z", c.hill3)
            }
            // Three wisps of steam, one after another: up and away.
            for (k in 0..2) {
                val p = if (reduced) 0.4f else (t + k / 3f) % 1f
                val alpha = if (reduced) 0.6f else when {
                    p < 0.25f -> p / 0.25f * 0.85f
                    else -> 0.85f * (1f - (p - 0.25f) / 0.75f)
                }
                val x = 132f + 18f * k
                withTransform({ translate(0f, 14f - 40f * p) }) {
                    stroke("M${x} 196c-8-10 8-16 0-26s8-16 0-26", c.steam.copy(alpha = alpha), 3f)
                }
            }
            drawOval(Color.Black.copy(alpha = 0.1f), Offset(76f, 267f), Size(148f, 18f))
            drawOval(c.cup, Offset(80f, 257f), Size(140f, 22f))
            drawOval(c.line, Offset(80f, 257f), Size(140f, 22f), style = Stroke(2.5f))
            stroke("M196 222c22-4 30 22 6 30", c.line, 2.5f)
            stroke("M196 226c14-1 18 16 4 21", c.cup, 5f)
            fill("M100 206h100c0 34-18 58-50 58s-50-24-50-58z", c.cup)
            stroke("M100 206h100c0 34-18 58-50 58s-50-24-50-58z", c.line, 2.5f)
            stroke("M103.5 222h93", band, 3f)
            drawOval(c.coffee, Offset(100f, 198f), Size(100f, 16f))
            drawOval(c.line, Offset(100f, 198f), Size(100f, 16f), style = Stroke(2.5f))
        }
    }
}

private fun DrawScope.fill(d: String, color: Color) = drawPath(scenePath(d), color, style = Fill)
private fun DrawScope.stroke(d: String, color: Color, width: Float) =
    drawPath(scenePath(d), color, style = Stroke(width, cap = StrokeCap.Round, join = StrokeJoin.Round))
