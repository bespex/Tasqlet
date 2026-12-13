package run.bespex.tasqlet

import androidx.compose.foundation.interaction.MutableInteractionSource
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.RepeatMode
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
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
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

/** What the task view can do; each goes through the core. */
class TaskActions(
    val start: (String) -> Unit,
    val finish: (String) -> Unit,
    val toggleStep: (String, String) -> Unit,
    val addStep: (String, String) -> Unit,
    val toIdeas: (String) -> Unit,
    val cannotOpen: () -> Unit,
    val open: (String) -> Unit,
)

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
    Box(Modifier.fillMaxSize()) {
    LazyColumn(
        state = list,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(
            start = 16.dp, end = 16.dp,
            top = padding.calculateTopPadding() + 16.dp,
            bottom = padding.calculateBottomPadding() + 120.dp,
        ),
    ) {
        item(key = "title") { TasksHeader(focus.size) }
        if (focus.isEmpty()) {
            item(key = "empty") { Empty() }
        } else {
            item(key = "hero:" + focus[0].id) {
                // Right brings it forward: done. Left puts it away: to ideas.
                val e = focus[0]
                SwipeRow(
                    right = SwipeAction(stringResource(R.string.finish), TickMark, tq.ok, tq.onOk) { actions.finish(e.id) },
                    left = SwipeAction(stringResource(R.string.to_ideas), BulbMark, tq.amberSoft, tq.amber) { actions.toIdeas(e.id) },
                    shape = RoundedCornerShape(28.dp), plain = true,
                ) { Hero(e, actions) }
            }
            if (focus.size > 1) {
                item(key = "after") { Label(stringResource(R.string.label_after), focus.size - 1) }
                itemsIndexed(focus.drop(1), key = { _, e -> e.id }) { i, e ->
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
        }
    }
    // The status bar stays readable over scrolled content.
    Box(
        Modifier.fillMaxWidth().height(padding.calculateTopPadding() + 12.dp)
            .background(Brush.verticalGradient(0.6f to tq.page, 1f to tq.page.copy(alpha = 0f))),
    )
    }
}

@Composable
private fun Empty() {
    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 60.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Text("☕", fontSize = 44.sp)
        Text(stringResource(R.string.empty_focus), color = tq.muted, fontSize = 17.sp, textAlign = androidx.compose.ui.text.style.TextAlign.Center)
    }
}

// ---- focus card -----------------------------------------------------------------------------

@Composable
private fun Hero(e: Entry, actions: TaskActions) {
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
            Text(
                (if (e.active) "● " else "◔ ") + stringResource(R.string.in_focus).uppercase() +
                    (if (e.active) "" else " · " + stringResource(R.string.ready).uppercase()),
                color = if (e.active) tq.accent else tq.amber, fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.2.sp,
                modifier = Modifier.padding(bottom = 10.dp),
            )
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
                Text(stringResource(R.string.steps_done, done, total), color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 6.dp, bottom = 6.dp))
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
                FinishButton(pulse = total > 0 && done == total, Modifier.weight(1f), iconOnly = compact) { actions.finish(e.id) }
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

/** "Erledigt" glows once every step is ticked: a ring around the button grows and fades. */
@Composable
internal fun FinishButton(pulse: Boolean, modifier: Modifier, iconOnly: Boolean = false, onClick: () -> Unit) {
    val label = stringResource(R.string.finish)
    val glow = if (pulse) {
        rememberInfiniteTransition(label = "glow").animateFloat(
            0f, 1f, infiniteRepeatable(tween(800), RepeatMode.Reverse), label = "glow",
        ).value
    } else 0f
    val ring = tq.ok
    val spread = with(LocalDensity.current) { 8.dp.toPx() }
    val impulse = rememberImpulse()
    val press = remember { MutableInteractionSource() }
    Button(
        onClick = { impulse(); onClick() }, shape = RoundedCornerShape(18.dp), interactionSource = press,
        modifier = modifier.springy(press).heightIn(min = 56.dp).drawBehind {
            if (glow > 0f) {
                val s = spread * glow
                drawRoundRect(
                    ring.copy(alpha = 0.35f * glow), topLeft = Offset(-s, -s),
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
                Text(e.label, fontSize = 17.sp, lineHeight = 22.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont)
                if (e.lastActive) Text("↩ " + stringResource(R.string.last_active), color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 3.dp))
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
        Box(
            Modifier.size(32.dp).clip(CircleShape).background(ground)
                .border(1.dp, if (icon != null) tq.edgeBottom else Color.Transparent, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            if (icon != null) Text(icon, fontSize = 17.sp)
            else Text(mark, color = ink, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold)
        }
    }
}

/** What a swipe does: the word and symbol on the ground that shows behind the row, and the action. */
class SwipeAction(val label: String, val symbol: Symbol, val ground: Color, val ink: Color, val run: () -> Unit)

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
                        impulse()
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
