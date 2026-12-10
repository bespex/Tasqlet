package run.bespex.tasqlet

import android.os.Bundle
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
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    private val model: TasksModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { TasqletTheme { App(model) } }
    }
}

@androidx.compose.runtime.Composable
fun App(model: TasksModel) {
    val snackbar = remember { SnackbarHostState() }
    val context = LocalContext.current
    val undoLabel = stringResource(R.string.undo)
    LaunchedEffect(model) {
        model.notice.collect { n ->
            val text = if (n.arg != null) context.getString(n.text, n.arg) else context.getString(n.text)
            snackbar.currentSnackbarData?.dismiss()
            val result = snackbar.showSnackbar(
                text, actionLabel = if (n.undo) undoLabel else null, duration = SnackbarDuration.Short,
            )
            if (result == SnackbarResult.ActionPerformed) model.undo()
        }
    }
    val cannotOpen = { model.say(R.string.notice_desktop_only) }
    val actions = remember(model) {
        TaskActions(model::start, model::finish, model::toggleStep, model::addStep, cannotOpen)
    }
    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = tq.page,
        snackbarHost = {
            SnackbarHost(snackbar) { data ->
                Snackbar(
                    data, shape = RoundedCornerShape(18.dp), containerColor = tq.toast,
                    contentColor = tq.onToast, actionColor = tq.toastAction,
                    modifier = Modifier.padding(horizontal = 6.dp),
                )
            }
        },
    ) { padding ->
        val overview = model.overview
        val error = model.loadError
        when {
            error != null -> Text(stringResource(R.string.load_failed, error), modifier = Modifier.padding(padding).padding(24.dp))
            overview != null -> TasksScreen(overview, actions, padding)
        }
    }
}
