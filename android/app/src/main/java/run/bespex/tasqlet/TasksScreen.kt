package run.bespex.tasqlet

import androidx.compose.foundation.interaction.MutableInteractionSource
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import androidx.compose.animation.core.animate
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.offset
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntOffset
import kotlin.math.roundToInt
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.graphics.Shape
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.Link
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Overview
import run.bespex.tasqlet.core.Step
import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.graphics.graphicsLayer
import kotlinx.coroutines.delay

/** What the task view can do; each goes through the core. */
class TaskActions(
    val start: (String) -> Unit,
    /** `quiet`: from the card, whose message waits for the moment of rest. */
    val finish: (String, Boolean) -> Unit,
    val toggleStep: (String, String) -> Unit,
    val addStep: (String, String) -> Unit,
    val toIdeas: (String) -> Unit,
    /** Mark a task as waiting, or lift the mark (A45). */
    val setWaiting: (String, Boolean) -> Unit,
    /** "Ist noch eine Idee": take the "set aside" mark off. */
    val unpark: (String) -> Unit,
    val cannotOpen: () -> Unit,
    val open: (String) -> Unit,
)

/** The phases of the moment of finishing (Tasqlet R7): the card glides away, its place rests, the next rises. */
private enum class Phase { GLIDE, REST, RISE }

private data class Moment(val entry: Entry, val height: Int, val phase: Phase)

/** The view "Im Blick": the focus card and the list "Danach" (A42). */
@Composable
fun TasksScreen(overview: Overview, actions: TaskActions, padding: PaddingValues) {
    val focus = overview.entries.filter { it.list == ListKind.FOCUS }
    val list = rememberLazyListState()
    // A new task on #1 ("In den Fokus nehmen", "Erledigt", undo): show it.
    val top = focus.firstOrNull()?.id
    var shownTop by remember { mutableStateOf(top) }
    LaunchedEffect(top) {
        if (top != shownTop) {
            shownTop = top
            list.animateScrollToItem(0)
        }
    }
    // The moment of finishing: the core has changed at once; this is only what is drawn. Glide 0 to 480 ms,
    // the place rests until 1000 ms, the next task rises as "Ready" (it never starts by itself). A touch
    // ends it; the reduced-motion setting leaves the rest and drops the gliding.
    var moment by remember { mutableStateOf<Moment?>(null) }
    var heroHeight by remember { mutableStateOf(0) }
    val reduced = rememberReducedMotion()
    LaunchedEffect(moment?.entry?.id) {
        val m = moment ?: return@LaunchedEffect
        if (m.phase == Phase.GLIDE) {
            delay(480)
            moment = moment?.copy(phase = Phase.REST)
        }
        delay(if (m.phase == Phase.GLIDE) 520 else 500)
        moment = moment?.copy(phase = Phase.RISE)
        delay(250)
        moment = null
    }
    val finishTop = { e: Entry, swiped: Boolean ->
        moment = Moment(e, heroHeight, if (swiped) Phase.REST else Phase.GLIDE)
        actions.finish(e.id, true)
    }
    val holding = moment?.let { it.phase != Phase.RISE } ?: false
    // "Danach" without the finished task, which is still in the data until the core has answered.
    val queue = if (holding) focus.filter { it.id != moment?.entry?.id } else focus.drop(1)
    Box(
        Modifier.fillMaxSize().pointerInput(Unit) {
            // Any touch cuts the sequence short; it is only observed, the touch goes on to its target.
            awaitEachGesture {
                awaitPointerEvent(PointerEventPass.Initial)
                if (moment != null) moment = null
            }
        },
    ) {
    LazyColumn(
        state = list,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(
            start = 16.dp, end = 16.dp,
            top = padding.calculateTopPadding() + 16.dp,
            bottom = padding.calculateBottomPadding() + 120.dp,
        ),
    ) {
        item(key = "title") { TasksHeader(overview.focusCount.toInt()) }
        val m = moment
        if (holding && m != null) {
            item(key = "gone") {
                if (m.phase == Phase.GLIDE) {
                    val slide = remember { Animatable(0f) }
                    LaunchedEffect(Unit) { delay(180); slide.animateTo(1f, tween(300)) }
                    val px = with(LocalDensity.current) { 24.dp.toPx() }
                    // The same space below as the row it replaces, so "Danach" does not jump.
                    Box(
                        Modifier.graphicsLayer { translationX = if (reduced) 0f else px * slide.value; alpha = 1f - slide.value }
                            .padding(bottom = 10.dp),
                    ) {
                        Hero(m.entry, onFinish = {}, actions = actions)
                    }
                } else {
                    Spacer(Modifier.fillMaxWidth().height(with(LocalDensity.current) { m.height.toDp() }))
                }
            }
        } else if (focus.isEmpty()) {
            item(key = "empty") { Empty(overview.doneToday.toInt()) }
        } else {
            item(key = "hero:" + focus[0].id) {
                // Right brings it forward: done. Left puts it away: to ideas.
                val e = focus[0]
                val rise = remember { Animatable(if (moment != null) 0f else 1f) }
                LaunchedEffect(Unit) { rise.animateTo(1f, tween(250)) }
                val px = with(LocalDensity.current) { 10.dp.toPx() }
                Box(
                    Modifier.onSizeChanged { heroHeight = it.height }
                        .graphicsLayer { alpha = rise.value; translationY = if (reduced) 0f else px * (1f - rise.value) },
                ) {
                    SwipeRow(
                        right = SwipeAction(stringResource(R.string.finish), TickMark, tq.ok, tq.onOk, confirm = true) { finishTop(e, true) },
                        left = SwipeAction(stringResource(R.string.to_ideas), BulbMark, tq.amberSoft, tq.amber) { actions.toIdeas(e.id) },
                        shape = RoundedCornerShape(28.dp), plain = true,
                    ) { Hero(e, onFinish = { finishTop(e, false) }, actions = actions) }
                }
            }
        }
        if (queue.isNotEmpty()) {
            item(key = "after") { Label(stringResource(R.string.label_after), queue.count { it.waitingMs == null }) }
            itemsIndexed(queue, key = { _, e -> e.id }) { i, e ->
                QueueRow(e, i + 2, actions)
            }
            item(key = "hint") {
                Text(
                    stringResource(R.string.swipe_hint), color = tq.muted, fontSize = 13.sp,
                    modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                    textAlign = androidx.compose.ui.text.style.TextAlign.Center,
                )
            }
        }
        // Confirms, does not evaluate: no goal, no comparison; nothing at zero (A45, Tasqlet D57).
        if (overview.doneToday > 0u && focus.isNotEmpty()) {
            item(key = "today") {
                Text(
                    stringResource(R.string.done_today, overview.doneToday.toInt()), color = tq.muted, fontSize = 13.sp,
                    modifier = Modifier.fillMaxWidth().padding(top = 14.dp), textAlign = TextAlign.Center,
                )
            }
        }
    }
    // The status bar stays readable over scrolled content.
    Box(
        Modifier.fillMaxWidth().height(padding.calculateTopPadding() + 12.dp)
            .background(Brush.verticalGradient(0.6f to tq.page, 1f to tq.page.copy(alpha = 0f))),
    )
    }
}

/** The big moment of the reward: the sentence in the serif, the number of the day below, much white; no figure. */
@Composable
private fun Empty(doneToday: Int) {
    val lines = stringResource(R.string.empty_focus).split("\n")
    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 84.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Text(lines[0], fontFamily = TitleFont, fontSize = 28.sp, lineHeight = 36.sp, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center)
        if (doneToday > 0) {
            Text(stringResource(R.string.done_n, doneToday), color = tq.muted, fontSize = 16.sp, modifier = Modifier.padding(top = 14.dp))
        }
        if (lines.size > 1) {
            Text(lines[1], color = tq.muted, fontSize = 15.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 18.dp))
        }
    }
}

// ---- focus card -----------------------------------------------------------------------------

@Composable
private fun Hero(e: Entry, onFinish: () -> Unit, actions: TaskActions) {
    val done = e.steps.count { it.done }
    val total = e.steps.size
    Column(
        Modifier.fillMaxWidth().card(
            RoundedCornerShape(28.dp), lift = 18.dp,
            glow = tq.accent.copy(alpha = if (tq.dark) 0.30f else 0.22f),
            rimTop = tq.accent.copy(alpha = 0.55f),
        ),
    ) {
        Box(Modifier.fillMaxWidth().height(6.dp).background(tq.accent))
        Column(Modifier.padding(start = 18.dp, end = 18.dp, top = 14.dp, bottom = 18.dp)) {
            // The mark of the card: word and colour (A42); "Bereit" while nothing has been started.
            Row(Modifier.padding(bottom = 10.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    (if (e.active) "● " else "◔ ") + stringResource(R.string.in_focus).uppercase() +
                        (if (e.active) "" else " · " + stringResource(R.string.ready).uppercase()),
                    color = if (e.active) tq.accent else tq.amber, fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.2.sp,
                )
                // A task that was moved here by hand while it waits: the mark stays, quietly (A45).
                e.waitingMs?.let { WaitingMark(it, Modifier.padding(start = 10.dp)) }
            }
            Text(
                e.title, fontSize = 24.sp, lineHeight = 30.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont,
                modifier = Modifier.fillMaxWidth().clickable { actions.open(e.id) }.padding(bottom = 14.dp),
            )
            if (total > 0) {
                val share by animateFloatAsState(
                    done.toFloat() / total,
                    spring(dampingRatio = Spring.DampingRatioMediumBouncy), label = "meter",
                )
                Box(Modifier.fillMaxWidth().height(8.dp).clip(RoundedCornerShape(4.dp)).background(tq.surface3)) {
                    Box(Modifier.fillMaxWidth(share).height(8.dp).clip(RoundedCornerShape(4.dp)).background(tq.ok))
                }
                Text(
                    if (done == total) stringResource(R.string.all_steps_done) else stringResource(R.string.steps_done, done, total),
                    color = if (done == total) tq.ink else tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 6.dp, bottom = 6.dp),
                )
            }
            e.steps.forEachIndexed { i, s -> StepRow(s, first = i == 0) { actions.toggleStep(e.id, s.id) } }
            AddStep(first = total == 0) { actions.addStep(e.id, it) }
            if (e.note.isNotBlank()) {
                Text(e.note, color = tq.muted, fontSize = 16.sp, lineHeight = 24.sp, fontFamily = TitleFont, modifier = Modifier.padding(start = 4.dp, end = 4.dp, top = 12.dp, bottom = 4.dp))
            }
            if (e.links.isNotEmpty()) Links(e.links, actions.cannotOpen)
            Row(Modifier.padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                // "Bereit": three buttons fit only as icons; the words stay for screen readers.
                val compact = !e.active
                if (compact) {
                    BigButton("", tq.accent, tq.onAccent, Modifier.weight(1f), stringResource(R.string.take_over), FocusMark) { actions.start(e.id) }
                }
                BigButton(
                    if (compact) "" else stringResource(R.string.edit), tq.surface2, tq.ink, Modifier.weight(1f),
                    stringResource(R.string.edit), if (compact) EditMark else null,
                ) { actions.open(e.id) }
                FinishButton(pulse = total > 0 && done == total, Modifier.weight(1f), iconOnly = compact, onClick = onFinish)
            }
            // "Wartet": a mark, not a state. Quiet, below the buttons; no swipe of its own (A45).
            Row(
                Modifier.padding(top = 10.dp).heightIn(min = 48.dp).clip(RoundedCornerShape(14.dp))
                    .clickable { actions.setWaiting(e.id, e.waitingMs == null) }.padding(horizontal = 8.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                SymbolIcon(HourglassMark, if (e.waitingMs != null) tq.amber else tq.muted, size = 20.dp)
                Text(
                    stringResource(if (e.waitingMs != null) R.string.stop_waiting else R.string.set_waiting),
                    color = if (e.waitingMs != null) tq.amber else tq.muted, fontSize = 14.sp,
                )
            }
        }
    }
}

/** The 34 dp box of a step, green with a tick when done. */
@Composable
internal fun Tick(done: Boolean, modifier: Modifier = Modifier) {
    val pop by animateFloatAsState(if (done) 1f else 0.94f, spring(dampingRatio = 0.35f, stiffness = 600f), label = "pop")
    Box(
        modifier.size(34.dp).scale(pop).clip(RoundedCornerShape(11.dp))
            .background(if (done) tq.ok else Color.Transparent)
            .border(2.5.dp, if (done) tq.ok else tq.muted, RoundedCornerShape(11.dp)),
        contentAlignment = Alignment.Center,
    ) { if (done) Text("✓", color = tq.onOk, fontSize = 20.sp, fontWeight = FontWeight.Bold) }
}

@Composable
private fun StepRow(s: Step, first: Boolean, onToggle: () -> Unit) {
    val tick = rememberTick()
    Column {
        if (!first) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        Row(
            Modifier.fillMaxWidth().heightIn(min = 60.dp).clickable { tick(); onToggle() }.padding(horizontal = 4.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Tick(s.done)
            Text(
                s.text, fontSize = 17.sp, lineHeight = 22.sp, fontFamily = TitleFont, modifier = Modifier.weight(1f),
                color = if (s.done) tq.muted else tq.ink,
                textDecoration = if (s.done) TextDecoration.LineThrough else null,
            )
        }
    }
}

@Composable
internal fun AddStep(first: Boolean, onAdd: (String) -> Unit) {
    var text by remember { mutableStateOf("") }
    val submit = { if (text.isNotBlank()) { onAdd(text); text = "" } }
    Column {
        if (!first) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
        Row(Modifier.fillMaxWidth().heightIn(min = 60.dp).padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            Box(Modifier.size(34.dp).border(2.dp, tq.muted.copy(alpha = 0.45f), RoundedCornerShape(11.dp)), contentAlignment = Alignment.Center) {
                Text("+", color = tq.muted, fontSize = 22.sp)
            }
            BasicTextField(
                value = text, onValueChange = { text = it.replace("\n", "") }, singleLine = true,
                textStyle = TextStyle(fontSize = 17.sp, color = tq.ink, fontFamily = TitleFont), cursorBrush = SolidColor(tq.accent),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { submit() }),
                modifier = Modifier.weight(1f).heightIn(min = 56.dp),
                decorationBox = { inner ->
                    Box(contentAlignment = Alignment.CenterStart, modifier = Modifier.heightIn(min = 56.dp)) {
                        if (text.isEmpty()) Text(stringResource(R.string.add_step), color = tq.muted, fontSize = 17.sp)
                        inner()
                    }
                },
            )
        }
    }
}

@Composable
internal fun Links(links: List<Link>, cannotOpen: () -> Unit) {
    val context = LocalContext.current
    FlowRow(Modifier.padding(top = 14.dp, bottom = 4.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        links.forEach { l ->
            Box(
                Modifier.heightIn(min = 50.dp).clip(RoundedCornerShape(16.dp)).background(tq.surface2).border(1.dp, tq.line, RoundedCornerShape(16.dp))
                    .clickable { openLink(context, l.target, cannotOpen) }
                    .padding(horizontal = 16.dp),
                contentAlignment = Alignment.Center,
            ) { Text("🔗 " + l.label, fontSize = 15.sp, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis) }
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
        if (symbol != null && text.isNotEmpty()) Spacer(Modifier.width(8.dp))
        if (text.isNotEmpty()) {
            Text(
                text, fontWeight = FontWeight.Bold, fontSize = if (text.length <= 2) 22.sp else if (text.length > 14) 14.sp else 16.sp,
                lineHeight = 18.sp, textAlign = TextAlign.Center, maxLines = 2,
            )
        }
    }
}

/**
 * "Erledigt" invites once the last step is ticked: a ring around the button grows and fades one time, and
 * the button stays filled (R6). It follows the state, so a tick from outside does the same; a card that
 * merely appears with all steps done does not pulse. Only this button gives the impulse "confirmed".
 */
@Composable
internal fun FinishButton(pulse: Boolean, modifier: Modifier, iconOnly: Boolean = false, onClick: () -> Unit) {
    val label = stringResource(R.string.finish)
    val glow = remember { Animatable(0f) }
    var before by remember { mutableStateOf(pulse) }
    val reduced = rememberReducedMotion()
    LaunchedEffect(pulse) {
        if (pulse && !before && !reduced) {
            glow.snapTo(0f)
            glow.animateTo(1f, tween(200))
            glow.animateTo(0f, tween(200))
        }
        before = pulse
    }
    val ring = tq.ok
    val spread = with(LocalDensity.current) { 8.dp.toPx() }
    val confirm = rememberConfirm()
    val press = remember { MutableInteractionSource() }
    Button(
        onClick = { confirm(); onClick() }, shape = RoundedCornerShape(18.dp), interactionSource = press,
        modifier = modifier.springy(press).heightIn(min = 56.dp).drawBehind {
            if (glow.value > 0f) {
                val s = spread * glow.value
                drawRoundRect(
                    ring.copy(alpha = 0.35f * glow.value), topLeft = Offset(-s, -s),
                    size = Size(size.width + 2 * s, size.height + 2 * s),
                    cornerRadius = CornerRadius(18.dp.toPx() + s),
                )
            }
        },
        colors = ButtonDefaults.buttonColors(containerColor = tq.ok, contentColor = tq.onOk),
    ) {
        if (iconOnly) Text("✓", fontWeight = FontWeight.Bold, fontSize = 22.sp, modifier = Modifier.semantics { contentDescription = label })
        else Text("✓ $label", fontWeight = FontWeight.Bold, fontSize = 16.sp)
    }
}

/** The amber dot, the word "wartet" and the age, quiet: the state, never coloured by age (A45). */
@Composable
internal fun WaitingMark(ms: Long, modifier: Modifier = Modifier) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Box(Modifier.size(7.dp).clip(CircleShape).background(tq.amber))
        Text(stringResource(R.string.waiting_word) + " · " + sinceText(ms), color = tq.muted, fontSize = 13.sp)
    }
}

// ---- queue ----------------------------------------------------------------------------------

/** An entry under "Danach": swipe right to take it into focus, left to put it to ideas. */
@Composable
private fun QueueRow(e: Entry, number: Int, actions: TaskActions) {
    SwipeRow(right = takeIntoFocus(e.id, actions), left = toIdeas(e.id, actions)) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = 76.dp).clickable { actions.open(e.id) }.padding(horizontal = 18.dp, vertical = 16.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Badge(e, number.toString(), tq.surface2, tq.muted)
            Column(Modifier.weight(1f)) {
                Text(
                    e.label, fontSize = 17.sp, lineHeight = 22.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont,
                    color = if (e.waitingMs != null) tq.muted else tq.ink,
                )
                // Waiting steps back and says so; with it the line shows nothing else (A45).
                val waiting = e.waitingMs
                if (waiting != null) WaitingMark(waiting, Modifier.padding(top = 3.dp))
                else if (e.lastActive) Text("↩ " + stringResource(R.string.last_active), color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 3.dp))
            }
        }
    }
}

/**
 * The round mark at the start of a row: the title's emoji if it has one, else [mark] (the
 * number). A ring around it fills with the ticked steps.
 */
@Composable
internal fun Badge(e: Entry, mark: String, fill: Color, ink: Color) {
    val total = e.steps.size
    val share by animateFloatAsState(
        if (total == 0) 0f else e.steps.count { it.done }.toFloat() / total, tween(300), label = "ring",
    )
    val track = tq.surface3
    val ok = tq.ok
    Box(
        Modifier.size(42.dp).drawBehind {
            if (total > 0) {
                val w = 3.dp.toPx()
                val inset = w / 2
                val arcSize = Size(size.width - w, size.height - w)
                drawArc(track, 0f, 360f, false, Offset(inset, inset), arcSize, style = Stroke(w))
                drawArc(ok, -90f, 360f * share, false, Offset(inset, inset), arcSize, style = Stroke(w, cap = StrokeCap.Round))
            }
        },
        contentAlignment = Alignment.Center,
    ) {
        val icon = e.icon
        // Emoji come in every colour, white ones too: give them a darker ground in light mode.
        val ground = if (icon != null && !tq.dark) tq.muted.copy(alpha = 0.32f).compositeOver(tq.surface) else fill
        // Begun before (A45): the left half of the disc is filled, nothing else changes.
        val begun = e.started && e.waitingMs == null && !e.lastActive
        val half = tq.accent.copy(alpha = 0.32f).compositeOver(ground)
        val shade = if (begun) Brush.horizontalGradient(0f to half, 0.5f to half, 0.5f to ground, 1f to ground) else SolidColor(ground)
        Box(
            Modifier.size(32.dp).clip(CircleShape).background(shade)
                .border(1.dp, if (icon != null) tq.edgeBottom else Color.Transparent, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            if (icon != null) Text(icon, fontSize = 17.sp)
            else Text(mark, color = ink, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold)
        }
    }
}

/** What a swipe does: the word and symbol on the ground that shows behind the row, and the action. */
class SwipeAction(val label: String, val symbol: Symbol, val ground: Color, val ink: Color, val confirm: Boolean = false, val run: () -> Unit)

@Composable
internal fun takeIntoFocus(id: String, actions: TaskActions) =
    SwipeAction(stringResource(R.string.take_over), FocusMark, tq.accent, tq.onAccent) { actions.start(id) }

@Composable
private fun toIdeas(id: String, actions: TaskActions) =
    SwipeAction(stringResource(R.string.to_ideas), BulbMark, tq.amberSoft, tq.amber) { actions.toIdeas(id) }

/**
 * A row that can be swiped sideways: right brings forward, left puts away (A42). A swipe past
 * the threshold slides the row out and runs the action once; the row then springs back, whatever
 * the action does with the list. A side without an action does not move. A [plain] row brings its
 * own card.
 */
@Composable
internal fun SwipeRow(
    right: SwipeAction?, left: SwipeAction?, shape: androidx.compose.ui.graphics.Shape = RoundedCornerShape(22.dp),
    plain: Boolean = false, content: @Composable () -> Unit,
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
    Box(Modifier.padding(bottom = 10.dp).fillMaxWidth().onSizeChanged { width = it.width }) {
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

/** Open a web or mail link in its app; anything else (a file on the desktop) cannot be opened here. */
internal fun openLink(context: android.content.Context, target: String, cannotOpen: () -> Unit) {
    // Keyboards capitalise the start of a line ("Https://…"); schemes are case-insensitive.
    val uri = Uri.parse(target).normalizeScheme()
    try {
        if (uri.scheme in setOf("http", "https", "mailto")) context.startActivity(Intent(Intent.ACTION_VIEW, uri)) else cannotOpen()
    } catch (_: ActivityNotFoundException) {
        cannotOpen()
    }
}
