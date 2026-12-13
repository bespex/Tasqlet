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
import androidx.compose.foundation.border
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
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

/** The views behind the bottom bar (A42); the search is the logo's, not a view of the bar. */
enum class Tab { TASKS, IDEAS, SETTINGS }

/**
 * The bottom bar: "Im Blick" and "Ideen" left of the "+", an empty place and "Einstellungen"
 * right of it, so the "+" always stays in the middle (A42).
 */
@Composable
internal fun BottomBar(tab: Tab, select: (Tab) -> Unit, parked: Int, alert: Boolean, capture: () -> Unit) {
    val line = tq.line
    // A calm strip on the page colour, parted from the list by a hairline (A38).
    Row(
        Modifier.fillMaxWidth().background(tq.page)
            .drawBehind { drawLine(line, Offset(0f, 0f), Offset(size.width, 0f), 1.dp.toPx()) }
            .navigationBarsPadding().padding(top = 8.dp, bottom = 8.dp, start = 4.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TabButton(stringResource(R.string.tab_tasks), tab == Tab.TASKS, Modifier.weight(1f), NavInView) { select(Tab.TASKS) }
        TabButton(stringResource(R.string.tab_ideas), tab == Tab.IDEAS, Modifier.weight(1f), NavIdeas, count = parked) { select(Tab.IDEAS) }
        PlusButton(Modifier, capture)
        Spacer(Modifier.weight(1f))
        // A dot on "Einstellungen" while the last sync failed.
        val failed = stringResource(R.string.notice_sync_failed)
        val dot = tq.accent
        TabButton(
            stringResource(R.string.tab_settings), tab == Tab.SETTINGS,
            Modifier.weight(1f).then(
                if (!alert) Modifier
                else Modifier.semantics { stateDescription = failed }
                    .drawBehind { drawCircle(dot, 4.dp.toPx(), Offset(size.width / 2 + 16.dp.toPx(), 10.dp.toPx())) },
            ),
            NavSettings,
        ) { select(Tab.SETTINGS) }
    }
}

/**
 * A tab: a drawn line symbol of 28 dp. Closed it is all grey; open, its line is dark and the one
 * part that lives is in the accent, with the word and the short stroke below it (A38, A42).
 */
@Composable
private fun TabButton(
    text: String, on: Boolean, modifier: Modifier, symbol: Symbol, count: Int = 0, onClick: () -> Unit,
) {
    val ink = if (on) tq.ink else tq.muted
    val mark = if (on) tq.accent else tq.muted
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val stroke by animateFloatAsState(if (on) 1f else 0f, tween(200), label = "stroke")
    // No highlight box: the tab springs under the finger and ticks (A37).
    Column(
        modifier.heightIn(min = 64.dp).springy(press)
            .clickable(interactionSource = press, indication = null, role = Role.Tab) { tick(); onClick() }
            .semantics { selected = on },
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center,
    ) {
        Box {
            SymbolIcon(symbol, ink, mark = mark, size = 28.dp, stroke = 1.7f)
            // Quiet: only what was set aside is counted, ideas are not (A45).
            if (count > 0) Text(
                count.toString(), color = tq.muted, fontSize = 12.sp, lineHeight = 12.sp, fontWeight = FontWeight.SemiBold,
                modifier = Modifier.align(Alignment.TopStart).offset(x = 31.dp),
            )
        }
        // One line: a long word ("Einstellungen") shrinks a little instead of breaking.
        BasicText(
            text, maxLines = 1, modifier = Modifier.padding(top = 3.dp, start = 2.dp, end = 2.dp),
            style = TextStyle(color = if (on) tq.accent else tq.muted, fontWeight = if (on) FontWeight.Bold else FontWeight.Medium, textAlign = TextAlign.Center),
            autoSize = TextAutoSize.StepBased(minFontSize = 9.sp, maxFontSize = 12.sp, stepSize = 0.5.sp),
        )
        Box(
            Modifier.padding(top = 3.dp).size(width = 18.dp * stroke, height = 2.5.dp).clip(RoundedCornerShape(2.dp))
                .background(tq.accent),
        )
    }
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

/** The view "Ideen": the open ideas, newest first (the core's order). Right takes one into focus. */
@Composable
fun IdeasScreen(overview: Overview, actions: TaskActions, padding: PaddingValues) {
    val all = overview.entries.filter { it.list == ListKind.IDEA }
    // Tasks set aside from focus stand above the ideas, the longest set aside first, so nothing goes stale (A45).
    val parked = all.filter { it.parkedMs != null }.sortedBy { it.parkedMs }
    val ideas = all.filter { it.parkedMs == null }
    Browse(padding) {
        item(key = "title") {
            Header(
                stringResource(R.string.tab_ideas),
                if (ideas.isEmpty()) null else pluralStringResource(R.plurals.ideas_count, ideas.size, ideas.size),
            )
        }
        if (parked.isNotEmpty()) {
            item(key = "parked") { Label(stringResource(R.string.label_set_aside), parked.size) }
            items(parked, key = { "p:" + it.id }) { e ->
                SwipeRow(right = takeIntoFocus(e.id, actions), left = null) { ParkedRow(e) { actions.open(e.id) } }
            }
        }
        if (ideas.isEmpty() && parked.isEmpty()) item(key = "empty") { Nothing("💡", stringResource(R.string.empty_ideas)) }
        if (parked.isNotEmpty() && ideas.isNotEmpty()) {
            item(key = "ideas") { Label(stringResource(R.string.tab_ideas), ideas.size) }
        }
        items(ideas, key = { it.id }) { e ->
            SwipeRow(right = takeIntoFocus(e.id, actions), left = null) { IdeaCard(e) { actions.open(e.id) } }
        }
    }
}

/** A task set aside: a line like those under "Danach", with the age after it; it is a task, not a thought. */
@Composable
private fun ParkedRow(e: Entry, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = 76.dp).clickable(onClick = onClick).padding(horizontal = 18.dp, vertical = 16.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(e.label, fontSize = 17.sp, lineHeight = 22.sp, fontWeight = FontWeight.Medium, fontFamily = TitleFont)
            val steps = if (e.steps.isEmpty()) null else "${e.steps.count { it.done }}/${e.steps.size}"
            Text(
                listOfNotNull(e.parkedMs?.let { sinceText(it) }, steps).joinToString(" · "),
                color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(top = 3.dp),
            )
        }
    }
}

@Composable
private fun IdeaCard(e: Entry, onClick: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().clickable(onClick = onClick).padding(horizontal = 18.dp, vertical = 16.dp),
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

/** A choice between a few, in one row: the chosen one in the accent. */
@Composable
internal fun Chip(text: String, selected: Boolean, onClick: () -> Unit) {
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val shape = RoundedCornerShape(22.dp)
    Box(
        Modifier.heightIn(min = 44.dp).springy(press).clip(shape)
            .background(if (selected) tq.accentSoft else tq.surface2)
            .border(1.dp, if (selected) tq.accent else tq.line, shape)
            .clickable(interactionSource = press, indication = null, role = Role.RadioButton) { tick(); onClick() }
            .semantics { this.selected = selected }
            .padding(horizontal = 18.dp),
        contentAlignment = Alignment.Center,
    ) { Text(text, color = if (selected) tq.accent else tq.ink, fontSize = 15.sp, fontWeight = FontWeight.Medium) }
}

/**
 * The search over the open entries; the core finds and ranks them. It opens with the area of the
 * view it was opened from and a chip "Überall" to widen it (A42).
 */
@Composable
fun SearchScreen(overview: Overview, find: (String) -> List<String>, from: Tab, padding: PaddingValues, open: (String) -> Unit, close: () -> Unit) {
    BackHandler(onBack = close)
    var query by rememberSaveable { mutableStateOf("") }
    var everywhere by rememberSaveable { mutableStateOf(from == Tab.SETTINGS) }
    val hits = remember(query, overview, everywhere) {
        val byId = overview.entries.associateBy { it.id }
        find(query).mapNotNull { byId[it] }.filter {
            everywhere || when (from) {
                Tab.TASKS -> it.list != ListKind.IDEA
                Tab.IDEAS -> it.list == ListKind.IDEA
                Tab.SETTINGS -> true
            }
        }
    }
    val focus = remember { FocusRequester() }
    val keyboard = LocalFocusManager.current
    LaunchedEffect(Unit) { focus.requestFocus() }
    Box(Modifier.fillMaxSize().background(tq.page)) {
    Browse(padding) {
        item(key = "field") {
            Row(verticalAlignment = Alignment.CenterVertically) {
                val back = stringResource(R.string.back)
                Box(
                    Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = back) { keyboard.clearFocus(); close() },
                    contentAlignment = Alignment.Center,
                ) { Text("‹", fontSize = 28.sp, color = tq.ink) }
                Row(
                    Modifier.weight(1f).card(RoundedCornerShape(20.dp), lift = 4.dp).heightIn(min = 56.dp).padding(start = 20.dp, end = 6.dp),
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
        }
        item(key = "scope") {
            Row(Modifier.padding(top = 12.dp, bottom = 4.dp, start = 4.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                val name = when (from) {
                    Tab.TASKS -> stringResource(R.string.tab_tasks)
                    Tab.IDEAS -> stringResource(R.string.tab_ideas)
                    Tab.SETTINGS -> null
                }
                if (name != null) Chip(name, !everywhere) { everywhere = false }
                Chip(stringResource(R.string.search_all), everywhere) { everywhere = true }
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
