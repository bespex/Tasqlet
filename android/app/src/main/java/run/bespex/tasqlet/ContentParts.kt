package run.bespex.tasqlet

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.zIndex
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.ListEnter
import run.bespex.tasqlet.core.PreviewLine
import run.bespex.tasqlet.core.Step
import run.bespex.tasqlet.core.listEnter

// The content of an entry on the phone (INHALT 3.4, A50): the description as Markdown text, the list as points to
// tick (a task) or bullet points (an idea), to reword, remove, add and move by long press and drag.

/** Size of the text of description and list: a little smaller than the title, the same in both (A50). */
internal val CONTENT_SIZE = 15.5.sp
internal val CONTENT_LINE = 22.sp

/**
 * Enter in the description: when [new] is [old] with one line break typed at the cursor, a list goes on in its
 * level and kind, and an empty point ends it (core `list_enter`). Anything else passes as typed.
 */
internal fun continueList(old: TextFieldValue, new: TextFieldValue): TextFieldValue {
    val at = new.selection.start
    val typedBreak = new.selection.collapsed && at > 0 && new.text.length == old.text.length + 1 &&
        new.text[at - 1] == '\n' && new.text.removeRange(at - 1, at) == old.text
    if (!typedBreak) return new
    val lineStart = new.text.lastIndexOf('\n', at - 2) + 1
    val left = new.text.substring(lineStart, at - 1)
    val right = new.text.substring(at, new.text.indexOf('\n', at).let { if (it < 0) new.text.length else it })
    return when (val r = listEnter(left)) {
        is ListEnter.Plain -> new
        is ListEnter.Continue -> {
            val text = new.text.substring(0, at) + r.prefix + new.text.substring(at)
            TextFieldValue(text, TextRange(at + r.prefix.length))
        }
        // On an empty point with nothing after it the point goes; the break is not kept.
        is ListEnter.End -> if (right.isNotEmpty()) new else {
            val text = new.text.substring(0, lineStart) + r.line + new.text.substring(at)
            TextFieldValue(text, TextRange(lineStart + r.line.length))
        }
    }
}

/**
 * The list of an entry: a checklist for a task, bullet points for an idea, stored alike (INHALT 3.1).
 * A point is text; tapping it opens it for rewording, clearing it removes it. A long press lifts the point and it
 * follows the finger; let go, it lands where the gap is (one `move_step`, one undo step).
 */
@Composable
internal fun StepList(e: Entry, tasks: Boolean, model: TasksModel) {
    val haptic = LocalHapticFeedback.current
    val heights = remember(e.id) { mutableStateMapOf<String, Int>() }
    var dragId by remember(e.id) { mutableStateOf<String?>(null) }
    var dragY by remember(e.id) { mutableFloatStateOf(0f) }
    var editing by remember(e.id) { mutableStateOf<String?>(null) }
    val steps by rememberUpdatedState(e.steps)

    /** Where the lifted point would land, as places from where it started. */
    fun delta(from: Int): Int {
        var d = 0
        var y = dragY
        if (y > 0) {
            for (i in from + 1 until steps.size) {
                val h = heights[steps[i].id] ?: break
                if (y < h / 2f) break
                y -= h; d++
            }
        } else {
            for (i in from - 1 downTo 0) {
                val h = heights[steps[i].id] ?: break
                if (-y < h / 2f) break
                y += h; d--
            }
        }
        return d
    }

    Column(Modifier.fillMaxWidth()) {
        val from = steps.indexOfFirst { it.id == dragId }
        val d = if (from >= 0) delta(from) else 0
        val lifted = if (from >= 0) heights[steps[from].id] ?: 0 else 0
        e.steps.forEachIndexed { i, s ->
            val dragging = s.id == dragId
            // The others make room: between the start and the landing place they move by the lifted point's height.
            val shift = when {
                from < 0 || dragging -> 0f
                d > 0 && i in from + 1..from + d -> -lifted.toFloat()
                d < 0 && i in from + d until from -> lifted.toFloat()
                else -> 0f
            }
            Box(
                Modifier
                    .onSizeChanged { heights[s.id] = it.height }
                    .zIndex(if (dragging) 1f else 0f)
                    .graphicsLayer { translationY = if (dragging) dragY else shift }
                    .then(if (dragging) Modifier.shadow(8.dp, RoundedCornerShape(12.dp)).background(tq.surface, RoundedCornerShape(12.dp)) else Modifier)
                    .pointerInput(s.id, editing) {
                        if (editing == s.id) return@pointerInput
                        detectDragGesturesAfterLongPress(
                            onDragStart = {
                                haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                dragId = s.id; dragY = 0f
                            },
                            onDrag = { change, amount -> change.consume(); dragY += amount.y },
                            onDragEnd = {
                                val at = steps.indexOfFirst { it.id == s.id }
                                val moved = if (at >= 0) delta(at) else 0
                                dragId = null; dragY = 0f
                                if (moved != 0) model.moveStep(e.id, s.id, moved)
                            },
                            onDragCancel = { dragId = null; dragY = 0f },
                        )
                    },
            ) {
                StepLine(
                    e.id, s, tasks, first = i == 0, editing = editing == s.id, model,
                    onEdit = { editing = if (it) s.id else null },
                )
            }
        }
        AddPoint(tasks, first = e.steps.isEmpty()) { model.addStep(e.id, it) }
    }
}

/** One point: the box (a task) or the bullet (an idea), the text, and ✕ to remove it. */
@Composable
private fun StepLine(
    id: String, s: Step, tasks: Boolean, first: Boolean, editing: Boolean, model: TasksModel, onEdit: (Boolean) -> Unit,
) {
    val tick = rememberTick()
    val style = TextStyle(
        fontSize = CONTENT_SIZE, lineHeight = CONTENT_LINE, fontFamily = TitleFont,
        color = if (s.done) tq.muted else tq.ink, textDecoration = if (s.done) TextDecoration.LineThrough else null,
    )
    Column {
        if (!first) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        Row(
            Modifier.fillMaxWidth().heightIn(min = 44.dp).padding(start = 2.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (tasks) {
                val label = s.text
                Tick(
                    s.done,
                    Modifier.toggleable(s.done, role = Role.Checkbox) { tick(); model.toggleStep(id, s.id) }.semantics { contentDescription = label },
                    size = 22.dp,
                )
            } else {
                // An idea is not ticked; a point ticked while it was a task stays struck through (INHALT 4.5).
                Box(Modifier.width(22.dp), contentAlignment = Alignment.Center) { Text("•", color = tq.muted, fontSize = 18.sp) }
            }
            if (editing) {
                EditPoint(id, s, style, model) { onEdit(false) }
            } else {
                Text(
                    s.text, style = style,
                    modifier = Modifier.weight(1f).padding(vertical = 10.dp)
                        .pointerInput(s.id) { detectTapGestures(onTap = { onEdit(true) }) },
                )
            }
            val remove = stringResource(R.string.remove_named, s.text)
            Box(
                Modifier.size(36.dp).clip(CircleShape).clickable(role = Role.Button) { model.removeStep(id, s.id) }.semantics { contentDescription = remove },
                contentAlignment = Alignment.Center,
            ) { Text("×", color = tq.muted, fontSize = 19.sp) }
        }
    }
}

/** The text of a point opened for rewording: saved while typing; left empty, the point goes (with "Undo"). */
@Composable
private fun androidx.compose.foundation.layout.RowScope.EditPoint(
    id: String, s: Step, style: TextStyle, model: TasksModel, done: () -> Unit,
) {
    var value by remember(s.id) { mutableStateOf(TextFieldValue(s.text, TextRange(s.text.length))) }
    var seen by remember(s.id) { mutableStateOf(false) }
    val focus = remember { FocusRequester() }
    LaunchedEffect(s.id) { focus.requestFocus() }
    val finish = {
        if (value.text.isBlank()) model.removeStep(id, s.id)
        done()
    }
    BasicTextField(
        value = value,
        onValueChange = {
            value = it.copy(text = it.text.replace("\n", ""))
            if (value.text.isNotBlank()) model.renameStep(id, s.id, value.text)
        },
        textStyle = style, cursorBrush = SolidColor(tq.accent), singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done, capitalization = KeyboardCapitalization.Sentences),
        keyboardActions = KeyboardActions(onDone = { finish() }),
        modifier = Modifier.weight(1f).padding(vertical = 10.dp).focusRequester(focus)
            .onFocusChanged { if (it.isFocused) seen = true else if (seen) finish() },
    )
}

/** The last line: a new point at the end of the list. */
@Composable
private fun AddPoint(tasks: Boolean, first: Boolean, onAdd: (String) -> Unit) {
    var text by remember { mutableStateOf("") }
    val submit = { if (text.isNotBlank()) { onAdd(text); text = "" } }
    Column {
        if (!first) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        Row(
            Modifier.fillMaxWidth().heightIn(min = 44.dp).padding(start = 2.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(Modifier.width(22.dp), contentAlignment = Alignment.Center) { Text("+", color = tq.muted, fontSize = 18.sp) }
            BasicTextField(
                value = text, onValueChange = { text = it.replace("\n", "") }, singleLine = true,
                textStyle = TextStyle(fontSize = CONTENT_SIZE, color = tq.ink, fontFamily = TitleFont), cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done, capitalization = KeyboardCapitalization.Sentences),
                keyboardActions = KeyboardActions(onDone = { submit() }),
                modifier = Modifier.weight(1f).heightIn(min = 40.dp),
                decorationBox = { inner ->
                    Box(contentAlignment = Alignment.CenterStart, modifier = Modifier.heightIn(min = 40.dp)) {
                        if (text.isEmpty()) {
                            Text(stringResource(if (tasks) R.string.add_step else R.string.add_point), color = tq.muted, fontSize = CONTENT_SIZE)
                        }
                        inner()
                    }
                },
            )
        }
    }
}

/**
 * How many lines of preview the lists show under a title (A50, as on the desktop): 0 only the title, 1 (default)
 * or 2. One choice for both lists, kept on the phone.
 */
internal object ListDensity {
    var lines by mutableIntStateOf(-1)
        private set

    fun load(context: android.content.Context) {
        if (lines < 0) lines = context.getSharedPreferences("view", android.content.Context.MODE_PRIVATE).getInt("density", 1).coerceIn(0, 2)
    }

    fun set(context: android.content.Context, n: Int) {
        lines = n
        context.getSharedPreferences("view", android.content.Context.MODE_PRIVATE).edit().putInt("density", n).apply()
    }
}

/** Three small symbols beside the head of a list: only the title, one line, two lines of preview. */
@Composable
internal fun DensitySwitch(modifier: Modifier = Modifier) {
    val context = LocalContext.current
    LaunchedEffect(Unit) { ListDensity.load(context) }
    val names = listOf(R.string.density_compact, R.string.density_normal, R.string.density_full).map { stringResource(it) }
    Row(
        modifier.clip(RoundedCornerShape(12.dp)).background(tq.surface2).padding(2.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        listOf(DensityCompact, DensityNormal, DensityFull).forEachIndexed { n, symbol ->
            val on = ListDensity.lines == n
            Box(
                Modifier.size(width = 40.dp, height = 32.dp).clip(RoundedCornerShape(10.dp))
                    .background(if (on) tq.surface else androidx.compose.ui.graphics.Color.Transparent)
                    .clickable { ListDensity.set(context, n) }.semantics { contentDescription = names[n] },
                contentAlignment = Alignment.Center,
            ) { SymbolIcon(symbol, if (on) tq.ink else tq.muted, size = 18.dp, stroke = 1.6f) }
        }
    }
}

/** The preview under a title in the lists: as many lines as the density says, points with a bullet. */
@Composable
internal fun PreviewLines(lines: List<PreviewLine>) {
    val n = ListDensity.lines.coerceAtLeast(0)
    lines.take(n).forEachIndexed { i, l ->
        Text(
            (if (l.point) "• " else "") + l.text, color = tq.muted, fontSize = 13.5.sp, lineHeight = 19.sp,
            maxLines = 1, overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
            modifier = Modifier.padding(top = if (i == 0) 2.dp else 0.dp),
        )
    }
}

/**
 * The first conflict copy (INHALT 4.8): two devices changed a description at the same time. Once per phone a
 * short explanation; "Ansehen" opens the entry. Afterwards only the mark at the description remains.
 */
@Composable
internal fun ConflictHint(overview: run.bespex.tasqlet.core.Overview, open: (String) -> Unit) {
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("hints", android.content.Context.MODE_PRIVATE) }
    var seen by remember { mutableStateOf(prefs.getBoolean("conflict", false)) }
    val entry = overview.entries.firstOrNull { it.conflict } ?: return
    if (seen) return
    val confirm = { seen = true; prefs.edit().putBoolean("conflict", true).apply() }
    androidx.compose.material3.AlertDialog(
        onDismissRequest = confirm,
        containerColor = tq.surface,
        title = { Text(stringResource(R.string.conflict_title, entry.label.ifEmpty { stringResource(R.string.untitled) })) },
        text = { Text(stringResource(R.string.conflict_text), fontSize = 15.sp, lineHeight = 21.sp) },
        confirmButton = {
            androidx.compose.material3.TextButton(onClick = { confirm(); open(entry.id) }) {
                Text(stringResource(R.string.conflict_show), color = tq.accent, fontWeight = androidx.compose.ui.text.font.FontWeight.Bold)
            }
        },
        dismissButton = {
            androidx.compose.material3.TextButton(onClick = confirm) { Text(stringResource(R.string.conflict_ok), color = tq.muted) }
        },
    )
}

/** Under the head of the description while it holds a conflict copy: what it is, in one line. */
@Composable
internal fun ConflictMark() {
    Text(
        stringResource(R.string.conflict_mark), color = tq.accent, fontSize = 12.5.sp, lineHeight = 17.sp,
        modifier = Modifier.padding(start = 6.dp, bottom = 6.dp),
    )
}
