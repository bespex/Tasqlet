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
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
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
 * "Neu": a full screen to type or dictate into. The text gets all the room; under it sits one row
 * of three chips, the targets: Fokus, Danach, Idee (A42). The first line is the title, lines with
 * `- ` become steps, links become links; the core reads it as on the desktop. The explanation is
 * a placeholder in the empty field and a "?" in the head, not text that stays.
 */
@Composable
fun CaptureScreen(padding: PaddingValues, capture: (String, CaptureTarget) -> Unit, close: () -> Unit) {
    BackHandler(onBack = close)
    var text by rememberSaveable { mutableStateOf("") }
    var help by remember { mutableStateOf(false) }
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
            Box(
                Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = stringResource(R.string.capture_help)) { help = true },
                contentAlignment = Alignment.Center,
            ) { Text("?", fontSize = 20.sp, color = tq.muted, fontWeight = FontWeight.Medium) }
        }
        BasicTextField(
            value = text, onValueChange = { text = it },
            textStyle = TextStyle(fontSize = 22.sp, lineHeight = 31.sp, color = tq.ink, fontFamily = TitleFont),
            cursorBrush = SolidColor(tq.accent),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
            modifier = Modifier.weight(1f).fillMaxWidth().padding(horizontal = 20.dp, vertical = 4.dp).focusRequester(focus),
            decorationBox = { inner ->
                Box {
                    if (text.isEmpty()) {
                        Column {
                            Text(stringResource(R.string.q_now), color = tq.muted, fontSize = 22.sp, fontFamily = TitleFont)
                            Text(
                                stringResource(R.string.capture_hint), color = tq.muted, fontSize = 14.sp, lineHeight = 20.sp,
                                modifier = Modifier.padding(top = 12.dp),
                            )
                        }
                    }
                    inner()
                }
            },
        )
        // One row of three chips over the keyboard: Fokus takes the entry into focus at once.
        val targets = listOf(
            Triple(CaptureTarget.NOW, FocusMark, R.string.target_focus),
            Triple(CaptureTarget.FOCUS, ListMark, R.string.target_after),
            Triple(CaptureTarget.IDEA, BulbMark, R.string.target_idea),
        )
        Row(
            Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            targets.forEach { (target, symbol, label) ->
                val main = target == CaptureTarget.NOW
                val press = remember { MutableInteractionSource() }
                val hue = when (target) {
                    CaptureTarget.NOW -> tq.accent
                    CaptureTarget.IDEA -> tq.okSoft
                    else -> tq.accentSoft
                }
                val glow = when (target) {
                    CaptureTarget.IDEA -> tq.ok
                    else -> tq.accent
                }.copy(alpha = if (main) 0.45f else 0.22f)
                val ink = if (main) tq.onAccent else tq.ink
                Row(
                    Modifier.weight(1f).springy(press).heightIn(min = 48.dp)
                        // Faded without a layer of its own, which would cut off the glow.
                        .graphicsLayer {
                            alpha = if (empty) 0.4f else 1f
                            compositingStrategy = CompositingStrategy.ModulateAlpha
                        }
                        .drop(RoundedCornerShape(24.dp), hue, glow, shade = if (main) 0.18f else 0.04f)
                        .clickable(interactionSource = press, indication = null, enabled = !empty) { impulse(); capture(text, target); close() }
                        .padding(horizontal = 10.dp, vertical = 10.dp),
                    horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically,
                ) {
                    SymbolIcon(symbol, ink, size = 22.dp, stroke = 1.9f)
                    Spacer(Modifier.width(6.dp))
                    BasicText(
                        stringResource(label), maxLines = 1,
                        style = TextStyle(color = ink, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center),
                        autoSize = TextAutoSize.StepBased(minFontSize = 12.sp, maxFontSize = 16.sp, stepSize = 0.5.sp),
                    )
                }
            }
        }
    }
    if (help) {
        AlertDialog(
            onDismissRequest = { help = false },
            title = { Text(stringResource(R.string.capture_help_title)) },
            text = { Text(stringResource(R.string.capture_hint)) },
            confirmButton = { TextButton({ help = false }) { Text(stringResource(R.string.close)) } },
            containerColor = tq.surface,
        )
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
