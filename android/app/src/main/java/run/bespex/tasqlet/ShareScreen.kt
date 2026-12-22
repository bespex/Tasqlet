package run.bespex.tasqlet

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.tasqlet.core.ListKind
import run.bespex.tasqlet.core.Overview
import run.bespex.tasqlet.core.Shared
import run.bespex.tasqlet.kit.LocalWide

/**
 * What another app shared (A55): first the choice between a new task, a new idea and an entry that is
 * there already; "new" opens the form of "Neu", filled in.
 */
@Composable
fun ShareScreen(
    shared: Shared, overview: Overview, find: (String) -> List<String>, padding: PaddingValues,
    addNew: (title: String, note: String, task: Boolean, front: Boolean) -> Unit,
    addTo: (id: String) -> Unit, close: () -> Unit,
) {
    // Null: still choosing. True or false: the form for a new task or idea.
    var asTask by rememberSaveable { mutableStateOf<Boolean?>(null) }
    asTask?.let { task ->
        // The form closes itself after adding; that one call is not "back", so a failed save keeps the form.
        var added by remember { mutableStateOf(false) }
        CaptureScreen(
            padding, asTask = task,
            add = { title, note, t, front -> added = true; addNew(title, note, t, front) },
            initialTitle = shared.title, initialNote = shared.note, links = shared.links,
        ) { if (added) added = false else asTask = null }
        return
    }
    BackHandler(onBack = close)
    var query by rememberSaveable { mutableStateOf("") }
    val entries = remember(query, overview) {
        if (query.isBlank()) overview.entries else {
            val byId = overview.entries.associateBy { it.id }
            find(query).mapNotNull { byId[it] }
        }
    }
    val wide = LocalWide.current
    SubFrame(stringResource(R.string.share_title), close) {
    Box(Modifier.fillMaxSize().background(tq.page)) {
    Browse(padding) {
        if (!wide) item(key = "head") {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = stringResource(R.string.close), onClick = close),
                    contentAlignment = Alignment.Center,
                ) { Text("✕", fontSize = 22.sp, color = tq.ink) }
                Text(stringResource(R.string.share_title), color = tq.muted, fontWeight = FontWeight.SemiBold, fontSize = 16.sp)
            }
        }
        item(key = "shared") {
            Column(Modifier.fillMaxWidth().padding(horizontal = 2.dp, vertical = 8.dp)) {
                Text(shared.title, fontSize = 18.sp, fontFamily = TitleFont, fontWeight = FontWeight.SemiBold, maxLines = 3, overflow = TextOverflow.Ellipsis)
                val rest = shared.note.ifEmpty { shared.links.joinToString("\n") }
                if (rest.isNotEmpty()) Text(rest, color = tq.muted, fontSize = 13.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
        }
        item(key = "new") {
            Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                for (task in listOf(true, false)) Box(
                    Modifier.weight(1f).card(RoundedCornerShape(14.dp), lift = 2.dp).clickable(role = Role.Button) { asTask = task }
                        .heightIn(min = 52.dp),
                    contentAlignment = Alignment.Center,
                ) { Text(stringResource(if (task) R.string.share_new_task else R.string.share_new_idea), fontSize = 15.sp, fontWeight = FontWeight.SemiBold) }
            }
        }
        item(key = "existing") {
            Column(Modifier.padding(top = 12.dp)) {
                Text(stringResource(R.string.share_existing), color = tq.muted, fontSize = 13.sp, modifier = Modifier.padding(bottom = 8.dp))
                Box(Modifier.fillMaxWidth().card(RoundedCornerShape(14.dp), lift = 2.dp).heightIn(min = 48.dp).padding(horizontal = 16.dp), contentAlignment = Alignment.CenterStart) {
                    if (query.isEmpty()) Text(stringResource(R.string.search_hint), color = tq.faint, fontSize = 16.5.sp)
                    BasicTextField(
                        value = query, onValueChange = { query = it.replace("\n", "") }, singleLine = true,
                        textStyle = TextStyle(fontSize = 16.5.sp, color = tq.ink), cursorBrush = SolidColor(tq.accent),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
        if (entries.isEmpty() && query.isNotBlank()) item(key = "none") { Nothing("🔍", stringResource(R.string.search_none)) }
        // Tasks first, as in the bar below.
        itemsIndexed(entries.sortedBy { it.list != ListKind.FOCUS }, key = { _, e -> e.id }) { i, e ->
            if (i > 0) Box(Modifier.fillMaxWidth().height(1.dp).background(tq.line))
            HitRow(e) { addTo(e.id) }
        }
    }
    }
    }
}
