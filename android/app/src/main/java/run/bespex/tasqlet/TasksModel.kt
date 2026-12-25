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
import run.bespex.tasqlet.core.Age
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.FfiException
import run.bespex.tasqlet.core.Found
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.OldDone
import run.bespex.tasqlet.core.Overview
import run.bespex.tasqlet.core.SearchScope
import run.bespex.tasqlet.core.Shared
import run.bespex.tasqlet.core.Tasks
import run.bespex.tasqlet.core.readTyped
import java.io.File
import java.time.LocalDate

/** A second action beside "Rückgängig", e.g. the rest of a finished task as a new task (A45). */
class NoticeMore(val label: String, val run: () -> Unit)

/**
 * What the app says after a change; `undo` offers "Rückgängig". `delayMs` lets the quiet moment of
 * finishing pass before it appears; with `more` or `long` it stays ten seconds instead of a few.
 */
data class Notice(
    val text: Int, val arg: String? = null, val undo: Boolean = false,
    val more: NoticeMore? = null, val delayMs: Long = 0, val long: Boolean = false,
)

/** Text of "Neu" that is not saved yet. */
data class Draft(val title: String, val note: String) {
    val blank get() = title.isBlank() && note.isBlank()
}

/** Title and description as one text, the way the core reads it: the first line is the title. */
internal fun typedText(title: String, note: String) = title.trim() + "\n" + note.trim()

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

    /**
     * Counts every change of the entries, also of done ones, which the [overview] does not hold: the cue for
     * the search and the counts in the settings to look again.
     */
    var revision by mutableStateOf(0)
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

    private fun title(id: String) = short(overview?.entries?.find { it.id == id }?.title ?: "")

    /** "In den Fokus nehmen": a task becomes the active one on #1, an idea goes to the top of the ideas (A48). */
    fun takeIntoFocus(id: String) = run(Notice(R.string.notice_into_focus, title(id), undo = true)) { it.takeIntoFocus(id) }

    /** "Zurückstellen": to the end of its own list; the next one moves up (A48). */
    fun toBack(id: String) = run(Notice(R.string.notice_set_aside, title(id), undo = true)) { it.toBack(id) }

    /** "Umwandeln": a task becomes an idea and an idea a task, at the end of the other list (A48). */
    fun convert(id: String) {
        val e = overview?.entries?.find { it.id == id } ?: return
        val (to, text) = if (e.list == ListKind.FOCUS) ListKind.IDEA to R.string.notice_became_idea else ListKind.FOCUS to R.string.notice_became_task
        run(Notice(text, short(e.title), undo = true)) { it.sendTo(id, to) }
    }
    /**
     * "Erledigt": the message names the task and, if steps were open, offers them as a new task. [quiet]
     * is the finishing from the card, whose message waits for the moment of rest (R7).
     */
    fun finish(id: String, quiet: Boolean = false) {
        val e = overview?.entries?.find { it.id == id }
        val open = e?.steps?.count { !it.done } ?: 0
        val more = if (e != null && open > 0) {
            val label = getApplication<Application>().resources.getQuantityString(R.plurals.rest_open, open, open)
            NoticeMore(label) { splitRest(e) }
        } else null
        run(Notice(R.string.notice_finished, short(e?.title ?: ""), undo = true, more = more, delayMs = if (quiet) 480 else 0)) { it.finish(id) }
    }

    /** The open steps of a finished task become a new task at the end of "Danach". */
    fun splitRest(e: Entry) {
        val note = getApplication<Application>().getString(R.string.rest_of, e.title.trim())
        run(Notice(R.string.notice_rest_added, undo = true)) { it.splitRest(e.id, note) }
    }

    /** "Wieder öffnen" (A57): a finished entry becomes a task at the end of "Danach". */
    fun reopen(e: Entry) = run(Notice(R.string.notice_reopened, short(e.label), undo = true)) { it.reopen(e.id) }

    /** How many finished entries are older than each age, the longest first (D78). */
    fun oldDone(): List<OldDone> = tasks?.oldDone().orEmpty()

    /** Delete the finished entries older than [age]; one step for undo. */
    fun clearDone(age: Age, count: Int) = run(Notice(R.string.notice_cleared, count.toString(), undo = true, long = true)) { it.clearDone(age) }

    fun toggleStep(id: String, step: String) = run(null) { it.toggleStep(id, step) }
    fun addStep(id: String, text: String) = run(null) { it.addStep(id, text) }
    fun undo() = run(Notice(R.string.notice_undone)) { it.undo() }

    private fun addedText(task: Boolean, front: Boolean) = when {
        task && front -> R.string.notice_into_focus
        task -> R.string.notice_queued
        front -> R.string.notice_idea_on_top
        else -> R.string.notice_idea_queued
    }

    /**
     * "Neu": a task or an idea, on top ("Fokus") or at the end ("Eingereiht") of its list (A48). Read like the
     * desktop's quick entry: links become links, `!morgen` notes a day (A59). The draft goes once it is saved.
     */
    fun capture(title: String, note: String, task: Boolean, front: Boolean) {
        val text = typedText(title, note)
        run(Notice(addedText(task, front), short(readTyped(text).title), undo = true), after = { draft = Draft("", "") }) {
            it.capture(text, task, front).overview
        }
    }

    private val prefs = app.getSharedPreferences("draft", android.content.Context.MODE_PRIVATE)

    /** What was typed into "Neu" and not saved: it waits there, also after a restart (A59). */
    var draft: Draft = Draft(prefs.getString("title", "").orEmpty(), prefs.getString("note", "").orEmpty())
        set(value) {
            field = value
            prefs.edit().putString("title", value.title).putString("note", value.note).apply()
        }

    /** Note a day (`2026-12-26`) with an entry, or take it off. */
    fun setDate(id: String, date: String?) = run(if (date == null) Notice(R.string.notice_date_removed, undo = true) else null) { it.setDate(id, date) }

    /** Shared text as a new entry, taken as it is (A55). */
    fun addEntry(title: String, note: String, task: Boolean, front: Boolean, links: List<String> = emptyList(), after: (Int) -> Unit = {}) {
        val text = addedText(task, front)
        run(Notice(text, short(title), undo = true), after = { after(text) }) { it.addEntry(title, note, task, front, links).overview }
    }

    /** Shared text and links go to an entry that is there already (A55). [after] gets the message. */
    fun addShared(id: String, shared: Shared, subject: String, after: (Int, String) -> Unit) {
        val name = title(id)
        run(
            Notice(R.string.notice_added_to, name, undo = true), refused = R.string.notice_nothing_new,
            after = {
                // An open detail view takes the new text, as after a sync round.
                synced++
                after(R.string.notice_added_to, name)
            },
        ) { it.addShared(id, shared.addition, shared.links, subject) }
    }

    // Typing: saved, but no step of its own for undo.
    fun rename(id: String, title: String) = run(null, typing = true) { it.rename(id, title) }
    fun setNote(id: String, note: String) = run(null, typing = true) { it.setNote(id, note) }
    fun renameStep(id: String, step: String, text: String) = run(null, typing = true) { it.renameStep(id, step, text) }

    /** Move a step by [delta] places (long press and drag); one undo step, no notice. */
    fun moveStep(id: String, step: String, delta: Int) = run(null) { it.moveStep(id, step, delta) }

    fun removeStep(id: String, step: String) = run(Notice(R.string.notice_step_removed, undo = true)) { it.removeStep(id, step) }
    fun addLink(id: String, target: String) = run(null, refused = R.string.notice_no_link) { it.addLink(id, target) }
    fun removeLink(id: String, link: String) = run(Notice(R.string.notice_link_removed, undo = true)) { it.removeLink(id, link) }
    fun delete(id: String) = run(Notice(R.string.notice_deleted_named, title(id), undo = true)) { it.delete(id) }

    /** The entries in [scope] that match [query], best first; without words those finished last. */
    fun search(query: String, scope: SearchScope): Found = tasks?.search(query, scope) ?: Found(false, emptyList())

    /** The open entries that match [query], best first. */
    fun searchOpen(query: String): List<Entry> = search(query, SearchScope.OPEN).entries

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
        revision++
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
    private fun run(done: Notice?, refused: Int? = null, typing: Boolean = false, after: () -> Unit = {}, change: (Tasks) -> Overview) {
        val t = tasks ?: return
        viewModelScope.launch {
            try {
                overview = withContext(serial) { change(t) }
                revision++
                onChange()
                if (done != null || !typing) notices.send(done)
                after()
            } catch (e: FfiException.Refused) {
                notices.send(if (refused != null) Notice(refused) else Notice(R.string.notice_failed, e.message ?: ""))
            } catch (e: FfiException) {
                notices.send(Notice(R.string.notice_failed, e.message ?: ""))
            }
        }
    }
}
