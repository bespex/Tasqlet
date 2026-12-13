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
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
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

/** The detail view of an entry (T24): title, checklist, note, links; move, delete, finish. */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DetailScreen(e: Entry, model: TasksModel, padding: PaddingValues, cannotOpen: () -> Unit, close: () -> Unit) {
    BackHandler(onBack = close)
    var more by remember { mutableStateOf(false) }
    // With the keyboard up the text gets the room: the buttons below make way, "Fertig" sits in the head.
    val typing = WindowInsets.isImeVisible
    val focusManager = LocalFocusManager.current
    Column(Modifier.fillMaxSize().background(tq.page).padding(top = padding.calculateTopPadding()).imePadding()) {
        Row(Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            RoundButton("‹", stringResource(R.string.back), onClick = close)
            Text(
                stringResource(
                    when (e.list) {
                        ListKind.FOCUS -> R.string.kind_task
                        ListKind.IDEA -> R.string.kind_idea
                    },
                ),
                color = tq.muted, fontWeight = FontWeight.SemiBold, fontSize = 16.sp,
                modifier = Modifier.weight(1f), textAlign = androidx.compose.ui.text.style.TextAlign.Center,
            )
            if (typing) {
                Box(
                    Modifier.height(48.dp).clip(RoundedCornerShape(24.dp)).clickable { focusManager.clearFocus() }.padding(horizontal = 16.dp),
                    contentAlignment = Alignment.Center,
                ) { Text(stringResource(R.string.done_editing), color = tq.accent, fontWeight = FontWeight.Bold, fontSize = 16.sp) }
            } else {
                RoundButton("⋯", stringResource(R.string.more)) { more = true }
            }
        }
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).padding(bottom = 24.dp),
        ) {
            val (title, setTitle) = rememberTyped("title:" + e.id, e.title, model.synced) { model.rename(e.id, it) }
            BasicTextField(
                value = title, onValueChange = setTitle,
                textStyle = TextStyle(fontSize = 26.sp, lineHeight = 32.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont, color = tq.ink, letterSpacing = (-0.2).sp),
                cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 6.dp),
                decorationBox = { inner ->
                    Box {
                        if (title.isEmpty()) Text(stringResource(R.string.title_hint), color = tq.muted, fontSize = 26.sp, fontFamily = TitleFont)
                        inner()
                    }
                },
            )

            Label(stringResource(R.string.label_checklist), e.steps.size, countText = "${e.steps.count { it.done }}/${e.steps.size}")
            Column(Modifier.fillMaxWidth().card(RoundedCornerShape(22.dp), lift = 4.dp).padding(horizontal = 14.dp, vertical = 4.dp)) {
                e.steps.forEachIndexed { i, s -> EditStep(e.id, s, first = i == 0, model) }
                AddStep(first = e.steps.isEmpty()) { model.addStep(e.id, it) }
            }

            Label(stringResource(R.string.label_note), 0, showCount = false)
            val (note, setNote) = rememberTyped("note:" + e.id, e.note, model.synced) { model.setNote(e.id, it) }
            NoteField(note, setNote, typing)

            Label(stringResource(R.string.label_links), e.links.size)
            EditLinks(e, model, cannotOpen)
        }
        if (!typing) Row(
            Modifier.fillMaxWidth().background(Brush.verticalGradient(listOf(tq.page.copy(alpha = 0f), tq.page)))
                .navigationBarsPadding().padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            if (e.active) {
                BigButton("● " + stringResource(R.string.in_focus), tq.surface2, tq.accent, Modifier.weight(1f)) {}
            } else {
                BigButton(stringResource(R.string.take_over), tq.accent, tq.onAccent, Modifier.weight(1f), symbol = FocusMark) { model.start(e.id); close() }
            }
            FinishButton(pulse = e.steps.isNotEmpty() && e.steps.all { it.done }, Modifier.weight(1f)) { model.finish(e.id); close() }
        }
    }
    if (more) {
        ModalBottomSheet(onDismissRequest = { more = false }, containerColor = tq.surface) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 24.dp)) {
                var first = true
                // "Wartet" and "Ist noch eine Idee" are marks: they stay in the view (A45).
                if (e.list == ListKind.FOCUS) {
                    val waiting = e.waitingMs != null
                    SheetAction("⏳", stringResource(if (waiting) R.string.stop_waiting else R.string.set_waiting), first = first, color = tq.ink) {
                        more = false; model.setWaiting(e.id, !waiting)
                    }
                    first = false
                }
                if (e.parkedMs != null) {
                    SheetAction("💡", stringResource(R.string.still_idea), first = first, color = tq.ink) {
                        more = false; model.unpark(e.id)
                    }
                    first = false
                }
                val move = listOf(
                    Triple(ListKind.FOCUS, "☰", R.string.move_focus),
                    Triple(ListKind.IDEA, "💡", R.string.move_idea),
                ).filter { it.first != e.list }
                move.forEach { (list, icon, text) ->
                    SheetAction(icon, stringResource(text), first = first, color = tq.ink) {
                        more = false; model.sendTo(e.id, list); close()
                    }
                    first = false
                }
                SheetAction("🗑", stringResource(R.string.delete), first = false, color = tq.accent) {
                    more = false; model.delete(e.id); close()
                }
            }
        }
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
        modifier = Modifier.fillMaxWidth().card(RoundedCornerShape(22.dp), lift = 4.dp).heightIn(min = 170.dp)
            .padding(horizontal = 18.dp, vertical = 16.dp).bringIntoViewRequester(requester),
        decorationBox = { inner ->
            Box {
                if (note.isEmpty()) Text(stringResource(R.string.note_hint), color = tq.muted, fontSize = 17.sp)
                inner()
            }
        },
    )
}

@Composable
private fun RoundButton(text: String, description: String, onClick: () -> Unit) {
    Box(
        Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = description, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) { Text(text, fontSize = 28.sp, color = tq.ink) }
}

@Composable
private fun SheetAction(icon: String, text: String, first: Boolean, color: Color, onClick: () -> Unit) {
    Column {
        if (!first) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        Row(
            Modifier.fillMaxWidth().heightIn(min = 62.dp).clickable(onClick = onClick).padding(horizontal = 6.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(icon, fontSize = 22.sp, modifier = Modifier.size(32.dp), textAlign = androidx.compose.ui.text.style.TextAlign.Center)
            Text(text, fontSize = 18.sp, color = color)
        }
    }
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
