package run.bespex.tasqlet

import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.WindowInsets

import run.bespex.tasqlet.kit.LocalWide
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.width

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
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
import androidx.compose.foundation.text.BasicTextField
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
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.tasqlet.core.Typed
import run.bespex.tasqlet.core.readTyped

/**
 * "Neu" as a form (A48): a title, a description and "Bereit als Aufgabe" (on when opened from "Im Blick",
 * off from "Ideen"); "Fokus" puts the entry on top of its list, "Eingereiht" at the end. The text gets the
 * room; checkbox and buttons sit above the keyboard. With a [draft] the text is read like the desktop's quick
 * entry, what was recognised shows below it, and text not saved is [keep]t for the next time (A59); [close] then
 * says whether some is left. Without one the text comes from another app and is taken as it is.
 */
@OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
@Composable
fun CaptureScreen(
    padding: PaddingValues, asTask: Boolean, add: (title: String, note: String, task: Boolean, front: Boolean) -> Unit,
    initialTitle: String = "", initialNote: String = "", links: List<String> = emptyList(),
    draft: Draft? = null, keep: (Draft) -> Unit = {}, close: (left: Boolean) -> Unit,
) {
    var title by rememberSaveable { mutableStateOf(draft?.title ?: initialTitle) }
    var note by rememberSaveable { mutableStateOf(draft?.note ?: initialNote) }
    val typed = remember(title, note) { if (draft == null) null else readTyped(typedText(title, note)) }
    // Kept with every change, so neither "back" nor a closed app loses it.
    val changed = { if (draft != null) keep(Draft(title, note)) }
    val leave = { close(draft != null && !Draft(title, note).blank) }
    BackHandler(onBack = leave)
    var task by rememberSaveable { mutableStateOf(asTask) }
    val focus = remember { FocusRequester() }
    // Filled in from outside, the keyboard waits: often a tap on a target is all.
    LaunchedEffect(Unit) { if (initialTitle.isEmpty()) focus.requestFocus() }
    val ready = title.isNotBlank() && typed?.empty != true
    val submit = { front: Boolean -> if (ready) { add(title.trim(), note.trim(), task, front); close(false) } }
    // Wide (A54): the way back and the title in the rail at the left, text and targets side by side.
    val wide = LocalWide.current
    SubFrame(stringResource(R.string.new_entry), leave) {
    Column(Modifier.fillMaxSize().background(tq.page).padding(top = padding.calculateTopPadding()).imePadding().navigationBarsPadding()) {
        if (wide) Box(Modifier.height(12.dp))
        else Row(Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = stringResource(R.string.close), onClick = leave),
                contentAlignment = Alignment.Center,
            ) { Text("✕", fontSize = 22.sp, color = tq.ink) }
            Text(
                stringResource(R.string.new_entry), color = tq.muted, fontWeight = FontWeight.SemiBold, fontSize = 16.sp,
                modifier = Modifier.weight(1f), textAlign = TextAlign.Center,
            )
            Box(Modifier.size(48.dp))
        }
        val tick = rememberTick()
        val fields = @Composable { modifier: Modifier ->
        Column(modifier.padding(horizontal = 20.dp)) {
            BasicTextField(
                value = title, onValueChange = { title = it.replace("\n", ""); changed() }, singleLine = true,
                textStyle = TextStyle(fontSize = 22.sp, lineHeight = 30.sp, color = tq.ink, fontFamily = TitleFont, fontWeight = FontWeight.SemiBold),
                cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Next),
                modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp).focusRequester(focus),
                decorationBox = { inner ->
                    Box {
                        if (title.isEmpty()) Text(stringResource(R.string.new_title_hint), color = tq.faint, fontSize = 22.sp, fontFamily = TitleFont)
                        inner()
                    }
                },
            )
            Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
            BasicTextField(
                value = note, onValueChange = { note = it; changed() },
                textStyle = TextStyle(fontSize = 17.sp, lineHeight = 25.sp, color = tq.ink, fontFamily = TitleFont),
                cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                modifier = Modifier.weight(1f).fillMaxWidth().padding(vertical = 10.dp),
                decorationBox = { inner ->
                    Box {
                        if (note.isEmpty()) Text(stringResource(R.string.new_note_hint), color = tq.faint, fontSize = 17.sp, fontFamily = TitleFont)
                        inner()
                    }
                },
            )
            if (typed != null) Recognised(typed, blank = Draft(title, note).blank) { title = ""; note = ""; changed(); focus.requestFocus() }
            // Links that came with shared text; they become resources of the entry.
            for (link in links) Text(
                link, color = tq.muted, fontSize = 13.sp, maxLines = 1,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis, modifier = Modifier.padding(bottom = 6.dp),
            )
        }
        }
        val readyBox = @Composable {
        // "Bereit als Aufgabe": on, the entry goes to "Im Blick"; off, it becomes an idea.
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 16.dp).clip(RoundedCornerShape(12.dp))
                .clickable(role = Role.Checkbox) { tick(); task = !task }.padding(horizontal = 4.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(11.dp),
        ) {
            Tick(task, size = 20.dp)
            Column {
                Text(stringResource(R.string.ready_as_task), fontSize = 15.5.sp)
                Text(stringResource(if (task) R.string.ready_task_sub else R.string.ready_idea_sub), color = tq.muted, fontSize = 12.5.sp)
            }
        }
        }
        // Wide (A54): the text gets the width and keeps its height above the keyboard; check box and targets stand in a
        // column at the right, under the thumb.
        if (wide) Row(Modifier.weight(1f).fillMaxWidth()) {
            fields(Modifier.weight(1f).fillMaxHeight())
            // With the keyboard up the window is low: the check box steps aside, the two targets stand side by side.
            val low = WindowInsets.isImeVisible
            Column(Modifier.width(if (low) 280.dp else 220.dp).fillMaxHeight().padding(end = 12.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(10.dp, Alignment.Bottom)) {
                if (low) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Target(FocusMark, stringResource(R.string.target_focus), main = true, enabled = ready, Modifier.weight(1f)) { submit(true) }
                    Target(ListMark, stringResource(R.string.target_queue), main = false, enabled = ready, Modifier.weight(1f)) { submit(false) }
                } else {
                    readyBox()
                    Target(FocusMark, stringResource(R.string.target_focus), main = true, enabled = ready, Modifier.fillMaxWidth()) { submit(true) }
                    Target(ListMark, stringResource(R.string.target_queue), main = false, enabled = ready, Modifier.fillMaxWidth()) { submit(false) }
                }
            }
        } else {
            fields(Modifier.weight(1f))
            readyBox()
            Row(
                Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Target(FocusMark, stringResource(R.string.target_focus), main = true, enabled = ready, Modifier.weight(1f)) { submit(true) }
                Target(ListMark, stringResource(R.string.target_queue), main = false, enabled = ready, Modifier.weight(1f)) { submit(false) }
            }
        }
    }
    }
}

/** What the core read in the text, before it is saved: the day and the links. At the right the way to drop the draft. */
@Composable
private fun Recognised(typed: Typed, blank: Boolean, drop: () -> Unit) {
    var sure by remember { mutableStateOf(false) }
    LaunchedEffect(sure) { if (sure) { kotlinx.coroutines.delay(3000); sure = false } }
    val found = listOfNotNull(typed.date?.let { "📅 " + dayText(it) }) + typed.links.map { "🔗 $it" }
    Row(Modifier.fillMaxWidth().heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(
            if (found.isEmpty()) stringResource(R.string.new_shortcuts) else found.joinToString("   "),
            color = if (found.isEmpty()) tq.faint else tq.muted, fontSize = 13.sp, lineHeight = 18.sp, maxLines = 2,
            overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis, modifier = Modifier.weight(1f),
        )
        if (!blank) Box(
            Modifier.heightIn(min = 48.dp).clip(RoundedCornerShape(12.dp))
                .clickable(role = Role.Button) { if (sure) { sure = false; drop() } else sure = true }.padding(horizontal = 10.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                stringResource(if (sure) R.string.draft_sure else R.string.draft_drop),
                color = if (sure) tq.danger else tq.muted, fontSize = 13.sp, fontWeight = FontWeight.SemiBold,
            )
        }
    }
}

/** One of the two targets: symbol and word; "Fokus" filled in the accent. */
@Composable
private fun Target(symbol: Symbol, label: String, main: Boolean, enabled: Boolean, modifier: Modifier, onClick: () -> Unit) {
    val press = remember { MutableInteractionSource() }
    val impulse = rememberImpulse()
    val shape = RoundedCornerShape(12.dp)
    val ground = if (main) tq.accent else tq.surface
    val ink = if (main) tq.onAccent else tq.ink
    Row(
        modifier.springy(press).heightIn(min = 46.dp).clip(shape)
            .background(if (enabled) ground else ground.copy(alpha = 0.4f))
            .border(1.dp, if (main) Color.Transparent else tq.line, shape)
            .clickable(enabled = enabled, interactionSource = press, indication = null, role = Role.Button) { impulse(); onClick() },
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Center,
    ) {
        SymbolIcon(symbol, if (enabled) ink else ink.copy(alpha = 0.5f), size = 18.dp, stroke = 1.8f)
        Text(label, color = if (enabled) ink else ink.copy(alpha = 0.5f), fontWeight = FontWeight.SemiBold, fontSize = 14.5.sp, modifier = Modifier.padding(start = 8.dp))
    }
}

/**
 * The "+" at the bottom of the lists: a clean, flat accent circle with a soft shadow and drawn plus.
 */
@Composable
fun PlusButton(modifier: Modifier, onClick: () -> Unit) {
    val accent = tq.accent
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val label = stringResource(R.string.new_entry)
    Box(
        modifier.springy(press).size(50.dp)
            .dropShadow(CircleShape, Shadow(radius = 12.dp, color = accent.copy(alpha = if (tq.dark) 0.35f else 0.26f), offset = DpOffset(0.dp, 4.dp)))
            .clip(CircleShape)
            .background(accent)
            .clickable(interactionSource = press, indication = null, role = Role.Button) { tick(); onClick() }
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { DrawnPlus(tq.onAccent, 21.dp, 2.5.dp) }
}

/** A plus of two strokes with round ends: softer than the "+" of a font. */
@Composable
private fun DrawnPlus(color: Color, size: androidx.compose.ui.unit.Dp, stroke: androidx.compose.ui.unit.Dp) {
    androidx.compose.foundation.Canvas(Modifier.size(size)) {
        val w = stroke.toPx()
        val c = this.size.width / 2
        drawLine(color, androidx.compose.ui.geometry.Offset(c, w / 2), androidx.compose.ui.geometry.Offset(c, this.size.height - w / 2), w, androidx.compose.ui.graphics.StrokeCap.Round)
        drawLine(color, androidx.compose.ui.geometry.Offset(w / 2, c), androidx.compose.ui.geometry.Offset(this.size.width - w / 2, c), w, androidx.compose.ui.graphics.StrokeCap.Round)
    }
}
