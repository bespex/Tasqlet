package run.bespex.tasqlet

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import run.bespex.tasqlet.core.Entry
import run.bespex.tasqlet.core.FfiException
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Overview
import run.bespex.tasqlet.core.loadOverview
import java.io.File

/** First stage of the app (T22): the open entries of the data folder, read through the core. */
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val dataDir = File(filesDir, "data").apply { mkdirs() }
        val loaded = try {
            Result.success(loadOverview(dataDir.absolutePath))
        } catch (e: FfiException) {
            Result.failure(e)
        }
        setContent {
            TasqletTheme {
                Scaffold(modifier = Modifier.fillMaxSize()) { padding ->
                    loaded.fold(
                        onSuccess = { Lists(it, padding) },
                        onFailure = { Message(stringResource(R.string.load_failed, it.message ?: ""), padding) },
                    )
                }
            }
        }
    }
}

@Composable
fun TasqletTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme(), content = content)
}

@Composable
fun Lists(overview: Overview, padding: PaddingValues) {
    if (overview.entries.isEmpty()) {
        Message(stringResource(R.string.empty), padding)
        return
    }
    val sections = listOf(
        R.string.list_focus to ListKind.FOCUS,
        R.string.list_intermezzo to ListKind.INTERMEZZO,
        R.string.list_ideas to ListKind.IDEA,
    )
    LazyColumn(contentPadding = padding, modifier = Modifier.fillMaxSize()) {
        for ((title, kind) in sections) {
            val entries = overview.entries.filter { it.list == kind }
            if (entries.isEmpty()) continue
            item(key = kind.name) {
                Text(
                    stringResource(title),
                    style = MaterialTheme.typography.titleSmall,
                    color = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 4.dp),
                )
            }
            items(entries, key = { it.id }) { EntryRow(it) }
        }
    }
}

@Composable
fun EntryRow(entry: Entry) {
    Row(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp)) {
        Column {
            Text(
                entry.title,
                style = MaterialTheme.typography.bodyLarge,
                fontWeight = if (entry.active) FontWeight.SemiBold else FontWeight.Normal,
            )
            if (entry.stepsTotal > 0u) {
                Text(
                    stringResource(R.string.steps, entry.stepsDone.toInt(), entry.stepsTotal.toInt()),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
fun Message(text: String, padding: PaddingValues) {
    Text(
        text,
        style = MaterialTheme.typography.bodyLarge,
        modifier = Modifier.padding(padding).padding(24.dp),
    )
}
