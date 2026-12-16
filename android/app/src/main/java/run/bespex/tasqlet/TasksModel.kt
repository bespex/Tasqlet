package run.bespex.tasqlet

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import run.bespex.tasqlet.core.CaptureTarget
import run.bespex.tasqlet.core.FfiException
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Overview
import run.bespex.tasqlet.core.Tasks
import java.io.File
import java.time.LocalDate

/** A second action beside "Rückgängig", e.g. the rest of a finished task as a new task (A45). */
class NoticeMore(val label: String, val run: () -> Unit)

/**
 * What the app says after a change; `undo` offers "Rückgängig". `delayMs` lets the quiet moment of
 * finishing pass before it appears; with `more` it stays ten seconds instead of a few.
 */
data class Notice(
    val text: Int, val arg: String? = null, val undo: Boolean = false,
    val more: NoticeMore? = null, val delayMs: Long = 0,
)

/** A title for a message: cut to about 40 characters, with an ellipsis (Tasqlet R10). */
internal fun short(title: String, max: Int = 40): String {
    val t = title.trim()
    return if (t.length > max) t.take(max - 1).trimEnd() + "…" else t
}

/**
 * Holds the core's entries for the screens. Every change goes through the core, which saves it;
 * the screens only show the [Overview] it returns.
 */
class TasksModel(app: Application) : AndroidViewModel(app) {
    private var tasks: Tasks? = null

    var overview by mutableStateOf<Overview?>(null)
        private set
    var loadError by mutableStateOf<String?>(null)
        private set

    private val opened = CompletableDeferred<Tasks>()
    /** Called after each change made here: the sync's cue to send it. */
    var onChange: () -> Unit = {}
    /** Counts the rounds that brought changes, so open text fields can take the new text. */
    var synced by mutableStateOf(0)
        private set

    /** The current day, for ages like "seit gestern". */
    var today: LocalDate by mutableStateOf(LocalDate.now())
        private set

    /** Null takes the notice on screen away: its "Rückgängig" would no longer mean what it names. */
    private val notices = Channel<Notice?>(Channel.CONFLATED)
    val notice = notices.receiveAsFlow()

    init {
        viewModelScope.launch {
            val dir = File(app.filesDir, "data").apply { mkdirs() }
            try {
                val t = withContext(Dispatchers.IO) { Tasks.open(dir.absolutePath) }
                tasks = t
                opened.complete(t)
                overview = t.overview()
            } catch (e: FfiException) {
                loadError = e.message ?: ""
            }
        }
    }

    /** "In den Fokus nehmen": the entry becomes the active task on #1 (A42). */
    fun start(id: String) = run(Notice(R.string.notice_started, undo = true)) { it.start(id) }
    /**
     * "Erledigt": the message names the task and, if steps were open, offers them as a new task. [quiet]
     * is the finishing from the card, whose message waits for the moment of rest (R7).
     */
    fun finish(id: String, quiet: Boolean = false) {
        val e = overview?.entries?.find { it.id == id }
        val open = e?.steps?.count { !it.done } ?: 0
        val more = if (e != null && open > 0) {
            val label = getApplication<Application>().resources.getQuantityString(R.plurals.rest_open, open, open)
            val note = getApplication<Application>().getString(R.string.rest_of, e.title.trim())
            NoticeMore(label) { splitRest(id, note) }
        } else null
        run(Notice(R.string.notice_finished, short(e?.title ?: ""), undo = true, more = more, delayMs = if (quiet) 480 else 0)) { it.finish(id) }
    }

    /** The open steps of a finished task become a new task at the end of "Danach". */
    fun splitRest(id: String, note: String) = run(Notice(R.string.notice_rest_added, undo = true)) { it.splitRest(id, note) }

    /** "Wartet": a mark on a focus task, which then goes to the end of "Danach". */
    fun setWaiting(id: String, waiting: Boolean) {
        val title = overview?.entries?.find { it.id == id }?.title ?: ""
        run(if (waiting) Notice(R.string.notice_waiting, short(title), undo = true) else null) { it.setWaiting(id, waiting) }
    }

    /** "Ist noch eine Idee": a set-aside task becomes an ordinary idea. */
    fun unpark(id: String) = run(Notice(R.string.notice_unparked, undo = true)) { it.unpark(id) }
    fun toggleStep(id: String, step: String) = run(null) { it.toggleStep(id, step) }
    fun addStep(id: String, text: String) = run(null) { it.addStep(id, text) }
    fun undo() = run(Notice(R.string.notice_undone)) { it.undo() }

    /** Capture a new entry; the notice says where it went and offers undo. */
    fun capture(text: String, target: CaptureTarget) = run(
        Notice(
            when (target) {
                CaptureTarget.NOW -> R.string.notice_started
                CaptureTarget.FOCUS -> R.string.notice_to_focus
                CaptureTarget.IDEA -> R.string.notice_captured_idea
            },
            undo = true,
        ),
    ) { it.capture(text, target).overview }

    // Typing: saved, but no step of its own for undo.
    fun rename(id: String, title: String) = run(null, typing = true) { it.rename(id, title) }
    fun setNote(id: String, note: String) = run(null, typing = true) { it.setNote(id, note) }
    fun renameStep(id: String, step: String, text: String) = run(null, typing = true) { it.renameStep(id, step, text) }

    fun removeStep(id: String, step: String) = run(Notice(R.string.notice_step_removed, undo = true)) { it.removeStep(id, step) }
    fun addLink(id: String, target: String) = run(null, refused = R.string.notice_no_link) { it.addLink(id, target) }
    fun removeLink(id: String, link: String) = run(Notice(R.string.notice_link_removed, undo = true)) { it.removeLink(id, link) }
    fun sendTo(id: String, list: ListKind): Unit {
        // A task set aside from focus says so and names the task (R10); anything else just moved.
        val e = overview?.entries?.find { it.id == id }
        val notice = when {
            list == ListKind.IDEA && e?.list == ListKind.FOCUS -> Notice(R.string.notice_set_aside, short(e.title), undo = true)
            list == ListKind.IDEA -> Notice(R.string.notice_to_idea, undo = true)
            else -> Notice(R.string.notice_to_focus, undo = true)
        }
        run(notice) { it.sendTo(id, list) }
    }
    /** "Zu Ideen": the swipe to the left (A42). */
    fun toIdeas(id: String) = sendTo(id, ListKind.IDEA)
    fun delete(id: String) = run(Notice(R.string.notice_deleted, undo = true)) { it.delete(id) }

    /** Ids of the open entries that match [query], best first. */
    fun search(query: String): List<String> = tasks?.search(query).orEmpty()

    /** A plain notice without a change. */
    fun say(text: Int) {
        notices.trySend(Notice(text))
    }

    /** The core's entries, once they are open. */
    suspend fun core(): Tasks = opened.await()

    /** A sync round changed the entries: show them. */
    suspend fun refresh() {
        val t = core()
        overview = withContext(serial) { t.overview() }
        synced++
    }

    /** The app came to the front: what depends on the day ("Heute erledigt", ages) is looked up again. */
    fun looked() {
        today = LocalDate.now()
        val t = tasks ?: return
        viewModelScope.launch { overview = withContext(serial) { t.overview() } }
    }

    /** Changes reach the core one after another, in the order they were made. */
    private val serial = Dispatchers.IO.limitedParallelism(1)

    /** [typing] is no step for undo, so a notice on screen stays right. */
    private fun run(done: Notice?, refused: Int? = null, typing: Boolean = false, change: (Tasks) -> Overview) {
        val t = tasks ?: return
        viewModelScope.launch {
            try {
                overview = withContext(serial) { change(t) }
                onChange()
                if (done != null || !typing) notices.send(done)
            } catch (e: FfiException.Refused) {
                notices.send(if (refused != null) Notice(refused) else Notice(R.string.notice_failed, e.message ?: ""))
            } catch (e: FfiException) {
                notices.send(Notice(R.string.notice_failed, e.message ?: ""))
            }
        }
    }
}
