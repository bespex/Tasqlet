package run.bespex.tasqlet

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Step

/** How long typing rests before the text is saved. */
private const val SAVE_AFTER_MS = 400L

/**
 * Text typed into a field and saved after a short rest, and once more when the field leaves
 * the screen. The field keeps what was typed even where the core ignores it (blank, unchanged).
 * After a sync round brought changes ([synced]) a field without unsaved input takes the new text,
 * so typing on does not write the old one back.
 */
@Composable
private fun rememberTyped(key: String, initial: String, synced: Int, save: (String) -> Unit): Pair<String, (String) -> Unit> {
    var text by remember(key) { mutableStateOf(initial) }
    var saved by remember(key) { mutableStateOf(initial) }
    val latestSave by rememberUpdatedState(save)
    LaunchedEffect(key, synced) {
        if (text == saved && text != initial) {
            text = initial
            saved = initial
        }
    }
    LaunchedEffect(key, text) {
        if (text == saved) return@LaunchedEffect
        delay(SAVE_AFTER_MS)
        latestSave(text)
        saved = text
    }
    DisposableEffect(key) {
        onDispose { if (text != saved) latestSave(text) }
    }
    return text to { v: String -> text = v }
}

/**
 * An entry opened, like an opened mail in Maillet (A48): the head with the angle back and "⋯", then
 * title, description, links and checklist, all to edit in place, and when it was made and last changed.
 * The bar below goes to the previous and the next entry of its list, takes it into focus, converts it and
 * finishes it. Converted, the entry stays open and belongs to the other list from then on.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun DetailScreen(
    e: Entry, siblings: List<Entry>, model: TasksModel, padding: PaddingValues, cannotOpen: () -> Unit,
    open: (String) -> Unit, close: () -> Unit,
) {
    BackHandler(onBack = close)
    var more by remember { mutableStateOf(false) }
    // With the keyboard up the text gets the room: the bar below makes way, "Fertig" sits in the head.
    val typing = WindowInsets.isImeVisible
    val focusManager = LocalFocusManager.current
    val tasks = e.list == ListKind.FOCUS
    val index = siblings.indexOfFirst { it.id == e.id }.coerceAtLeast(0)
    val first = index == 0
    val last = index >= siblings.size - 1
    // After "Erledigt" and "Löschen" the next entry follows, else the previous one, else the list.
    val leave = { act: () -> Unit ->
        val then = siblings.getOrNull(index + 1) ?: siblings.getOrNull(index - 1)
        act()
        if (then != null) open(then.id) else close()
    }
    val prevName = stringResource(R.string.entry_prev)
    val nextName = stringResource(R.string.entry_next)
    Column(Modifier.fillMaxSize().background(tq.page).padding(top = padding.calculateTopPadding()).imePadding()) {
        // The same head as every view: the angle stands where the magnifier is and leads back (A48).
        Row(
            Modifier.fillMaxWidth().padding(start = 16.dp, end = 6.dp, top = HEAD_TOP, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Logo("TASQLET", stringResource(R.string.back), back = true, onClick = close)
            Box(Modifier.weight(1f))
            if (typing) {
                Box(
                    Modifier.height(48.dp).clip(RoundedCornerShape(24.dp)).clickable { focusManager.clearFocus() }.padding(horizontal = 16.dp),
                    contentAlignment = Alignment.Center,
                ) { Text(stringResource(R.string.done_editing), color = tq.accent, fontWeight = FontWeight.Bold, fontSize = 16.sp) }
            } else {
                Text("${index + 1} / ${siblings.size}", color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(end = 4.dp))
                Box {
                    Box(
                        Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = stringResource(R.string.more)) { more = true },
                        contentAlignment = Alignment.Center,
                    ) { SymbolIcon(MoreMark, tq.ink, size = 24.dp, stroke = 1.8f) }
                    DropdownMenu(more, onDismissRequest = { more = false }, containerColor = tq.surface, shape = RoundedCornerShape(18.dp)) {
                        MenuItem(FocusMark, stringResource(R.string.take_over), enabled = !first) { more = false; model.takeIntoFocus(e.id) }
                        MenuItem(if (tasks) BulbMark else TaskMark, stringResource(if (tasks) R.string.convert_to_idea else R.string.convert_to_task)) {
                            more = false; model.convert(e.id)
                        }
                        MenuItem(ParkMark, stringResource(R.string.park), enabled = !last) { more = false; model.toBack(e.id) }
                        MenuItem(TickMark, stringResource(R.string.finish), tint = tq.ok) { more = false; leave { model.finish(e.id) } }
                        var sure by remember { mutableStateOf(false) }
                        if (!sure) {
                            MenuItem(TrashMark, stringResource(R.string.delete), tint = tq.danger) { sure = true }
                        } else {
                            MenuItem(TrashMark, stringResource(R.string.sure_delete), tint = Color.White, ground = tq.danger) {
                                more = false; leave { model.delete(e.id) }
                            }
                        }
                    }
                }
            }
        }
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(bottom = 24.dp),
        ) {
            Text(
                stringResource(
                    when {
                        first && tasks -> R.string.in_focus
                        first -> R.string.idea_in_focus
                        tasks -> R.string.kind_task
                        else -> R.string.kind_idea
                    },
                ).uppercase(),
                color = if (first) tq.accent else tq.muted, fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.2.sp,
                modifier = Modifier.padding(top = 4.dp, bottom = 2.dp),
            )
            val (title, setTitle) = rememberTyped("title:" + e.id, e.title, model.synced) { model.rename(e.id, it) }
            BasicTextField(
                value = title, onValueChange = setTitle,
                textStyle = TextStyle(fontSize = 23.sp, lineHeight = 29.sp, fontWeight = FontWeight.Bold, fontFamily = TitleFont, color = tq.ink),
                cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
                decorationBox = { inner ->
                    Box {
                        if (title.isEmpty()) Text(stringResource(R.string.title_hint), color = tq.muted, fontSize = 23.sp, fontFamily = TitleFont)
                        inner()
                    }
                },
            )
            val (note, setNote) = rememberTyped("note:" + e.id, e.note, model.synced) { model.setNote(e.id, it) }
            NoteField(note, setNote, typing)

            Label(stringResource(R.string.label_links), e.links.size)
            EditLinks(e, model, cannotOpen)

            Label(stringResource(R.string.label_checklist), e.steps.size, countText = "${e.steps.count { it.done }}/${e.steps.size}")
            Column(Modifier.fillMaxWidth()) {
                e.steps.forEachIndexed { i, s -> EditStep(e.id, s, first = i == 0, model) }
                AddStep(first = e.steps.isEmpty()) { model.addStep(e.id, it) }
            }

            Text(
                stringResource(R.string.created_at, whenText(e.createdMs)) + "\n" + stringResource(R.string.edited_at, whenText(e.updatedMs)),
                color = tq.muted, fontSize = 12.5.sp, lineHeight = 20.sp, modifier = Modifier.padding(top = 28.dp),
            )
        }
        if (!typing) Row(
            Modifier.fillMaxWidth().background(tq.page).navigationBarsPadding().padding(start = 8.dp, end = 8.dp, top = 4.dp, bottom = 8.dp),
        ) {
            ActionIcon(PrevMark, null, Modifier.weight(1f).semantics { contentDescription = prevName }, enabled = !first) { open(siblings[index - 1].id) }
            ActionIcon(FocusMark, stringResource(R.string.bar_into_focus), Modifier.weight(1f), enabled = !first) { model.takeIntoFocus(e.id) }
            ActionIcon(if (tasks) BulbMark else TaskMark, stringResource(if (tasks) R.string.bar_to_idea else R.string.bar_to_task), Modifier.weight(1f)) { model.convert(e.id) }
            ActionIcon(TickMark, stringResource(R.string.bar_finish), Modifier.weight(1f), tint = tq.ok, confirm = true) { leave { model.finish(e.id) } }
            ActionIcon(NextMark, null, Modifier.weight(1f).semantics { contentDescription = nextName }, enabled = !last) { open(siblings[index + 1].id) }
        }
    }
}

/** A line of the "⋯" menu: symbol and word; what is not possible here is greyed out. */
@Composable
private fun MenuItem(symbol: Symbol, text: String, enabled: Boolean = true, tint: Color = tq.ink, ground: Color = Color.Transparent, onClick: () -> Unit) {
    DropdownMenuItem(
        text = { Text(text, fontSize = 16.sp, color = if (enabled) tint else tq.muted.copy(alpha = 0.5f), fontWeight = if (ground != Color.Transparent) FontWeight.Bold else FontWeight.Normal) },
        leadingIcon = { SymbolIcon(symbol, if (enabled) tint else tq.muted.copy(alpha = 0.5f), size = 22.dp, stroke = 1.8f) },
        enabled = enabled, onClick = onClick,
        modifier = Modifier.padding(horizontal = 6.dp).clip(RoundedCornerShape(12.dp)).background(ground),
    )
}

/** A moment as the opened entry names it: "heute, 9:12", "gestern, 18:40", else the date (A48). */
@Composable
private fun whenText(ms: Long): String {
    val zone = java.time.ZoneId.systemDefault()
    val at = java.time.Instant.ofEpochMilli(ms).atZone(zone)
    val days = java.time.temporal.ChronoUnit.DAYS.between(at.toLocalDate(), LocalToday.current)
    val time = at.format(java.time.format.DateTimeFormatter.ofLocalizedTime(java.time.format.FormatStyle.SHORT))
    return when (days) {
        0L -> stringResource(R.string.today_at, time)
        1L -> stringResource(R.string.yesterday_at, time)
        else -> at.format(java.time.format.DateTimeFormatter.ofLocalizedDate(java.time.format.FormatStyle.LONG))
    }
}

/**
 * The note: a field that follows its cursor. The text is long and the keyboard takes most of the
 * screen, so after each change (and when the keyboard comes up) the line with the cursor is
 * brought into view in the scrolling page (T39).
 */
@Composable
private fun NoteField(note: String, setNote: (String) -> Unit, keyboardUp: Boolean) {
    var value by remember { mutableStateOf(TextFieldValue(note, TextRange(note.length))) }
    // A sync round may bring a new text: take it.
    LaunchedEffect(note) { if (note != value.text) value = TextFieldValue(note, TextRange(note.length)) }
    var layout by remember { mutableStateOf<TextLayoutResult?>(null) }
    val requester = remember { BringIntoViewRequester() }
    LaunchedEffect(value.selection, layout, keyboardUp) {
        val l = layout ?: return@LaunchedEffect
        if (!keyboardUp) return@LaunchedEffect
        val at = value.selection.end.coerceIn(0, l.layoutInput.text.length)
        requester.bringIntoView(l.getCursorRect(at))
    }
    BasicTextField(
        value = value, onValueChange = { value = it; setNote(it.text) },
        onTextLayout = { layout = it },
        textStyle = TextStyle(fontSize = 17.sp, lineHeight = 25.sp, color = tq.ink, fontFamily = TitleFont),
        cursorBrush = SolidColor(tq.accent),
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
        modifier = Modifier.fillMaxWidth().heightIn(min = 72.dp)
            .padding(vertical = 6.dp).bringIntoViewRequester(requester),
        decorationBox = { inner ->
            Box {
                if (note.isEmpty()) Text(stringResource(R.string.note_hint), color = tq.muted, fontSize = 17.sp)
                inner()
            }
        },
    )
}

/** A step to tick, reword or remove. */
@Composable
private fun EditStep(id: String, s: Step, first: Boolean, model: TasksModel) {
    val (text, setText) = rememberTyped("step:" + s.id, s.text, model.synced) { model.renameStep(id, s.id, it) }
    val tick = rememberTick()
    Column {
        if (!first) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        Row(
            Modifier.fillMaxWidth().heightIn(min = 60.dp).padding(start = 4.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Tick(s.done, Modifier.clickable { tick(); model.toggleStep(id, s.id) })
            BasicTextField(
                value = text, onValueChange = { setText(it.replace("\n", "")) },
                textStyle = TextStyle(
                    fontSize = 17.sp, lineHeight = 22.sp, fontFamily = TitleFont, color = if (s.done) tq.muted else tq.ink,
                    textDecoration = if (s.done) TextDecoration.LineThrough else null,
                ),
                cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done, capitalization = KeyboardCapitalization.Sentences),
                modifier = Modifier.weight(1f).padding(vertical = 12.dp),
            )
            Box(
                Modifier.size(44.dp).clip(CircleShape).clickable { model.removeStep(id, s.id) },
                contentAlignment = Alignment.Center,
            ) { Text("×", color = tq.muted, fontSize = 22.sp) }
        }
    }
}

/** The links of an entry: open, remove, add one by pasting or typing. */
@Composable
private fun EditLinks(e: Entry, model: TasksModel, cannotOpen: () -> Unit) {
    val context = LocalContext.current
    var adding by remember(e.id) { mutableStateOf(false) }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        e.links.forEach { l ->
            Row(
                Modifier.heightIn(min = 50.dp).clip(RoundedCornerShape(16.dp)).background(tq.surface2).border(1.dp, tq.line, RoundedCornerShape(16.dp)),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    "🔗 " + l.label, fontSize = 15.sp, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.clickable { openLink(context, l.target, cannotOpen) }.padding(start = 16.dp, end = 6.dp, top = 14.dp, bottom = 14.dp),
                )
                Box(
                    Modifier.size(40.dp).clip(CircleShape).clickable { model.removeLink(e.id, l.id) },
                    contentAlignment = Alignment.Center,
                ) { Text("×", color = tq.muted, fontSize = 20.sp) }
            }
        }
        if (!adding) {
            Box(
                Modifier.heightIn(min = 50.dp).clip(RoundedCornerShape(16.dp)).background(tq.surface2)
                    .clickable { adding = true }.padding(horizontal = 16.dp),
                contentAlignment = Alignment.Center,
            ) { Text("＋ " + stringResource(R.string.add_link), color = tq.muted, fontSize = 15.sp, fontWeight = FontWeight.Medium) }
        }
    }
    if (adding) {
        var target by remember { mutableStateOf("") }
        val focus = remember { FocusRequester() }
        LaunchedEffect(Unit) { focus.requestFocus() }
        val submit = {
            if (target.isNotBlank()) model.addLink(e.id, target.trim())
            adding = false
        }
        BasicTextField(
            value = target, onValueChange = { target = it.replace("\n", "") }, singleLine = true,
            textStyle = TextStyle(fontSize = 17.sp, color = tq.ink), cursorBrush = SolidColor(tq.accent),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done, keyboardType = androidx.compose.ui.text.input.KeyboardType.Uri),
            keyboardActions = KeyboardActions(onDone = { submit() }),
            modifier = Modifier.padding(top = 10.dp).fillMaxWidth().focusRequester(focus).card(RoundedCornerShape(16.dp), lift = 3.dp).heightIn(min = 56.dp).padding(horizontal = 16.dp, vertical = 16.dp),
            decorationBox = { inner ->
                Box {
                    if (target.isEmpty()) Text(stringResource(R.string.link_hint), color = tq.muted, fontSize = 17.sp)
                    inner()
                }
            },
        )
    }
}
