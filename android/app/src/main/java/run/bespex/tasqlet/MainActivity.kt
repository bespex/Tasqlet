package run.bespex.tasqlet

import androidx.compose.runtime.Composable
import kotlinx.coroutines.flow.drop
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.widthIn
import run.bespex.tasqlet.kit.AppLog
import run.bespex.tasqlet.kit.CrashRecorder
import run.bespex.tasqlet.kit.LocalRailColors
import run.bespex.tasqlet.kit.LocalWide
import run.bespex.tasqlet.kit.MAIN_RAIL
import run.bespex.tasqlet.kit.NOTE_WIDTH
import run.bespex.tasqlet.kit.RailColors
import run.bespex.tasqlet.kit.SUB_RAIL
import run.bespex.tasqlet.kit.isWideWindow
import run.bespex.tasqlet.kit.sideInsets

import androidx.compose.material3.pulltorefresh.rememberPullToRefreshState
import androidx.compose.material3.pulltorefresh.PullToRefreshDefaults
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.material3.ExperimentalMaterial3Api
import android.content.Intent
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import android.graphics.drawable.Icon
import android.os.Bundle
import android.widget.Toast
import run.bespex.tasqlet.core.readShared
import androidx.activity.compose.BackHandler
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.SearchScope
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarVisuals
import androidx.compose.material3.TextButton
import androidx.compose.foundation.layout.Row
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.withTimeoutOrNull
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleStartEffect
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.offset
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.IntOffset
import kotlin.math.abs
import kotlin.math.roundToInt

/** A notice with a second action; it stays until dismissed or the ten seconds are over. */
private class MoreVisuals(
    override val message: String, override val actionLabel: String?, val more: NoticeMore,
) : SnackbarVisuals {
    override val withDismissAction = false
    override val duration = SnackbarDuration.Indefinite
}

/** Height of the detail view's bottom bar, which a notice must not cover. */
private val DETAIL_BAR = 72.dp

/** Room for the "+" below a notice in the task view. */
private val PLUS_ROOM = 84.dp

class MainActivity : ComponentActivity() {
    private val model: TasksModel by viewModels()
    private val sync: SyncModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        AppLog.init(this)
        CrashRecorder.install(this)
        enableEdgeToEdge()
        sync.attach(model)
        // After a rotation or a restart the intent is still the old one: what is open was saved.
        incoming = if (savedInstanceState == null) read(intent)
        else savedInstanceState.getStringArray(SHARED)?.let { Incoming(it[0], it[1]) }
        startNew = savedInstanceState == null && wantsNew(intent)
        offerNew()
        setContent {
            TasqletTheme {
                App(model, sync, startNew, { startNew = false }, incoming) { message ->
                    incoming = null
                    message?.let { Toast.makeText(this, it, Toast.LENGTH_SHORT).show() }
                    // Back to the app that shared.
                    moveTaskToBack(true)
                }
            }
        }
    }

    /** Set while something shared by another app waits for its place (A55). */
    private var incoming by mutableStateOf<Incoming?>(null)

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        read(intent)?.let { incoming = it }
        if (wantsNew(intent)) {
            // Whoever asks for "New" has left what was shared before.
            incoming = null
            startNew = true
        }
    }

    /** Set until the form "New" is open, asked for by the shortcut at the app's icon (A56). */
    private var startNew by mutableStateOf(false)

    private fun wantsNew(intent: Intent) =
        intent.action == ACTION_NEW && intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY == 0

    /**
     * The shortcut "New" (long press on the app's icon). Set by the app, not in the manifest: Android opens
     * those from the manifest with a cleared task, and text typed but not saved would be lost.
     */
    private fun offerNew() {
        val label = getString(R.string.new_entry)
        val shortcut = ShortcutInfo.Builder(this, "new")
            .setShortLabel(label)
            .setIcon(Icon.createWithResource(this, R.drawable.ic_shortcut_new))
            .setIntent(Intent(ACTION_NEW, null, this, MainActivity::class.java))
            .build()
        getSystemService(ShortcutManager::class.java)?.setDynamicShortcuts(listOf(shortcut))
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        incoming?.let { outState.putStringArray(SHARED, arrayOf(it.text, it.subject)) }
    }

    private fun read(intent: Intent): Incoming? {
        if (intent.action != Intent.ACTION_SEND || intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) return null
        val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString().orEmpty()
        val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT).orEmpty()
        return if (text.isBlank() && subject.isBlank()) null else Incoming(text, subject)
    }
}

private const val SHARED = "shared"
private const val ACTION_NEW = "run.bespex.tasqlet.NEW"

/** Text and subject as another app sent them. */
data class Incoming(val text: String, val subject: String)

@androidx.compose.runtime.Composable
fun App(
    model: TasksModel, sync: SyncModel, startNew: Boolean = false, newStarted: () -> Unit = {},
    incoming: Incoming? = null, shareDone: (message: String?) -> Unit = {},
) {
    val snackbar = remember { SnackbarHostState() }
    val context = LocalContext.current
    val undoLabel = stringResource(R.string.undo)
    LaunchedEffect(model) {
        // The latest notice replaces the one on screen at once: "Rückgängig" takes back the last change,
        // so it must never stand beside the name of an earlier one.
        model.notice.collectLatest { n ->
            if (n == null) return@collectLatest
            val text = if (n.arg != null) context.getString(n.text, n.arg) else context.getString(n.text)
            if (n.delayMs > 0) kotlinx.coroutines.delay(n.delayMs)
            val result = if (n.more == null) {
                snackbar.showSnackbar(text, actionLabel = if (n.undo) undoLabel else null, duration = if (n.long) SnackbarDuration.Long else SnackbarDuration.Short)
            } else {
                // Two actions, ten seconds: long enough to find the rest of a task (R5).
                withTimeoutOrNull(10_000) { snackbar.showSnackbar(MoreVisuals(text, if (n.undo) undoLabel else null, n.more)) }
                    ?: SnackbarResult.Dismissed
            }
            if (result == SnackbarResult.ActionPerformed) model.undo()
        }
    }
    LaunchedEffect(sync) { sync.notice.collect { model.say(it) } }
    LifecycleStartEffect(sync) {
        model.looked()
        sync.looked()
        onStopOrDispose { sync.leaving() }
    }
    val cannotOpen = { model.say(R.string.notice_desktop_only) }
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    var tab by rememberSaveable { mutableStateOf(Tab.TASKS) }
    var capturing by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(startNew) {
        if (startNew) {
            capturing = true
            newStarted()
        }
    }
    // The logo in every head opens the search over everything, "heute n erledigt" the one over what is done (A57).
    var searching by rememberSaveable { mutableStateOf(false) }
    var searchIn by rememberSaveable { mutableStateOf(SearchScope.ALL) }
    val search = { scope: SearchScope -> searchIn = scope; searching = true }
    // The coffee break is a view of the phone, without tasks (A48).
    var pausing by rememberSaveable { mutableStateOf(false) }
    val actions = remember(model) {
        TaskActions(
            model::takeIntoFocus, { id, quiet -> model.finish(id, quiet) }, model::toggleStep, model::addStep, model::convert,
            model::toBack, model::delete, cannotOpen,
        ) { open = it }
    }
    // The logo is not known as a field: say so once.
    LaunchedEffect(Unit) {
        val prefs = context.getSharedPreferences("hints", android.content.Context.MODE_PRIVATE)
        if (!prefs.getBoolean("search", false)) {
            prefs.edit().putBoolean("search", true).apply()
            model.say(R.string.search_hint_first)
        }
    }
    // Wide (A54): from 600 dp, a phone on its side or a tablet. The bar stands at the left then, and the camera cut-out and a
    // system bar at the side are kept clear for every view.
    val wide = isWideWindow()
    val railColors = RailColors(page = tq.page, line = tq.line, ink = tq.ink, muted = tq.muted, accent = tq.accent)
    androidx.compose.runtime.CompositionLocalProvider(LocalWide provides wide, LocalRailColors provides railColors, LocalToday provides model.today) {
    Box(Modifier.fillMaxSize().background(tq.page).sideInsets(wide)) {
    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = tq.page,
        snackbarHost = {
            // In the detail view the notice sits above the bar with "In den Fokus nehmen" and "Erledigt".
            // Wide, the bars stand at the left: the notice sits low beside the rail, no wider than a phone.
            val lift by animateDpAsState(if (wide) 16.dp else if (open != null) DETAIL_BAR else PLUS_ROOM, label = "lift")
            SnackbarHost(snackbar, Modifier.padding(bottom = lift, start = if (!wide) 0.dp else if (open != null) SUB_RAIL else MAIN_RAIL)) { data ->
                // Swiped aside, the notice goes away at once.
                var dx by remember(data) { mutableFloatStateOf(0f) }
                val side = Modifier.widthIn(max = NOTE_WIDTH).padding(horizontal = 6.dp)
                    .offset { IntOffset(dx.roundToInt(), 0) }
                    .graphicsLayer { alpha = 1f - (abs(dx) / size.width).coerceIn(0f, 1f) }
                    .draggable(
                        orientation = Orientation.Horizontal,
                        state = rememberDraggableState { dx += it },
                        onDragStopped = { if (abs(dx) > 120f) data.dismiss() else dx = 0f },
                    )
                val visuals = data.visuals
                if (visuals is MoreVisuals) {
                    // The second action beside "Rückgängig": it runs, then the notice goes.
                    Snackbar(
                        modifier = side, actionOnNewLine = true, shape = RoundedCornerShape(18.dp),
                        containerColor = tq.toast, contentColor = tq.onToast,
                        action = {
                            Row {
                                TextButton(onClick = { visuals.more.run(); data.dismiss() }) {
                                    Text(visuals.more.label, color = tq.toastAction)
                                }
                                if (visuals.actionLabel != null) {
                                    TextButton(onClick = { data.performAction() }) { Text(visuals.actionLabel, color = tq.toastAction) }
                                }
                            }
                        },
                    ) { Text(visuals.message) }
                } else {
                    Snackbar(
                        data, shape = RoundedCornerShape(18.dp), containerColor = tq.toast,
                        contentColor = tq.onToast, actionColor = tq.toastAction, modifier = side,
                    )
                }
            }
        },
    ) { padding ->
        val overview = model.overview
        val error = model.loadError
        when {
            error != null -> Text(stringResource(R.string.load_failed, error), modifier = Modifier.padding(padding).padding(24.dp))
            overview != null -> {
                val selectTab: (Tab) -> Unit = { tab = it; pausing = false }
                val bar = !(pausing && tab == Tab.TASKS)
                androidx.compose.runtime.CompositionLocalProvider(LocalOpenSearch provides { search(SearchScope.ALL) }) {
                    val views = @androidx.compose.runtime.Composable {
                        if (tab == Tab.SETTINGS) SettingsScreen(padding, model, sync)
                        else {
                            // "Im Blick" and "Ideen" lie side by side: a sideways swipe changes between them (A61).
                            // Not under an open view, which lets touches on its empty parts through.
                            val free = !pausing && open == null && !searching && !capturing
                            TaskPager(tab, { tab = it }, free) { page ->
                                when {
                                    page == Tab.IDEAS -> PullToSync(sync, padding) { EntriesScreen(ListKind.IDEA, overview, actions, padding) }
                                    pausing -> PauseScreen(padding) { pausing = false }
                                    else -> PullToSync(sync, padding) { EntriesScreen(ListKind.FOCUS, overview, actions, padding, onDone = { search(SearchScope.DONE) }) { pausing = true } }
                                }
                            }
                        }
                    }
                    if (wide) Row(Modifier.fillMaxSize()) {
                        if (bar) Box(Modifier.fillMaxHeight().padding(top = padding.calculateTopPadding())) {
                            SideRail(tab, selectTab, alert = sync.failure != null) { capturing = true }
                        }
                        Box(Modifier.weight(1f).fillMaxHeight()) { views() }
                    } else views()
                }
                BackHandler(enabled = tab != Tab.TASKS) { tab = Tab.TASKS }
                if (bar && !wide) Box(Modifier.fillMaxSize(), contentAlignment = Alignment.BottomCenter) {
                    BottomBar(tab, selectTab, alert = sync.failure != null) { capturing = true }
                }
                ConflictHint(overview) { open = it }
                val entry = open?.let { id -> overview.entries.find { it.id == id } }
                AnimatedVisibility(
                    visible = entry != null,
                    enter = slideInHorizontally { it / 8 } + fadeIn(),
                    exit = slideOutHorizontally { it / 8 } + fadeOut(),
                ) {
                    // Keep showing the last entry while the view slides out.
                    var shown by remember { mutableStateOf(entry) }
                    if (entry != null) shown = entry
                    // Back leads to the list the entry belongs to now: converted, that is the other one (A48).
                    shown?.let { e ->
                        DetailScreen(e, overview.entries.filter { it.list == e.list }, model, padding, cannotOpen, { open = it }) {
                            tab = if (e.list == ListKind.IDEA) Tab.IDEAS else Tab.TASKS
                            open = null
                        }
                    }
                }
                AnimatedVisibility(
                    visible = searching,
                    enter = slideInVertically { it / 10 } + fadeIn(),
                    exit = slideOutVertically { it / 10 } + fadeOut(),
                ) {
                    // The hit opens in the detail view and the search stays behind it.
                    SearchScreen(model, searchIn, padding, cannotOpen, { open = it }) { searching = false }
                }
                AnimatedVisibility(
                    visible = capturing,
                    enter = slideInVertically { it / 10 } + fadeIn(),
                    exit = slideOutVertically { it / 10 } + fadeOut(),
                ) {
                    // Show where the new entry went.
                    CaptureScreen(padding, asTask = tab != Tab.IDEAS, draft = model.draft, keep = { model.draft = it }, add = { title, note, task, front ->
                        model.capture(title, note, task, front)
                        tab = if (task) Tab.TASKS else Tab.IDEAS
                        pausing = false
                    }) { left ->
                        capturing = false
                        if (left) model.say(R.string.notice_draft)
                    }
                }
                AnimatedVisibility(
                    visible = sync.flow != null,
                    enter = slideInVertically { it / 10 } + fadeIn(),
                    exit = slideOutVertically { it / 10 } + fadeOut(),
                ) {
                    // Keep showing the last run while the screen slides out.
                    var shown by remember { mutableStateOf(sync.flow) }
                    sync.flow?.let { shown = it }
                    shown?.let { SetupScreen(it, sync, padding) }
                }
                // Above everything else: the user just came from another app for this.
                if (incoming != null) androidx.compose.runtime.key(incoming) {
                    // A subject without text is the text.
                    val shared = remember { readShared(incoming.text.ifBlank { incoming.subject }, incoming.subject) }
                    ShareScreen(
                        shared, overview, model::searchOpen, padding,
                        addNew = { title, note, task, front ->
                            tab = if (task) Tab.TASKS else Tab.IDEAS
                            pausing = false
                            model.addEntry(title, note, task, front, shared.links) { shareDone(context.getString(it, short(title))) }
                        },
                        addTo = { id -> model.addShared(id, shared, incoming.subject) { text, name -> shareDone(context.getString(text, name)) } },
                        close = { shareDone(null) },
                    )
                }
            }
        }
    }
    }
    }
}

/** The two lists as pages; [tab] and the page shown follow each other. */
@Composable
private fun TaskPager(tab: Tab, select: (Tab) -> Unit, swipe: Boolean, page: @Composable (Tab) -> Unit) {
    val pages = listOf(Tab.TASKS, Tab.IDEAS)
    val pager = rememberPagerState(initialPage = pages.indexOf(tab)) { pages.size }
    LaunchedEffect(tab) { if (pager.targetPage != pages.indexOf(tab)) pager.animateScrollToPage(pages.indexOf(tab)) }
    // Only a change of page is a choice; the first value is where the pager starts.
    val choose by rememberUpdatedState(select)
    LaunchedEffect(pager) { snapshotFlow { pager.settledPage }.drop(1).collect { choose(pages[it]) } }
    HorizontalPager(pager, Modifier.fillMaxSize(), userScrollEnabled = swipe) { page(pages[it]) }
}

/** Pulling a list down at its top syncs (A10); without a setup there is nothing to pull. */
@OptIn(ExperimentalMaterial3Api::class)
@androidx.compose.runtime.Composable
private fun PullToSync(
    sync: SyncModel, padding: androidx.compose.foundation.layout.PaddingValues,
    content: @androidx.compose.runtime.Composable () -> Unit,
) {
    if (sync.setup == null) return content()
    val state = rememberPullToRefreshState()
    PullToRefreshBox(
        isRefreshing = sync.pulling, onRefresh = sync::syncNow, state = state,
        indicator = {
            PullToRefreshDefaults.Indicator(
                state, sync.pulling,
                Modifier.align(Alignment.TopCenter).padding(top = padding.calculateTopPadding()),
                containerColor = tq.surface, color = tq.accent,
            )
        },
    ) { content() }
}
