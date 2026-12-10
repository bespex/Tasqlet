package run.bespex.tasqlet

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import run.bespex.tasqlet.core.FfiException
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

    private val notices = Channel<Notice>(Channel.CONFLATED)
    val notice = notices.receiveAsFlow()

    init {
        viewModelScope.launch {
            val dir = File(app.filesDir, "data").apply { mkdirs() }
            try {
                val t = withContext(Dispatchers.IO) { Tasks.open(dir.absolutePath) }
                tasks = t
                overview = t.overview()
            } catch (e: FfiException) {
                loadError = e.message ?: ""
            }
        }
    }

    fun start(id: String) = run(Notice(R.string.notice_started, undo = true)) { it.start(id) }
    fun finish(id: String) = run(Notice(R.string.notice_finished, undo = true)) { it.finish(id) }
    fun toggleStep(id: String, step: String) = run(null) { it.toggleStep(id, step) }
    fun addStep(id: String, text: String) = run(null) { it.addStep(id, text) }
    fun undo() = run(Notice(R.string.notice_undone)) { it.undo() }

    /** A plain notice without a change. */
    fun say(text: Int) {
        notices.trySend(Notice(text))
    }

    private fun run(done: Notice?, change: (Tasks) -> Overview) {
        val t = tasks ?: return
        viewModelScope.launch {
            try {
                overview = withContext(Dispatchers.IO) { change(t) }
                done?.let { notices.send(it) }
            } catch (e: FfiException) {
                notices.send(Notice(R.string.notice_failed, e.message ?: ""))
            }
        }
    }
}
