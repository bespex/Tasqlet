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

/** What the app says after a change; `undo` offers "Rückgängig". */
data class Notice(val text: Int, val arg: String? = null, val undo: Boolean = false)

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

    private val notices = Channel<Notice>(Channel.CONFLATED)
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
    fun finish(id: String) = run(Notice(R.string.notice_finished, undo = true)) { it.finish(id) }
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
    fun rename(id: String, title: String) = run(null) { it.rename(id, title) }
    fun setNote(id: String, note: String) = run(null) { it.setNote(id, note) }
    fun renameStep(id: String, step: String, text: String) = run(null) { it.renameStep(id, step, text) }

    fun removeStep(id: String, step: String) = run(Notice(R.string.notice_step_removed, undo = true)) { it.removeStep(id, step) }
    fun addLink(id: String, target: String) = run(null, refused = R.string.notice_no_link) { it.addLink(id, target) }
    fun removeLink(id: String, link: String) = run(Notice(R.string.notice_link_removed, undo = true)) { it.removeLink(id, link) }
    fun sendTo(id: String, list: ListKind) = run(
        Notice(
            when (list) {
                ListKind.FOCUS -> R.string.notice_to_focus
                ListKind.IDEA -> R.string.notice_to_idea
            },
            undo = true,
        ),
    ) { it.sendTo(id, list) }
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

    /** Changes reach the core one after another, in the order they were made. */
    private val serial = Dispatchers.IO.limitedParallelism(1)

    private fun run(done: Notice?, refused: Int? = null, change: (Tasks) -> Overview) {
        val t = tasks ?: return
        viewModelScope.launch {
            try {
                overview = withContext(serial) { change(t) }
                onChange()
                done?.let { notices.send(it) }
            } catch (e: FfiException.Refused) {
                notices.send(if (refused != null) Notice(refused) else Notice(R.string.notice_failed, e.message ?: ""))
            } catch (e: FfiException) {
                notices.send(Notice(R.string.notice_failed, e.message ?: ""))
            }
        }
    }
}
