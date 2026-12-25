package run.bespex.tasqlet

import androidx.compose.foundation.layout.fillMaxHeight
import run.bespex.tasqlet.kit.LocalWide
import run.bespex.tasqlet.kit.TWO_COLUMNS

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.Link
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Overview
import run.bespex.tasqlet.core.Step
import kotlin.math.roundToInt

/** What the lists can do; each goes through the core (A48). */
class TaskActions(
    /** "In den Fokus nehmen": on top of its own list. */
    val focus: (String) -> Unit,
    /** `quiet`: from the card, whose message waits for the moment of rest. */
    val finish: (String, Boolean) -> Unit,
    val toggleStep: (String, String) -> Unit,
    val addStep: (String, String) -> Unit,
    /** "Umwandeln": task to idea, idea to task. */
    val convert: (String) -> Unit,
    /** "Zurückstellen": to the end of its own list. */
    val toBack: (String) -> Unit,
    val delete: (String) -> Unit,
    val cannotOpen: () -> Unit,
    val open: (String) -> Unit,
)

/** The phases of the moment of finishing (Tasqlet R7): the card glides away, its place rests, the next rises. */
private enum class Phase { GLIDE, REST, RISE }

private data class Moment(val entry: Entry, val height: Int, val phase: Phase)

/**
 * "Im Blick" and "Ideen", built alike (A48): the card of the entry in focus on top, the others below as a
 * plain list. [onDone] is the number of what was done today, [onPause] the cup in the head of "Im Blick".
 */
@Composable
fun EntriesScreen(kind: ListKind, overview: Overview, actions: TaskActions, padding: PaddingValues, onDone: (() -> Unit)? = null, onPause: (() -> Unit)? = null) {
    val context = androidx.compose.ui.platform.LocalContext.current
    LaunchedEffect(Unit) { ListDensity.load(context) }
    val uiPrefs = remember(context) { context.getSharedPreferences("tasqlet_ui", android.content.Context.MODE_PRIVATE) }
    var swipeHintSeen by remember { mutableStateOf(uiPrefs.getBoolean("swipe_hint_seen", false)) }
    val dismissSwipeHint = {
        if (!swipeHintSeen) {
            swipeHintSeen = true
            uiPrefs.edit().putBoolean("swipe_hint_seen", true).apply()
        }
    }
    val entries = overview.entries.filter { it.list == kind }
    val tasks = kind == ListKind.FOCUS
    val list = rememberLazyListState()
    // A new entry on top ("In den Fokus nehmen", "Erledigt", undo): show it.
    val top = entries.firstOrNull()?.id
    var shownTop by remember(kind) { mutableStateOf(top) }
    LaunchedEffect(top) {
        if (top != shownTop) {
            shownTop = top
            list.animateScrollToItem(0)
        }
    }
    // The moment of finishing: the core has changed at once; this is only what is drawn. Glide 0 to 480 ms,
    // the place rests until 1000 ms, the next one rises. A touch ends it; reduced motion drops the gliding.
    var moment by remember(kind) { mutableStateOf<Moment?>(null) }
    var heroHeight by remember { mutableStateOf(0) }
    val reduced = rememberReducedMotion()
    LaunchedEffect(moment?.entry?.id) {
        val m = moment ?: return@LaunchedEffect
        delay(480)
        moment = moment?.copy(phase = Phase.REST)
        delay(520)
        moment = moment?.copy(phase = Phase.RISE)
        delay(250)
        moment = null
    }
    val finishTop = { e: Entry ->
        moment = Moment(e, heroHeight, Phase.GLIDE)
        actions.finish(e.id, true)
    }
    val holding = moment?.let { it.phase != Phase.RISE } ?: false
    // The rest without the finished entry, which is still in the data until the core has answered.
    val rest = if (holding) entries.filter { it.id != moment?.entry?.id } else entries.drop(1)
    Box(
        Modifier.fillMaxSize().pointerInput(Unit) {
            // Any touch cuts the sequence short; it is only observed, the touch goes on to its target.
            awaitEachGesture {
                awaitPointerEvent(PointerEventPass.Initial)
                if (moment != null) moment = null
            }
        },
    ) {
        val heroPart: androidx.compose.foundation.lazy.LazyListScope.() -> Unit = {
            val m = moment
            if (holding && m != null) {
                item(key = "gone") {
                    if (m.phase == Phase.GLIDE) {
                        val slide = remember { Animatable(0f) }
                        LaunchedEffect(Unit) { delay(180); slide.animateTo(1f, tween(300)) }
                        val px = with(LocalDensity.current) { 24.dp.toPx() }
                        Box(Modifier.graphicsLayer { translationX = if (reduced) 0f else px * slide.value; alpha = 1f - slide.value }) {
                            FocusCard(m.entry, kind, entries.size, actions, onFinish = {})
                        }
                    } else {
                        Spacer(Modifier.fillMaxWidth().height(with(LocalDensity.current) { m.height.toDp() }))
                    }
                }
            } else if (entries.isEmpty()) {
                item(key = "empty") { Empty(tasks) }
            } else {
                item(key = "hero:" + entries[0].id) {
                    val e = entries[0]
                    val rise = remember { Animatable(if (moment != null) 0f else 1f) }
                    LaunchedEffect(Unit) { rise.animateTo(1f, tween(250)) }
                    val px = with(LocalDensity.current) { 10.dp.toPx() }
                    // No swipes on the card: its buttons say what it can do (A48).
                    Box(
                        Modifier.onSizeChanged { heroHeight = it.height }
                            .graphicsLayer { alpha = rise.value; translationY = if (reduced) 0f else px * (1f - rise.value) },
                    ) { FocusCard(e, kind, entries.size, actions) { finishTop(e) } }
                }
            }
        }
        val restPart: androidx.compose.foundation.lazy.LazyListScope.() -> Unit = {
            if (rest.isNotEmpty()) {
                if (!swipeHintSeen) {
                    item(key = "swipe_hint") {
                        Row(
                            Modifier.fillMaxWidth().padding(top = 10.dp)
                                .clip(RoundedCornerShape(12.dp)).background(tq.surface2)
                                .padding(start = 12.dp, end = 6.dp, top = 7.dp, bottom = 7.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                stringResource(R.string.swipe_hint),
                                color = tq.muted, fontSize = 12.5.sp, lineHeight = 17.sp,
                                modifier = Modifier.weight(1f),
                            )
                            Box(
                                Modifier.size(28.dp).clip(RoundedCornerShape(8.dp))
                                    .clickable(onClickLabel = stringResource(R.string.close), onClick = dismissSwipeHint),
                                contentAlignment = Alignment.Center,
                            ) { Text("×", color = tq.muted, fontSize = 16.sp, fontWeight = FontWeight.Medium) }
                        }
                    }
                }
                item(key = "after") {
                    Row(verticalAlignment = Alignment.Bottom) {
                        Box(Modifier.weight(1f)) { Label(stringResource(if (tasks) R.string.label_after else R.string.label_more_ideas), rest.size) }
                        DensitySwitch(Modifier.padding(start = 8.dp, bottom = 6.dp))
                    }
                }
                itemsIndexed(rest, key = { _, e -> e.id }) { i, e ->
                    if (i > 0) Hairline()
                    EntryRow(e, i + 2, kind, actions, onSwiped = dismissSwipeHint)
                }
            }
        }
        val room = barRoom()
        // Wide (A54): the card in focus on the left, the rest beside it, each column scrolling on its own; alone, the card
        // keeps the whole width.
        androidx.compose.foundation.layout.BoxWithConstraints(Modifier.fillMaxSize()) {
            if (LocalWide.current && rest.isNotEmpty() && maxWidth >= TWO_COLUMNS) Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(24.dp)) {
                LazyColumn(
                    state = list,
                    modifier = Modifier.weight(1f).fillMaxHeight(),
                    contentPadding = PaddingValues(start = 16.dp, top = padding.calculateTopPadding(), bottom = padding.calculateBottomPadding() + room),
                ) {
                    item(key = "title") { ListHeader(tasks, entries.size, overview.doneToday.toInt(), onDone, onPause) }
                    heroPart()
                }
                LazyColumn(
                    modifier = Modifier.weight(1f).fillMaxHeight(),
                    contentPadding = PaddingValues(end = 16.dp, top = padding.calculateTopPadding(), bottom = padding.calculateBottomPadding() + room),
                ) {
                    // The label of the rest stands level with the card's top edge.
                    item(key = "level") { Spacer(Modifier.height(36.dp)) }
                    restPart()
                }
            } else LazyColumn(
                state = list,
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(
                    start = 16.dp, end = 16.dp,
                    top = padding.calculateTopPadding(),
                    bottom = padding.calculateBottomPadding() + room,
                ),
            ) {
                item(key = "title") { ListHeader(tasks, entries.size, overview.doneToday.toInt(), onDone, onPause) }
                heroPart()
                restPart()
            }
        }
        // The status bar stays readable over scrolled content.
        Box(
            Modifier.fillMaxWidth().height(padding.calculateTopPadding() + 12.dp)
                .background(Brush.verticalGradient(0.6f to tq.page, 1f to tq.page.copy(alpha = 0f))),
        )
    }
}

/** The head: the title, what is there and (in "Im Blick") what was done today, which leads there; the cup opens the break. */
@Composable
private fun ListHeader(tasks: Boolean, count: Int, doneToday: Int, onDone: (() -> Unit)?, onPause: (() -> Unit)?) {
    val parts = buildList {
        if (count > 0) add(pluralStringResource(if (tasks) R.plurals.sub_open else R.plurals.ideas_count, count, count))
        // Confirms, does not evaluate; only here, not again at the foot (A48).
        if (tasks && doneToday > 0) add(stringResource(R.string.done_today_short, doneToday))
    }
    Header(
        stringResource(if (tasks) R.string.tab_tasks else R.string.tab_ideas),
        parts.joinToString(" · ").ifEmpty { null },
        onDetail = if (tasks && doneToday > 0) onDone else null,
        trailing = onPause?.let { pause ->
            {
                val label = stringResource(R.string.pause_open)
                // The title's capitals stand about 4 dp above the middle of this 44 dp box: lift the cup to them.
                Box(
                    Modifier.offset(y = (-4).dp).size(44.dp).clip(RoundedCornerShape(14.dp))
                        .clickable(onClickLabel = label, onClick = pause)
                        .semantics { contentDescription = label },
                    contentAlignment = Alignment.Center,
                ) { SymbolIcon(CupMark, tq.muted, size = 24.dp, stroke = 1.6f) }
            }
        },
    )
}

/** Nothing there: one calm sentence in the serif, much white. */
@Composable
private fun Empty(tasks: Boolean) {
    val lines = stringResource(if (tasks) R.string.empty_focus else R.string.empty_ideas).split("\n")
    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 84.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Text(lines[0], fontFamily = TitleFont, fontSize = 26.sp, lineHeight = 34.sp, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center)
        if (lines.size > 1) {
            Text(lines[1], color = tq.muted, fontSize = 15.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 18.dp))
        }
    }
}

// ---- focus card -----------------------------------------------------------------------------

/**
 * The card of the entry in focus (C+): a flat index card with a short accent dash at the top left,
 * a progress hairline that fills as steps are ticked, up to four steps shown on the card, and a
 * quiet footer with three secondary icons and a clear "Erledigt" pill on the right.
 */
@Composable
private fun FocusCard(e: Entry, kind: ListKind, count: Int, actions: TaskActions, onFinish: () -> Unit) {
    val tasks = kind == ListKind.FOCUS
    val done = e.steps.count { it.done }
    val total = e.steps.size
    val allDone = !tasks || total == 0 || done == total
    val share by animateFloatAsState(if (total == 0) 0f else done.toFloat() / total, tween(280), label = "prog")
    val shownSteps = remember(e.steps, tasks) {
        if (!tasks || e.steps.size <= 4) e.steps
        else (e.steps.filter { !it.done } + e.steps.filter { it.done }).take(4)
    }
    val hiddenSteps = e.steps.size - shownSteps.size

    Column(
        Modifier.fillMaxWidth().padding(bottom = 4.dp).card(RoundedCornerShape(16.dp), lift = 4.dp),
    ) {
        // Short accent dash echoing the TASQLET logo.
        Box(
            Modifier.padding(start = 16.dp).width(44.dp).height(2.5.dp)
                .clip(RoundedCornerShape(bottomStart = 2.dp, bottomEnd = 2.dp))
                .background(if (tasks) tq.accent else tq.amber),
        )
        // Everything above the steps opens the entry; links keep their own tap.
        Column(
            Modifier.fillMaxWidth().clickable(onClickLabel = stringResource(R.string.edit)) { actions.open(e.id) }
                .padding(start = 16.dp, end = 16.dp, top = 10.dp, bottom = 10.dp),
        ) {
            Row(Modifier.padding(bottom = 5.dp), verticalAlignment = Alignment.CenterVertically) {
                SymbolIcon(if (tasks) FocusMark else BulbMark, if (tasks) tq.accent else tq.amber, size = 13.dp, stroke = 2f)
                Text(
                    stringResource(if (tasks) R.string.in_focus else R.string.idea_in_focus).uppercase(),
                    color = if (tasks) tq.accent else tq.amber, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.1.sp,
                    modifier = Modifier.padding(start = 6.dp).weight(1f),
                )
                e.date?.let { Text(dayText(it), color = tq.muted, fontSize = 12.5.sp, modifier = Modifier.padding(end = if (total > 0) 10.dp else 0.dp)) }
                if (total > 0) Text("$done/$total", color = tq.faint, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
            }
            Text(
                e.label.ifEmpty { stringResource(R.string.untitled) }, fontSize = 20.sp, lineHeight = 25.sp, fontWeight = FontWeight.SemiBold, fontFamily = TitleFont,
                modifier = Modifier.fillMaxWidth().padding(bottom = if (e.note.isNotBlank() || e.links.isNotEmpty()) 4.dp else 0.dp),
            )
            if (e.note.isNotBlank()) {
                Text(
                    e.note.trim(), color = tq.muted, fontSize = 14.5.sp, lineHeight = 21.sp, fontFamily = TitleFont,
                    maxLines = 2, overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.fillMaxWidth().padding(bottom = if (e.links.isNotEmpty()) 6.dp else 0.dp),
                )
            }
            if (e.links.isNotEmpty()) Links(e.links, actions.cannotOpen)
        }
        // Progress hairline separating the header from the checklist.
        if (tasks && total > 0) {
            Box(Modifier.fillMaxWidth().height(2.dp).background(tq.line)) {
                Box(Modifier.fillMaxWidth(share).height(2.dp).background(tq.ok))
            }
        } else {
            Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        }
        // Lightly tinted checklist area.
        Column(
            Modifier.fillMaxWidth().background(tq.ink.copy(alpha = 0.03f))
                .padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 6.dp),
        ) {
            shownSteps.forEachIndexed { i, s -> StepRow(s, first = i == 0, tasks) { actions.toggleStep(e.id, s.id) } }
            if (hiddenSteps > 0) {
                Text(
                    pluralStringResource(R.plurals.more_steps, hiddenSteps, hiddenSteps),
                    color = tq.muted, fontSize = 12.5.sp,
                    modifier = Modifier.fillMaxWidth().clickable { actions.open(e.id) }
                        .padding(start = 29.dp, top = 4.dp, bottom = 4.dp),
                )
            }
            AddStep(first = shownSteps.isEmpty(), tasks) { actions.addStep(e.id, it) }
        }
        Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        // Quiet footer: secondary icons on the left, "Erledigt" pill on the right.
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            CardIcon(
                if (tasks) BulbMark else TaskMark,
                stringResource(if (tasks) R.string.convert_to_idea else R.string.convert_to_task),
            ) { actions.convert(e.id) }
            CardIcon(ParkMark, stringResource(R.string.park), enabled = count > 1) { actions.toBack(e.id) }
            CardDeleteIcon { actions.delete(e.id) }
            Spacer(Modifier.weight(1f))
            val okBg by animateColorAsState(if (allDone) tq.ok else tq.okSoft, tween(200), label = "okBg")
            val okFg by animateColorAsState(if (allDone) tq.onOk else tq.ok, tween(200), label = "okFg")
            val okPress = remember { MutableInteractionSource() }
            val confirmed = rememberConfirm()
            Row(
                Modifier.height(34.dp).springy(okPress).clip(RoundedCornerShape(10.dp))
                    .background(okBg)
                    .clickable(interactionSource = okPress, indication = null, role = Role.Button) { confirmed(); onFinish() }
                    .padding(horizontal = 13.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                SymbolIcon(TickMark, okFg, size = 15.dp, stroke = 2.2f)
                Text(stringResource(R.string.bar_finish), color = okFg, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            }
        }
    }
}

/** A quiet secondary icon in the focus card's footer. */
@Composable
private fun CardIcon(symbol: Symbol, description: String, enabled: Boolean = true, onClick: () -> Unit) {
    val press = remember { MutableInteractionSource() }
    val impulse = rememberImpulse()
    val ink = if (enabled) tq.muted else tq.muted.copy(alpha = 0.35f)
    Box(
        Modifier.size(width = 38.dp, height = 34.dp).clip(RoundedCornerShape(10.dp)).springy(press)
            .clickable(enabled = enabled, interactionSource = press, indication = null, role = Role.Button) { impulse(); onClick() }
            .semantics { contentDescription = description },
        contentAlignment = Alignment.Center,
    ) { SymbolIcon(symbol, ink, size = 19.dp, stroke = 1.6f) }
}

/** Inline delete confirmation on the focus card: turns into a compact red "Sicher?" pill for three seconds. */
@Composable
private fun CardDeleteIcon(onDelete: () -> Unit) {
    var sure by remember { mutableStateOf(false) }
    LaunchedEffect(sure) { if (sure) { delay(3000); sure = false } }
    if (!sure) {
        CardIcon(TrashMark, stringResource(R.string.delete)) { sure = true }
    } else {
        Box(
            Modifier.height(32.dp).clip(RoundedCornerShape(9.dp)).background(tq.danger)
                .clickable(role = Role.Button) { sure = false; onDelete() }
                .padding(horizontal = 12.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(stringResource(R.string.sure), color = Color.White, fontWeight = FontWeight.Bold, fontSize = 12.5.sp)
        }
    }
}

/**
 * A verb in the detail bar or wide rail: a drawn symbol and one short word below it; without a
 * label (previous, next) only the symbol, its name read out by TalkBack.
 */
@Composable
internal fun ActionIcon(
    symbol: Symbol, label: String?, modifier: Modifier = Modifier, tint: Color = tq.ink, enabled: Boolean = true,
    confirm: Boolean = false, onClick: () -> Unit,
) {
    val press = remember { MutableInteractionSource() }
    val impulse = rememberImpulse()
    val confirmed = rememberConfirm()
    val ink = if (enabled) tint else tq.muted.copy(alpha = 0.4f)
    Column(
        modifier.heightIn(min = 52.dp).clip(RoundedCornerShape(14.dp)).springy(press)
            .clickable(enabled = enabled, interactionSource = press, indication = null) { if (confirm) confirmed() else impulse(); onClick() }
            .padding(vertical = 5.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center,
    ) {
        SymbolIcon(symbol, ink, size = 21.dp, stroke = 1.7f)
        if (label != null) {
            Text(
                label, color = if (enabled) (if (tint == tq.ink) tq.muted else tint) else ink, fontSize = 11.sp, lineHeight = 13.sp,
                maxLines = 1, textAlign = TextAlign.Center, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 3.dp),
            )
        }
    }
}

/** The box of a step, green with a tick when done. */
@Composable
internal fun Tick(done: Boolean, modifier: Modifier = Modifier, size: androidx.compose.ui.unit.Dp = 20.dp) {
    val pop by animateFloatAsState(if (done) 1f else 0.94f, spring(dampingRatio = 0.35f, stiffness = 600f), label = "pop")
    Box(
        modifier.size(size).scale(pop).clip(RoundedCornerShape(size * 0.30f))
            .background(if (done) tq.ok else Color.Transparent)
            .border(1.6.dp, if (done) tq.ok else tq.muted, RoundedCornerShape(size * 0.30f)),
        contentAlignment = Alignment.Center,
    ) { if (done) SymbolIcon(TickMark, tq.onOk, size = size * 0.68f, stroke = 2.6f) }
}

@Composable
private fun StepRow(s: Step, first: Boolean, tasks: Boolean, onToggle: () -> Unit) {
    val tick = rememberTick()
    Row(
        Modifier.fillMaxWidth().heightIn(min = 38.dp)
            .then(if (tasks) Modifier.toggleable(s.done, role = Role.Checkbox) { tick(); onToggle() } else Modifier)
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        // An idea has bullet points, not ticked there (INHALT 4.5).
        if (tasks) Tick(s.done, size = 19.dp)
        else Box(Modifier.width(19.dp), contentAlignment = Alignment.Center) { Text("•", color = tq.muted, fontSize = 16.sp) }
        Text(
            s.text, fontSize = 15.sp, lineHeight = 20.sp, fontFamily = TitleFont, modifier = Modifier.weight(1f),
            color = if (s.done) tq.faint else tq.ink,
            textDecoration = if (s.done) TextDecoration.LineThrough else null,
        )
    }
}

@Composable
internal fun AddStep(first: Boolean, tasks: Boolean = true, onAdd: (String) -> Unit) {
    var text by remember { mutableStateOf("") }
    val submit = { if (text.isNotBlank()) { onAdd(text); text = "" } }
    Row(
        Modifier.fillMaxWidth().heightIn(min = 36.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(Modifier.width(19.dp), contentAlignment = Alignment.Center) { Text("+", color = tq.muted, fontSize = 16.sp) }
        BasicTextField(
            value = text, onValueChange = { text = it.replace("\n", "") }, singleLine = true,
            textStyle = TextStyle(fontSize = 14.5.sp, color = tq.ink, fontFamily = TitleFont), cursorBrush = SolidColor(tq.accent),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { submit() }),
            modifier = Modifier.weight(1f).heightIn(min = 34.dp),
            decorationBox = { inner ->
                Box(contentAlignment = Alignment.CenterStart, modifier = Modifier.heightIn(min = 34.dp)) {
                    if (text.isEmpty()) Text(stringResource(if (tasks) R.string.add_step else R.string.add_point), color = tq.faint, fontSize = 14.5.sp)
                    inner()
                }
            },
        )
    }
}

@Composable
internal fun Links(links: List<Link>, cannotOpen: () -> Unit) {
    val context = LocalContext.current
    FlowRow(Modifier.padding(top = 2.dp), horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        links.forEach { l ->
            Row(
                Modifier.heightIn(min = 28.dp).clip(RoundedCornerShape(8.dp)).background(tq.surface2)
                    .clickable { openLink(context, l.target, cannotOpen) }
                    .padding(horizontal = 9.dp, vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                SymbolIcon(LinkMark, tq.muted, size = 13.dp, stroke = 1.8f)
                Text(l.label, color = tq.muted, fontSize = 12.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

@Composable
internal fun BigButton(
    text: String, bg: Color, fg: Color, modifier: Modifier, description: String? = null, symbol: Symbol? = null,
    onClick: () -> Unit,
) {
    val impulse = rememberImpulse()
    val press = remember { MutableInteractionSource() }
    Button(
        onClick = { impulse(); onClick() }, shape = RoundedCornerShape(18.dp), interactionSource = press,
        modifier = modifier.springy(press).heightIn(min = 56.dp).semantics { if (description != null) contentDescription = description },
        colors = ButtonDefaults.buttonColors(containerColor = bg, contentColor = fg),
    ) {
        if (symbol != null) SymbolIcon(symbol, fg, size = 24.dp, stroke = 1.9f)
        if (symbol != null && text.isNotEmpty()) Spacer(Modifier.size(8.dp))
        if (text.isNotEmpty()) {
            Text(
                text, fontWeight = FontWeight.Bold, fontSize = if (text.length <= 2) 22.sp else if (text.length > 14) 14.sp else 16.sp,
                lineHeight = 18.sp, textAlign = TextAlign.Center, maxLines = 2,
            )
        }
    }
}

// ---- list ---------------------------------------------------------------------------------------

/** Where the text of a row begins, right of the badge; the hairlines start here too. */
private val TEXT_START = 46.dp

@Composable
private fun Hairline() {
    Box(Modifier.padding(start = TEXT_START).fillMaxWidth().height(1.dp).background(tq.line))
}

/**
 * An entry under the card, as a plain line like a mail in Maillet (A48): the badge, the title, then the open
 * steps or else the text, two lines at most and not to tick. A tap opens it, right finishes it, left
 * converts it, a long press takes it into focus.
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun EntryRow(e: Entry, number: Int, kind: ListKind, actions: TaskActions, onSwiped: () -> Unit = {}) {
    val haptic = LocalHapticFeedback.current
    val tasks = kind == ListKind.FOCUS
    // Finishing by swipe asks first: the phone shows nothing done afterwards (A52).
    var asking by remember { mutableStateOf(false) }
    if (asking) {
        androidx.compose.material3.AlertDialog(
            onDismissRequest = { asking = false },
            title = { Text(stringResource(R.string.finish_ask, e.label.ifEmpty { stringResource(R.string.untitled) })) },
            confirmButton = {
                androidx.compose.material3.TextButton(onClick = { asking = false; actions.finish(e.id, false) }) { Text(stringResource(R.string.finish)) }
            },
            dismissButton = {
                androidx.compose.material3.TextButton(onClick = { asking = false }) { Text(stringResource(R.string.cancel)) }
            },
        )
    }
    SwipeRow(
        right = SwipeAction(stringResource(R.string.finish), TickMark, tq.okSoft, tq.ok) { onSwiped(); asking = true },
        left = SwipeAction(
            stringResource(if (tasks) R.string.to_idea_short else R.string.to_task_short),
            if (tasks) BulbMark else TaskMark, if (tasks) tq.amberSoft else tq.accentSoft, if (tasks) tq.amber else tq.accent,
        ) { onSwiped(); actions.convert(e.id) },
        shape = RoundedCornerShape(14.dp), gap = 0.dp, plain = true,
    ) {
        Row(
            Modifier.fillMaxWidth().background(tq.page)
                .combinedClickable(
                    onClick = { actions.open(e.id) },
                    onLongClickLabel = stringResource(R.string.take_over),
                    onLongClick = { haptic.performHapticFeedback(HapticFeedbackType.LongPress); actions.focus(e.id) },
                )
                .padding(start = 2.dp, end = 6.dp, top = 10.dp, bottom = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Badge(e, number.toString(), tq.surface2, tq.muted)
            Column(Modifier.weight(1f)) {
                // Title and preview come from the core, without Markdown (INHALT 4.9, 4.11).
                Text(
                    e.label.ifEmpty { stringResource(R.string.untitled) }, fontSize = 16.sp, lineHeight = 21.sp, fontFamily = TitleFont,
                    maxLines = 1, overflow = TextOverflow.Ellipsis,
                )
                PreviewLines(e.preview)
            }
            // The noted day, quiet at the right (D2).
            e.date?.let { Text(dayText(it), color = tq.muted, fontSize = 12.5.sp, lineHeight = 21.sp) }
        }
    }
}

/**
 * The mark at the start of a row: the title's emoji, a thin progress ring with the step count,
 * or a quiet number without a heavy circle.
 */
@Composable
internal fun Badge(e: Entry, mark: String, fill: Color, ink: Color) {
    val total = e.steps.size
    val share by animateFloatAsState(
        if (total == 0) 0f else e.steps.count { it.done }.toFloat() / total, tween(300), label = "ring",
    )
    val track = tq.surface3
    val ok = tq.ok
    val icon = e.icon
    Box(
        Modifier.size(34.dp).drawBehind {
            if (total > 0 && icon == null) {
                val w = 2.2.dp.toPx()
                val inset = w / 2
                val arcSize = Size(size.width - w, size.height - w)
                drawArc(track, 0f, 360f, false, Offset(inset, inset), arcSize, style = Stroke(w))
                drawArc(ok, -90f, 360f * share, false, Offset(inset, inset), arcSize, style = Stroke(w, cap = StrokeCap.Round))
            }
        },
        contentAlignment = Alignment.Center,
    ) {
        if (icon != null) Text(icon, fontSize = 17.sp)
        else if (total > 0) Text("${e.steps.count { it.done }}/$total", color = ink, fontSize = 10.sp, fontWeight = FontWeight.Bold)
        else Text(mark, color = tq.faint, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
    }
}

/** What a swipe does: the word and symbol on the ground that shows behind the row, and the action. */
class SwipeAction(val label: String, val symbol: Symbol, val ground: Color, val ink: Color, val confirm: Boolean = false, val run: () -> Unit)

/**
 * A row that can be swiped sideways: right finishes, left converts (A48). A swipe past the threshold
 * slides the row out and runs the action once; the row then springs back, whatever the action does with
 * the list. A side without an action does not move. A [plain] row brings its own look.
 */
@Composable
internal fun SwipeRow(
    right: SwipeAction?, left: SwipeAction?, shape: androidx.compose.ui.graphics.Shape = RoundedCornerShape(22.dp),
    plain: Boolean = false, gap: androidx.compose.ui.unit.Dp = 10.dp, content: @Composable () -> Unit,
) {
    // The drag sets the offset directly; only the release animates, so no late drag event can
    // cancel the slide-out before the action runs.
    var x by remember { mutableFloatStateOf(0f) }
    val threshold = with(LocalDensity.current) { 110.dp.toPx() }
    var width by remember { mutableStateOf(0) }
    val rightNow by rememberUpdatedState(right)
    val leftNow by rememberUpdatedState(left)
    val impulse = rememberImpulse()
    val confirmed = rememberConfirm()
    Box(Modifier.padding(bottom = gap).fillMaxWidth().onSizeChanged { width = it.width }) {
        val shown = if (x > 0) right else if (x < 0) left else null
        if (shown != null) {
            Box(
                Modifier.matchParentSize().clip(shape).background(shown.ground).padding(horizontal = 24.dp),
                contentAlignment = if (x > 0) Alignment.CenterStart else Alignment.CenterEnd,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (x > 0) SymbolIcon(shown.symbol, shown.ink, size = 24.dp, stroke = 1.9f)
                    Text(shown.label, color = shown.ink, fontWeight = FontWeight.Bold)
                    if (x < 0) SymbolIcon(shown.symbol, shown.ink, size = 24.dp, stroke = 1.9f)
                }
            }
        }
        Box(
            Modifier.offset { IntOffset(x.roundToInt(), 0) }.then(if (plain) Modifier else Modifier.card(shape)).draggable(
                orientation = Orientation.Horizontal,
                state = rememberDraggableState { delta ->
                    val next = x + delta
                    x = when {
                        next > 0 && rightNow == null -> 0f
                        next < 0 && leftNow == null -> 0f
                        else -> next
                    }
                },
                onDragStopped = {
                    val v = x
                    val action = when {
                        v > threshold -> rightNow
                        v < -threshold -> leftNow
                        else -> null
                    }
                    if (action != null) {
                        if (action.confirm) confirmed() else impulse()
                        animate(v, if (v > 0) width.toFloat() else -width.toFloat(), animationSpec = tween(160)) { now, _ -> x = now }
                        action.run()
                        x = 0f
                    } else {
                        animate(v, 0f, animationSpec = spring()) { now, _ -> x = now }
                    }
                },
            ),
        ) { content() }
    }
}

/** Open a web or mail link in its app; `mid:` mails live on the desktop (T99), files cannot be opened here. */
internal fun openLink(context: android.content.Context, target: String, cannotOpen: () -> Unit) {
    // Keyboards capitalise the start of a line ("Https://…"); schemes are case-insensitive.
    val uri = Uri.parse(target).normalizeScheme()
    if (uri.scheme == "mid") {
        android.widget.Toast.makeText(context, context.getString(R.string.link_desktop_mail), android.widget.Toast.LENGTH_LONG).show()
        return
    }
    try {
        if (uri.scheme in setOf("http", "https", "mailto")) context.startActivity(Intent(Intent.ACTION_VIEW, uri)) else cannotOpen()
    } catch (_: ActivityNotFoundException) {
        cannotOpen()
    }
}
