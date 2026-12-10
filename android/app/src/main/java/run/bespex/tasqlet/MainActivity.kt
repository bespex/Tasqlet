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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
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

/** Height of the detail view's bottom bar, which a notice must not cover. */
private val DETAIL_BAR = 84.dp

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
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    val actions = remember(model) {
        TaskActions(model::start, model::finish, model::toggleStep, model::addStep, cannotOpen) { open = it }
    }
    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = tq.page,
        snackbarHost = {
            // In the detail view the notice sits above the bar with "Jetzt" and "Erledigt".
            val lift by animateDpAsState(if (open != null) DETAIL_BAR else 0.dp, label = "lift")
            SnackbarHost(snackbar, Modifier.padding(bottom = lift)) { data ->
                // Swiped aside, the notice goes away at once.
                var dx by remember(data) { mutableFloatStateOf(0f) }
                Snackbar(
                    data, shape = RoundedCornerShape(18.dp), containerColor = tq.toast,
                    contentColor = tq.onToast, actionColor = tq.toastAction,
                    modifier = Modifier.padding(horizontal = 6.dp)
                        .offset { IntOffset(dx.roundToInt(), 0) }
                        .graphicsLayer { alpha = 1f - (abs(dx) / size.width).coerceIn(0f, 1f) }
                        .draggable(
                            orientation = Orientation.Horizontal,
                            state = rememberDraggableState { dx += it },
                            onDragStopped = { if (abs(dx) > 120f) data.dismiss() else dx = 0f },
                        ),
                )
            }
        },
    ) { padding ->
        val overview = model.overview
        val error = model.loadError
        when {
            error != null -> Text(stringResource(R.string.load_failed, error), modifier = Modifier.padding(padding).padding(24.dp))
            overview != null -> {
                TasksScreen(overview, actions, padding)
                val entry = open?.let { id -> overview.entries.find { it.id == id } }
                AnimatedVisibility(
                    visible = entry != null,
                    enter = slideInHorizontally { it / 8 } + fadeIn(),
                    exit = slideOutHorizontally { it / 8 } + fadeOut(),
                ) {
                    // Keep showing the last entry while the view slides out.
                    var shown by remember { mutableStateOf(entry) }
                    if (entry != null) shown = entry
                    shown?.let { DetailScreen(it, model, padding, cannotOpen) { open = null } }
                }
            }
        }
    }
}
