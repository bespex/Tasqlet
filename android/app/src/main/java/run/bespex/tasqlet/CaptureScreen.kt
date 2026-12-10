package run.bespex.tasqlet

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.Dp
import androidx.compose.foundation.Canvas
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.tasqlet.core.CaptureTarget

/**
 * "Neu" (T25): a full screen to type or dictate into, and four big targets. The first line is
 * the title, lines with `- ` become steps, links become links; the core reads it as on the desktop.
 */
@Composable
fun CaptureScreen(padding: PaddingValues, capture: (String, CaptureTarget) -> Unit, close: () -> Unit) {
    BackHandler(onBack = close)
    var text by rememberSaveable { mutableStateOf("") }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    val empty = text.isBlank()
    val impulse = rememberImpulse()
    Column(Modifier.fillMaxSize().background(tq.page).padding(top = padding.calculateTopPadding()).imePadding().navigationBarsPadding()) {
        Row(Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = stringResource(R.string.close), onClick = close),
                contentAlignment = Alignment.Center,
            ) { Text("✕", fontSize = 22.sp, color = tq.ink) }
            Text(
                stringResource(R.string.new_entry), color = tq.muted, fontWeight = FontWeight.SemiBold, fontSize = 16.sp,
                modifier = Modifier.weight(1f), textAlign = TextAlign.Center,
            )
            Box(Modifier.size(48.dp))
        }
        BasicTextField(
            value = text, onValueChange = { text = it },
            textStyle = TextStyle(fontSize = 22.sp, lineHeight = 31.sp, color = tq.ink, fontFamily = TitleFont),
            cursorBrush = SolidColor(tq.accent),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
            modifier = Modifier.weight(1f).fillMaxWidth().padding(horizontal = 20.dp, vertical = 4.dp).focusRequester(focus),
            decorationBox = { inner ->
                Box {
                    if (text.isEmpty()) Text(stringResource(R.string.q_now), color = tq.muted, fontSize = 22.sp, fontFamily = TitleFont)
                    inner()
                }
            },
        )
        Text(
            stringResource(R.string.capture_hint), color = tq.muted, fontSize = 13.sp, lineHeight = 19.sp,
            modifier = Modifier.padding(horizontal = 20.dp, vertical = 10.dp),
        )
        val targets = listOf(
            Triple(CaptureTarget.NOW, "▶ " + stringResource(R.string.take_over), R.string.target_now),
            Triple(CaptureTarget.FOCUS, "☰ " + stringResource(R.string.target_focus_title), R.string.target_focus),
            Triple(CaptureTarget.INTERMEZZO, "⚡ " + stringResource(R.string.label_between), R.string.target_between),
            Triple(CaptureTarget.IDEA, "💡 " + stringResource(R.string.kind_idea), R.string.target_idea),
        )
        Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            targets.chunked(2).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    row.forEach { (target, title, sub) ->
                        val main = target == CaptureTarget.NOW
                        val press = remember { MutableInteractionSource() }
                        val hue = when (target) {
                            CaptureTarget.NOW -> tq.accent
                            CaptureTarget.FOCUS -> tq.accentSoft
                            CaptureTarget.INTERMEZZO -> tq.amberSoft
                            CaptureTarget.IDEA -> tq.okSoft
                        }
                        val glow = when (target) {
                            CaptureTarget.NOW, CaptureTarget.FOCUS -> tq.accent
                            CaptureTarget.INTERMEZZO -> tq.amber
                            CaptureTarget.IDEA -> tq.ok
                        }.copy(alpha = if (main) 0.45f else 0.22f)
                        Column(
                            Modifier.weight(1f).springy(press).heightIn(min = 72.dp)
                                // Faded without a layer of its own, which would cut off the glow.
                                .graphicsLayer {
                                    alpha = if (empty) 0.4f else 1f
                                    compositingStrategy = CompositingStrategy.ModulateAlpha
                                }
                                .drop(RoundedCornerShape(22.dp), hue, glow, shade = if (main) 0.18f else 0.04f)
                                .clickable(interactionSource = press, indication = null, enabled = !empty) { impulse(); capture(text, target); close() }
                                .padding(horizontal = 12.dp, vertical = 12.dp),
                            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center,
                        ) {
                            val ink = if (main) tq.onAccent else tq.ink
                            // One line; a long word ("Zwischendurch" with large system fonts) shrinks a little.
                            BasicText(
                                title, maxLines = 1,
                                style = TextStyle(color = ink, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center),
                                autoSize = TextAutoSize.StepBased(minFontSize = 12.sp, maxFontSize = 17.sp, stepSize = 0.5.sp),
                            )
                            Text(stringResource(sub), color = if (main) ink.copy(alpha = 0.85f) else tq.muted, fontSize = 12.sp)
                        }
                    }
                }
            }
        }
    }
}

/**
 * The "+" at the bottom of the task view: a round drop of the accent, lit from above, with a
 * fine light rim and a drawn plus with round ends (A35).
 */
@Composable
fun PlusButton(modifier: Modifier, onClick: () -> Unit) {
    val accent = tq.accent
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    Box(
        modifier.springy(press).size(60.dp)
            .drop(CircleShape, accent, accent.copy(alpha = 0.45f))
            .clickable(interactionSource = press, indication = null, onClickLabel = stringResource(R.string.new_entry)) { tick(); onClick() },
        contentAlignment = Alignment.Center,
    ) { DrawnPlus(tq.onAccent, 24.dp, 3.dp) }
}

/** A plus of two strokes with round ends: softer than the "+" of a font. */
@Composable
private fun DrawnPlus(color: Color, size: Dp, stroke: Dp) {
    Canvas(Modifier.size(size)) {
        val w = stroke.toPx()
        val c = this.size.width / 2
        drawLine(color, Offset(c, w / 2), Offset(c, this.size.height - w / 2), w, StrokeCap.Round)
        drawLine(color, Offset(w / 2, c), Offset(this.size.width - w / 2, c), w, StrokeCap.Round)
    }
}
