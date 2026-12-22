package run.bespex.tasqlet

import run.bespex.tasqlet.kit.LocalWide

import run.bespex.tasqlet.kit.MainRail
import run.bespex.tasqlet.kit.RailTab
import run.bespex.tasqlet.kit.formWidth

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
import androidx.compose.foundation.lazy.itemsIndexed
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
internal fun BottomBar(tab: Tab, select: (Tab) -> Unit, alert: Boolean, capture: () -> Unit) {
    val line = tq.line
    // A calm strip on the page colour, parted from the list by a hairline (A38).
    Row(
        Modifier.fillMaxWidth().background(tq.page)
            .drawBehind { drawLine(line, Offset(0f, 0f), Offset(size.width, 0f), 1.dp.toPx()) }
            .navigationBarsPadding().padding(top = 8.dp, bottom = 8.dp, start = 4.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TabButton(stringResource(R.string.tab_tasks), tab == Tab.TASKS, Modifier.weight(1f), NavInView) { select(Tab.TASKS) }
        TabButton(stringResource(R.string.tab_ideas), tab == Tab.IDEAS, Modifier.weight(1f), NavIdeas) { select(Tab.IDEAS) }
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
 * The bottom bar turned on its side for a wide window (A54, the kit's `MainRail`): the logo at the top (the search), a clear
 * line, then the same row standing up: Im Blick, Ideen, the "+", Einstellungen.
 */
@Composable
internal fun SideRail(tab: Tab, select: (Tab) -> Unit, alert: Boolean, capture: () -> Unit) {
    val failed = stringResource(R.string.notice_sync_failed)
    val dot = tq.accent
    MainRail(
        mark = { RailLogo(stringResource(R.string.search_open), name = true, onClick = LocalOpenSearch.current) },
        entries = listOf(
            { RailEntry(stringResource(R.string.tab_tasks), tab == Tab.TASKS, NavInView) { select(Tab.TASKS) } },
            { RailEntry(stringResource(R.string.tab_ideas), tab == Tab.IDEAS, NavIdeas) { select(Tab.IDEAS) } },
            { PlusButton(Modifier, capture) },
            {
                // A dot on "Einstellungen" while the last sync failed.
                RailEntry(
                    stringResource(R.string.tab_settings), tab == Tab.SETTINGS, NavSettings,
                    if (!alert) Modifier else Modifier.semantics { stateDescription = failed }
                        .drawBehind { drawCircle(dot, 4.dp.toPx(), Offset(size.width / 2 + 15.dp.toPx(), 7.dp.toPx())) },
                ) { select(Tab.SETTINGS) }
            },
        ),
    )
}

/** An entry of the rail: the kit's `RailTab` with the drawn symbol of the bar and its springy tap with a tick. */
@Composable
private fun RailEntry(text: String, on: Boolean, symbol: Symbol, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val tick = rememberTick()
    val ink = if (on) tq.ink else tq.muted
    val mark = if (on) tq.accent else tq.muted
    RailTab(text, on, { SymbolIcon(symbol, ink, mark = mark, size = 26.dp, stroke = 1.7f) }, modifier, press = { Modifier.springy(it) }) { tick(); onClick() }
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
fun Browse(padding: PaddingValues, content: androidx.compose.foundation.lazy.LazyListScope.() -> Unit) {
    // No wider than a form (rule 13): settings and search hits read as one column, also on a wide window.
    Box(Modifier.fillMaxSize().background(tq.page)) {
        LazyColumn(
            Modifier.formWidth().fillMaxSize().imePadding(),
            contentPadding = PaddingValues(
                start = 16.dp, end = 16.dp,
                top = padding.calculateTopPadding(),
                bottom = padding.calculateBottomPadding() + barRoom(),
            ),
        ) {
            content()
        }
        Box(Modifier.fillMaxWidth().height(padding.calculateTopPadding()).background(tq.page))
    }
}

@Composable
fun Nothing(icon: String, text: String) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 48.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Text(icon, fontSize = 44.sp)
        Text(text, color = tq.muted, fontSize = 17.sp, textAlign = TextAlign.Center)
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
    // Wide (A54): the way back stands in the rail at the left, the field alone at the top.
    val wide = LocalWide.current
    SubFrame(null, { keyboard.clearFocus(); close() }) {
    Box(Modifier.fillMaxSize().background(tq.page)) {
    Browse(padding) {
        item(key = "field") {
            Row(verticalAlignment = Alignment.CenterVertically) {
                val back = stringResource(R.string.back)
                if (!wide) Box(
                    Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = back) { keyboard.clearFocus(); close() },
                    contentAlignment = Alignment.Center,
                ) { Text("‹", fontSize = 28.sp, color = tq.ink) }
                Row(
                    Modifier.weight(1f).card(RoundedCornerShape(14.dp), lift = 2.dp).heightIn(min = 48.dp).padding(start = 16.dp, end = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    BasicTextField(
                        value = query, onValueChange = { query = it.replace("\n", "") }, singleLine = true,
                        textStyle = TextStyle(fontSize = 16.5.sp, color = tq.ink), cursorBrush = SolidColor(tq.accent),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(onSearch = { keyboard.clearFocus() }),
                        modifier = Modifier.weight(1f).focusRequester(focus),
                        decorationBox = { inner ->
                            Box {
                                if (query.isEmpty()) Text(stringResource(R.string.search_hint), color = tq.faint, fontSize = 16.5.sp)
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
            item(key = "count") { Label(pluralStringResource(R.plurals.hits, hits.size, hits.size), 0, showCount = false, inset = 0.dp) }
            itemsIndexed(hits, key = { _, e -> e.id }) { i, e ->
                if (i > 0) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
                HitRow(e) { keyboard.clearFocus(); open(e.id) }
            }
        }
    }
    }
    }
}

@Composable
fun HitRow(e: Entry, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clickable(onClick = onClick).padding(vertical = 12.dp, horizontal = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                e.label.ifEmpty { stringResource(R.string.untitled) }, fontSize = 16.sp, lineHeight = 21.sp,
                fontFamily = TitleFont, maxLines = 1, overflow = TextOverflow.Ellipsis,
            )
            val place = when (e.list) {
                ListKind.FOCUS -> stringResource(R.string.kind_task)
                ListKind.IDEA -> stringResource(R.string.kind_idea)
            }
            Text(place, color = tq.faint, fontSize = 12.5.sp, modifier = Modifier.padding(top = 2.dp))
        }
        Text("›", color = tq.faint, fontSize = 20.sp, modifier = Modifier.padding(start = 8.dp))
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
