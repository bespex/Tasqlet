package run.bespex.tasqlet

import androidx.compose.ui.draw.drawBehind
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.interaction.MutableInteractionSource
import android.text.format.DateUtils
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
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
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
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Overview

/** The views behind the bottom bar, and the search (T26). */
enum class Tab { TASKS, IDEAS, SEARCH, SETTINGS }

/** The bottom bar: "Aufgaben" and "Ideen" left of the "+", "Suche" and "Einstellungen" right of it. */
@Composable
internal fun BottomBar(tab: Tab, select: (Tab) -> Unit, alert: Boolean, capture: () -> Unit) {
    val line = tq.line
    // A calm strip on the page colour, parted from the list by a hairline (A38).
    Row(
        Modifier.fillMaxWidth().background(tq.page)
            .drawBehind { drawLine(line, Offset(0f, 0f), Offset(size.width, 0f), 1.dp.toPx()) }
            .navigationBarsPadding().padding(top = 8.dp, bottom = 8.dp, start = 4.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TabButton(stringResource(R.string.tab_tasks), tab == Tab.TASKS, Modifier.weight(1f), ::tasksIcon) { select(Tab.TASKS) }
        TabButton(stringResource(R.string.tab_ideas), tab == Tab.IDEAS, Modifier.weight(1f), ::ideasIcon) { select(Tab.IDEAS) }
        PlusButton(Modifier, capture)
        TabButton(stringResource(R.string.search), tab == Tab.SEARCH, Modifier.weight(1f), ::searchIcon) { select(Tab.SEARCH) }
        // A dot on "Einstellungen" while the last sync failed.
        val failed = stringResource(R.string.notice_sync_failed)
        val dot = tq.accent
        TabButton(
            stringResource(R.string.tab_settings), tab == Tab.SETTINGS,
            Modifier.weight(1f).then(
                if (!alert) Modifier
                else Modifier.semantics { stateDescription = failed }
                    .drawBehind { drawCircle(dot, 4.dp.toPx(), Offset(size.width / 2 + 15.dp.toPx(), 10.dp.toPx())) },
            ),
            ::settingsIcon,
        ) { select(Tab.SETTINGS) }
    }
}

/**
 * A tab: a drawn line icon with round ends and one detail in the accent. The open tab has its
 * word in the accent and a short accent stroke below it, like the one under "TASQLET" (A38).
 */
@Composable
private fun TabButton(
    text: String, on: Boolean, modifier: Modifier,
    icon: DrawScope.(ink: Color, mark: Color, stroke: Float) -> Unit,
    onClick: () -> Unit,
) {
    val ink = if (on) tq.ink else tq.muted
    val mark = if (on) tq.accent else tq.muted
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val stroke by animateFloatAsState(if (on) 1f else 0f, tween(200), label = "stroke")
    // No highlight box: the tab springs under the finger and ticks (A37).
    Column(
        modifier.heightIn(min = 60.dp).springy(press)
            .clickable(interactionSource = press, indication = null, role = Role.Tab) { tick(); onClick() }
            .semantics { selected = on },
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center,
    ) {
        Canvas(Modifier.size(24.dp)) { icon(ink, mark, 1.9.dp.toPx()) }
        // One line: a long word ("Einstellungen") shrinks a little instead of breaking.
        BasicText(
            text, maxLines = 1, modifier = Modifier.padding(top = 5.dp, start = 2.dp, end = 2.dp),
            style = TextStyle(color = if (on) tq.accent else tq.muted, fontWeight = if (on) FontWeight.Bold else FontWeight.Medium, textAlign = TextAlign.Center),
            autoSize = TextAutoSize.StepBased(minFontSize = 9.sp, maxFontSize = 12.sp, stepSize = 0.5.sp),
        )
        Box(
            Modifier.padding(top = 4.dp).size(width = 18.dp * stroke, height = 2.5.dp).clip(RoundedCornerShape(2.dp))
                .background(tq.accent),
        )
    }
}

/** "Aufgaben": a card with a tick, the next one peeking out behind it. On a 24-unit grid. */
private fun tasksIcon(scope: DrawScope, ink: Color, mark: Color, w: Float) = with(scope) {
    val u = size.width / 24f
    val round = Stroke(w, cap = StrokeCap.Round, join = StrokeJoin.Round)
    val behind = Path().apply {
        moveTo(7.5f * u, 3.5f * u); lineTo(17.5f * u, 3.5f * u)
        quadraticTo(20.5f * u, 3.5f * u, 20.5f * u, 6.5f * u); lineTo(20.5f * u, 16f * u)
    }
    drawPath(behind, ink.copy(alpha = ink.alpha * 0.5f), style = round)
    drawRoundRect(ink, Offset(3.5f * u, 7.5f * u), Size(13.5f * u, 13f * u), CornerRadius(3.5f * u), style = round)
    val tick = Path().apply { moveTo(7f * u, 14.2f * u); lineTo(9.4f * u, 16.6f * u); lineTo(13.6f * u, 11.6f * u) }
    drawPath(tick, mark, style = round)
}

/** "Suche": a magnifier, its handle in the accent. On a 24-unit grid. */
private fun searchIcon(scope: DrawScope, ink: Color, mark: Color, w: Float) = with(scope) {
    val u = size.width / 24f
    drawCircle(ink, 6.6f * u, Offset(10.4f * u, 10.4f * u), style = Stroke(w))
    drawLine(mark, Offset(15.4f * u, 15.4f * u), Offset(20.4f * u, 20.4f * u), w * 1.15f, StrokeCap.Round)
}

/** "Einstellungen": two sliders, their knobs in the accent. On a 24-unit grid. */
private fun settingsIcon(scope: DrawScope, ink: Color, mark: Color, w: Float) = with(scope) {
    val u = size.width / 24f
    fun line(x1: Float, x2: Float, y: Float) = drawLine(ink, Offset(x1 * u, y * u), Offset(x2 * u, y * u), w, StrokeCap.Round)
    line(3.5f, 13.4f, 7f); line(18.6f, 20.5f, 7f)
    line(3.5f, 5.4f, 17f); line(10.6f, 20.5f, 17f)
    drawCircle(mark, 2.5f * u, Offset(16f * u, 7f * u), style = Stroke(w))
    drawCircle(mark, 2.5f * u, Offset(8f * u, 17f * u), style = Stroke(w))
}

/** "Ideen": a bulb with its glowing filament. On a 24-unit grid. */
private fun ideasIcon(scope: DrawScope, ink: Color, mark: Color, w: Float) = with(scope) {
    val u = size.width / 24f
    val round = Stroke(w, cap = StrokeCap.Round, join = StrokeJoin.Round)
    val glass = Path().apply {
        moveTo(9.4f * u, 16.4f * u)
        lineTo(9.1f * u, 15.2f * u)
        // The glass: an open circle around (12, 9.5), radius 6.3, open at the bottom.
        arcTo(Rect(Offset(12f * u, 9.5f * u), 6.3f * u), 122f, 296f, false)
        lineTo(14.6f * u, 16.4f * u)
    }
    drawPath(glass, ink, style = round)
    drawLine(ink, Offset(9.6f * u, 18.6f * u), Offset(14.4f * u, 18.6f * u), w, StrokeCap.Round)
    drawLine(ink, Offset(10.6f * u, 21.2f * u), Offset(13.4f * u, 21.2f * u), w, StrokeCap.Round)
    val filament = Path().apply {
        moveTo(10.2f * u, 10.4f * u); lineTo(11.1f * u, 12.4f * u); lineTo(12f * u, 10.6f * u)
        lineTo(12.9f * u, 12.4f * u); lineTo(13.8f * u, 10.4f * u)
    }
    drawPath(filament, mark, style = round)
}

/** A list below the top bar, with the status bar kept readable and room for the bottom bar. */
@Composable
private fun Browse(padding: PaddingValues, content: androidx.compose.foundation.lazy.LazyListScope.() -> Unit) {
    Box(Modifier.fillMaxSize().background(tq.page)) {
        LazyColumn(
            Modifier.fillMaxSize().imePadding(),
            contentPadding = PaddingValues(
                start = 16.dp, end = 16.dp,
                top = padding.calculateTopPadding() + 16.dp,
                bottom = padding.calculateBottomPadding() + 120.dp,
            ),
        ) {
            content()
        }
        Box(Modifier.fillMaxWidth().height(padding.calculateTopPadding()).background(tq.page))
    }
}

@Composable
private fun Nothing(icon: String, text: String) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 48.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Text(icon, fontSize = 44.sp)
        Text(text, color = tq.muted, fontSize = 17.sp, textAlign = TextAlign.Center)
    }
}

/** The view "Ideen": the open ideas, newest first (the core's order). */
@Composable
fun IdeasScreen(overview: Overview, padding: PaddingValues, open: (String) -> Unit) {
    val ideas = overview.entries.filter { it.list == ListKind.IDEA }
    Browse(padding) {
        item(key = "title") {
            Header(
                stringResource(R.string.tab_ideas),
                if (ideas.isEmpty()) null else pluralStringResource(R.plurals.ideas_count, ideas.size, ideas.size),
            )
        }
        if (ideas.isEmpty()) item(key = "empty") { Nothing("💡", stringResource(R.string.empty_ideas)) }
        items(ideas, key = { it.id }) { IdeaCard(it) { open(it.id) } }
    }
}

@Composable
private fun IdeaCard(e: Entry, onClick: () -> Unit) {
    Column(
        Modifier.padding(bottom = 10.dp).fillMaxWidth().card(RoundedCornerShape(22.dp), lift = 4.dp)
            .clickable(onClick = onClick).padding(horizontal = 18.dp, vertical = 16.dp),
    ) {
        // An idea may be a note alone, without a title.
        if (e.title.isNotEmpty()) Text(e.title, fontSize = 18.sp, lineHeight = 23.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont)
        if (e.note.isNotBlank()) {
            Text(
                e.note, color = tq.muted, fontSize = 15.sp, lineHeight = 21.sp, fontFamily = TitleFont, maxLines = 3, overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(top = if (e.title.isEmpty()) 0.dp else 8.dp),
            )
        }
        val now = System.currentTimeMillis()
        val age = if (now - e.createdMs < DateUtils.MINUTE_IN_MILLIS) stringResource(R.string.just_now)
        else DateUtils.getRelativeTimeSpanString(e.createdMs, now, DateUtils.MINUTE_IN_MILLIS).toString()
        val steps = if (e.steps.isEmpty()) null else pluralStringResource(R.plurals.steps, e.steps.size, e.steps.size)
        Text(listOfNotNull(age, steps).joinToString(" · "), color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 10.dp))
    }
}

/** The search over the open entries; the core finds and ranks them. */
@Composable
fun SearchScreen(overview: Overview, find: (String) -> List<String>, padding: PaddingValues, open: (String) -> Unit) {
    var query by rememberSaveable { mutableStateOf("") }
    val hits = remember(query, overview) {
        val byId = overview.entries.associateBy { it.id }
        find(query).mapNotNull { byId[it] }
    }
    val focus = remember { FocusRequester() }
    val keyboard = LocalFocusManager.current
    // The keyboard comes up when the search opens, not again after a look at a hit.
    var focused by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        if (!focused) { focus.requestFocus(); focused = true }
    }
    Browse(padding) {
        item(key = "title") { Header(stringResource(R.string.search), stringResource(R.string.search_sub)) }
        item(key = "field") {
            Row(
                Modifier.fillMaxWidth().card(RoundedCornerShape(20.dp), lift = 4.dp).heightIn(min = 60.dp).padding(start = 20.dp, end = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BasicTextField(
                    value = query, onValueChange = { query = it.replace("\n", "") }, singleLine = true,
                    textStyle = TextStyle(fontSize = 18.sp, color = tq.ink), cursorBrush = SolidColor(tq.accent),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                    keyboardActions = KeyboardActions(onSearch = { keyboard.clearFocus() }),
                    modifier = Modifier.weight(1f).focusRequester(focus),
                    decorationBox = { inner ->
                        Box {
                            if (query.isEmpty()) Text(stringResource(R.string.search_hint), color = tq.muted, fontSize = 18.sp)
                            inner()
                        }
                    },
                )
                val label = stringResource(R.string.search_clear)
                if (query.isNotEmpty()) Box(
                    Modifier.size(48.dp).clip(CircleShape).clickable(role = Role.Button) { query = "" }
                        .semantics { contentDescription = label },
                    contentAlignment = Alignment.Center,
                ) { Text("✕", color = tq.muted, fontSize = 18.sp) }
            }
        }
        if (query.isBlank()) {
            item(key = "start") { Nothing("🔍", stringResource(R.string.search_start)) }
        } else if (hits.isEmpty()) {
            item(key = "none") { Nothing("🔍", stringResource(R.string.search_none)) }
        } else {
            item(key = "count") { Label(pluralStringResource(R.plurals.hits, hits.size, hits.size), 0, showCount = false) }
            items(hits, key = { it.id }) { e -> HitRow(e) { keyboard.clearFocus(); open(e.id) } }
        }
    }
}

@Composable
private fun HitRow(e: Entry, onClick: () -> Unit) {
    Row(
        Modifier.padding(bottom = 10.dp).fillMaxWidth().card(RoundedCornerShape(22.dp), lift = 4.dp)
            .heightIn(min = 68.dp).clickable(onClick = onClick).padding(horizontal = 18.dp, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(e.title.ifEmpty { e.note.lineSequence().first() }, fontSize = 17.sp, lineHeight = 22.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont)
            val place = when (e.list) {
                ListKind.FOCUS -> stringResource(R.string.kind_task)
                ListKind.INTERMEZZO -> "⚡ " + stringResource(R.string.label_between)
                ListKind.IDEA -> "💡 " + stringResource(R.string.kind_idea)
            }
            Text(place, color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 3.dp))
        }
        Text("›", color = tq.muted, fontSize = 22.sp)
    }
}

/** "Einstellungen": for now syncing with other devices (T27). */
@Composable
fun SettingsScreen(padding: PaddingValues, sync: SyncModel, say: (Int) -> Unit) {
    Browse(padding) {
        item(key = "title") { Header(stringResource(R.string.tab_settings), null) }
        item(key = "sync") { SyncSection(sync, say) }
    }
}
