package run.bespex.tasqlet

import run.bespex.tasqlet.kit.LocalWide
import run.bespex.tasqlet.kit.formWidth

import android.text.format.DateUtils
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.tasqlet.core.SyncField
import run.bespex.tasqlet.core.SyncProvider
import run.bespex.tasqlet.core.SyncStorage

// ---- the section in "Einstellungen" ---------------------------------------------------------

/** "Synchronisieren" in the settings: not set up (pair or set up by hand), or what is set up. */
@Composable
fun SyncSection(model: SyncModel, say: (Int) -> Unit) {
    Label(stringResource(R.string.settings_sync), 0, showCount = false)
    val setup = model.setup
    Column(
        Modifier.fillMaxWidth().card(RoundedCornerShape(16.dp), lift = 3.dp).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (setup == null) {
            Text(stringResource(R.string.sync_none), fontSize = 16.sp, lineHeight = 22.sp)
            Text(stringResource(R.string.sync_why), color = tq.muted, fontSize = 14.sp, lineHeight = 20.sp)
            BigButton(stringResource(R.string.sync_pair), tq.accent, tq.onAccent, Modifier.fillMaxWidth()) { model.start(pairing = true) }
            Quiet(stringResource(R.string.sync_by_hand)) { model.start(pairing = false) }
        } else {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(Modifier.size(26.dp).clip(CircleShape).background(tq.ok), contentAlignment = Alignment.Center) {
                    Text("✓", color = tq.onOk, fontWeight = FontWeight.Bold, fontSize = 15.sp)
                }
                Text(stringResource(R.string.sync_ready), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
            }
            Fact(stringResource(R.string.sync_storage), storageLine(setup.storage, model))
            Fact(stringResource(R.string.sync_device), setup.device)
            val last = model.lastSync
            Fact(
                stringResource(R.string.sync_last),
                when {
                    model.syncing -> stringResource(R.string.sync_running)
                    last == null -> stringResource(R.string.sync_not_yet)
                    else -> DateUtils.formatDateTime(
                        LocalContext.current, last,
                        DateUtils.FORMAT_SHOW_TIME or DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_ABBREV_ALL,
                    )
                },
            )
            model.failure?.let { f ->
                Column {
                    Text(stringResource(f.text), color = tq.accent, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, lineHeight = 20.sp)
                    f.detail?.let { Text(it, color = tq.muted, fontSize = 12.sp, lineHeight = 17.sp) }
                }
            }
            BigButton(stringResource(R.string.sync_now), tq.accent, tq.onAccent, Modifier.fillMaxWidth()) { model.syncNow() }
            Text(stringResource(R.string.sync_keystore), color = tq.muted, fontSize = 13.sp, lineHeight = 18.sp)
            var asking by remember { mutableStateOf(false) }
            Quiet(stringResource(R.string.sync_end), color = tq.accent) { asking = true }
            if (asking) {
                AlertDialog(
                    onDismissRequest = { asking = false },
                    containerColor = tq.surface,
                    title = { Text(stringResource(R.string.sync_end_ask)) },
                    text = { Text(stringResource(R.string.sync_end_text), color = tq.muted) },
                    confirmButton = {
                        TextButton({ asking = false; model.remove { say(R.string.notice_sync_ended) } }) {
                            Text(stringResource(R.string.sync_end_yes), color = tq.accent, fontWeight = FontWeight.Bold)
                        }
                    },
                    dismissButton = { TextButton({ asking = false }) { Text(stringResource(R.string.cancel), color = tq.ink) } },
                )
            }
        }
    }
}

@Composable
private fun storageLine(storage: SyncStorage, model: SyncModel): String = when (storage) {
    is SyncStorage.Folder -> remember(storage.uri) { model.folderName(storage.uri) }
    is SyncStorage.S3 -> storage.place.bucket + " · " + storage.place.endpoint.removePrefix("https://")
}

@Composable
private fun Fact(label: String, value: String) {
    Column {
        Text(label.uppercase(), color = tq.muted, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 1.sp)
        Text(value, fontSize = 15.sp, modifier = Modifier.padding(top = 2.dp))
    }
}

/** A quiet text button: no box, springs and ticks like the tabs (A37). */
@Composable
internal fun Quiet(text: String, color: androidx.compose.ui.graphics.Color = tq.ink, onClick: () -> Unit) {
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    Text(
        text, color = color, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center,
        modifier = Modifier.fillMaxWidth().springy(press)
            .clickable(interactionSource = press, indication = null, role = Role.Button) { tick(); onClick() }
            .padding(vertical = 12.dp),
    )
}

// ---- the setup -----------------------------------------------------------------------------

/** The setup as a full screen: pairing with the desktop's code, or step by step by hand. */
@Composable
fun SetupScreen(f: SetupFlow, model: SyncModel, padding: PaddingValues) {
    BackHandler { if (!f.back()) model.close() }
    val pickFolder = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) model.folderChosen(f, uri)
    }
    // Wide (A54): the way back and the title in the rail at the left, the steps no wider than a form (rule 13).
    val wide = LocalWide.current
    SubFrame(stringResource(if (f.pairing) R.string.sync_pair else R.string.sync_setup), { if (!f.back()) model.close() }) {
    Column(Modifier.then(if (wide) Modifier.formWidth() else Modifier).fillMaxSize().background(tq.page).padding(top = padding.calculateTopPadding()).imePadding()) {
        if (wide) Box(Modifier.height(12.dp))
        else Row(Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier.size(48.dp).clip(CircleShape).clickable(onClickLabel = stringResource(R.string.back)) { if (!f.back()) model.close() },
                contentAlignment = Alignment.Center,
            ) { Text(if (f.step == SetupStep.SCAN || f.step == SetupStep.CHOOSE) "✕" else "‹", fontSize = 24.sp, color = tq.ink) }
            Text(
                stringResource(if (f.pairing) R.string.sync_pair else R.string.sync_setup),
                color = tq.muted, fontWeight = FontWeight.SemiBold, fontSize = 16.sp,
                modifier = Modifier.weight(1f), textAlign = TextAlign.Center,
            )
            Box(Modifier.size(48.dp))
        }
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 18.dp).padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            when (f.step) {
                SetupStep.SCAN -> Scan(f, model)
                SetupStep.CONFIRM -> Confirm(f, model) { pickFolder.launch(null) }
                SetupStep.CHOOSE -> Choose(f, model) { pickFolder.launch(null) }
                SetupStep.PLACE -> Place(f, model)
                SetupStep.ACCESS -> Access(f, model)
                SetupStep.PASSPHRASE -> Passphrase(f, model)
            }
            f.busy?.let { Busy(stringResource(it)) }
            f.problem?.let { (text, detail) -> ProblemCard(stringResource(text), detail) }
        }
        Box(Modifier.navigationBarsPadding())
    }
    }
}

@Composable
private fun Title(text: String) {
    Text(text, fontSize = 26.sp, lineHeight = 31.sp, fontWeight = FontWeight.Light, letterSpacing = (-0.3).sp, modifier = Modifier.padding(top = 4.dp))
}

@Composable
private fun Para(text: String) {
    Text(text, color = tq.muted, fontSize = 15.sp, lineHeight = 21.sp)
}

@Composable
private fun Busy(text: String) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(vertical = 4.dp)) {
        CircularProgressIndicator(Modifier.size(20.dp), color = tq.accent, strokeWidth = 2.5.dp)
        Text(text, color = tq.muted, fontSize = 15.sp)
    }
}

@Composable
private fun ProblemCard(text: String, detail: String?) {
    Column(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(tq.accentSoft)
            .border(1.dp, tq.accent.copy(alpha = 0.35f), RoundedCornerShape(18.dp)).padding(16.dp),
    ) {
        Text(text, fontSize = 15.sp, lineHeight = 21.sp, color = tq.ink)
        if (!detail.isNullOrBlank()) {
            Text(detail, color = tq.muted, fontSize = 12.sp, lineHeight = 16.sp, fontFamily = FontFamily.Monospace, modifier = Modifier.padding(top = 8.dp))
        }
    }
}

@Composable
private fun Works(text: String) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(tq.okSoft).padding(16.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text("✓", color = tq.ok, fontWeight = FontWeight.Bold, fontSize = 16.sp)
        Text(text, fontSize = 15.sp, lineHeight = 21.sp)
    }
}

@Composable
private fun Primary(text: String, enabled: Boolean = true, onClick: () -> Unit) {
    BigButton(text, if (enabled) tq.accent else tq.surface3, if (enabled) tq.onAccent else tq.muted, Modifier.fillMaxWidth()) {
        if (enabled) onClick()
    }
}

/** A labelled text field on a card. */
@Composable
private fun Input(
    label: String, value: String, hint: String? = null, secret: Boolean = false,
    keyboard: KeyboardType = KeyboardType.Text, mono: Boolean = false, wrap: Boolean = false, onChange: (String) -> Unit,
) {
    var shown by remember { mutableStateOf(false) }
    Column {
        Text(label, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = tq.muted, modifier = Modifier.padding(start = 4.dp, bottom = 6.dp))
        Row(
            Modifier.fillMaxWidth().card(RoundedCornerShape(16.dp), lift = 3.dp).heightIn(min = 54.dp).padding(start = 16.dp, end = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicTextField(
                value = value, onValueChange = { onChange(it.replace("\n", "")) }, singleLine = !wrap,
                textStyle = TextStyle(fontSize = 16.sp, color = tq.ink, fontFamily = if (mono || secret) FontFamily.Monospace else FontFamily.Default),
                cursorBrush = SolidColor(tq.accent),
                visualTransformation = if (secret && !shown) PasswordVisualTransformation() else VisualTransformation.None,
                keyboardOptions = KeyboardOptions(
                    keyboardType = if (secret) KeyboardType.Password else keyboard,
                    capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false,
                ),
                modifier = Modifier.weight(1f).padding(vertical = 14.dp),
            )
            if (secret) {
                Text(
                    stringResource(if (shown) R.string.secret_hide else R.string.secret_show),
                    color = tq.muted, fontSize = 13.sp, fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.clip(RoundedCornerShape(12.dp)).clickable { shown = !shown }.padding(horizontal = 12.dp, vertical = 12.dp),
                )
            } else {
                Box(Modifier.width(12.dp))
            }
        }
        if (hint != null) Text(hint, color = tq.muted, fontSize = 13.sp, lineHeight = 18.sp, modifier = Modifier.padding(start = 4.dp, top = 6.dp))
    }
}

/** A choice on a card: title, a line below, maybe a mark on the right. */
@Composable
private fun Choice(title: String, sub: String?, mark: String? = null, onClick: () -> Unit) {
    val tick = rememberTick()
    Row(
        Modifier.fillMaxWidth().card(RoundedCornerShape(16.dp), lift = 3.dp).clickable { tick(); onClick() }.padding(horizontal = 16.dp, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(title, fontSize = 17.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f, fill = false))
                if (mark != null) {
                    Text(
                        mark, color = tq.ok, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 0.5.sp,
                        modifier = Modifier.clip(RoundedCornerShape(10.dp)).background(tq.okSoft).padding(horizontal = 8.dp, vertical = 3.dp),
                    )
                }
            }
            if (sub != null) Text(sub, color = tq.muted, fontSize = 14.sp, lineHeight = 19.sp, modifier = Modifier.padding(top = 3.dp))
        }
        Text("›", color = tq.muted, fontSize = 22.sp, modifier = Modifier.padding(start = 10.dp))
    }
}

@Composable
private fun OpenLink(text: String, url: String) {
    val context = LocalContext.current
    Text(
        "↗ $text", color = tq.accent, fontSize = 15.sp, fontWeight = FontWeight.SemiBold,
        modifier = Modifier.clip(RoundedCornerShape(12.dp)).clickable {
            if (url.startsWith("https://")) {
                try {
                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
                } catch (_: ActivityNotFoundException) {
                }
            }
        }.padding(vertical = 6.dp, horizontal = 4.dp),
    )
}

// ---- pairing -----------------------------------------------------------------------------------

@Composable
private fun Scan(f: SetupFlow, model: SyncModel) {
    Title(stringResource(R.string.pair_title))
    Para(stringResource(R.string.pair_how))
    QrScanner(Modifier.padding(top = 6.dp), byHand = { model.start(pairing = false) }) { model.scanned(f, it) }
    Text(stringResource(R.string.pair_private), color = tq.muted, fontSize = 13.sp, lineHeight = 18.sp)
}

@Composable
private fun Confirm(f: SetupFlow, model: SyncModel, pickFolder: () -> Unit) {
    val place = f.code?.place
    if (place != null) {
        Title(stringResource(R.string.pair_confirm_title))
        Para(stringResource(R.string.pair_confirm))
        Column(
            Modifier.fillMaxWidth().card(RoundedCornerShape(16.dp), lift = 3.dp).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Fact(stringResource(R.string.sync_address), place.endpoint)
            Fact(stringResource(R.string.field_bucket), place.bucket + if (place.prefix.isNotEmpty()) " / " + place.prefix else "")
            if (place.region.isNotEmpty()) Fact(stringResource(R.string.field_region), place.region)
            Fact(stringResource(R.string.field_key_id), place.accessKeyId)
        }
        if (f.busy == null) Primary(stringResource(R.string.pair_yes)) { model.pairNow(f) }
    } else {
        Title(stringResource(R.string.pair_folder_title))
        Para(stringResource(R.string.pair_folder))
        f.folderName?.let { Fact(stringResource(R.string.sync_folder), it) }
        if (f.busy == null) Primary(stringResource(if (f.folder == null) R.string.folder_pick else R.string.folder_pick_other)) { pickFolder() }
        if (f.folder != null && f.busy == null) Quiet(stringResource(R.string.try_again)) { model.pairNow(f) }
    }
}

// ---- by hand -------------------------------------------------------------------------------------

@Composable
private fun Choose(f: SetupFlow, model: SyncModel, pickFolder: () -> Unit) {
    Title(stringResource(R.string.choose_title))
    val list = f.providers
    if (list == null) {
        Busy(stringResource(R.string.loading))
        return
    }
    if (!list.fresh) Para(stringResource(R.string.list_old, list.updated))
    Label(stringResource(R.string.choose_provider), 0, showCount = false)
    list.providers.forEach { p ->
        Choice(p.name, p.pricing, if (p.tested) stringResource(R.string.tested).uppercase() else null) {
            f.provider = p
            f.ownFolder = false
            f.region = p.regions.firstOrNull()?.id.orEmpty()
            f.values.clear()
            f.tested = null
            model.resolve(f)
            f.go(SetupStep.PLACE)
        }
    }
    Label(stringResource(R.string.choose_folder), 0, showCount = false)
    Choice(stringResource(R.string.own_folder), stringResource(R.string.own_folder_sub)) {
        f.provider = null
        f.ownFolder = true
        f.tested = null
        pickFolder()
    }
}

@Composable
private fun Place(f: SetupFlow, model: SyncModel) {
    val p = f.provider ?: return
    Title(p.name)
    Steps(p)
    if (p.regions.isNotEmpty()) {
        Label(stringResource(R.string.field_region), 0, showCount = false)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            p.regions.forEach { r ->
                val on = f.region == r.id
                Text(
                    r.label, fontSize = 14.sp, fontWeight = if (on) FontWeight.Bold else FontWeight.Medium,
                    color = if (on) tq.accent else tq.ink,
                    modifier = Modifier.clip(RoundedCornerShape(14.dp)).background(if (on) tq.accentSoft else tq.surface2)
                        .border(1.dp, if (on) tq.accent.copy(alpha = 0.5f) else tq.line, RoundedCornerShape(14.dp))
                        .clickable { f.region = r.id; model.resolve(f) }.padding(horizontal = 14.dp, vertical = 10.dp),
                )
            }
        }
        val other = p.regions.none { it.id == f.region }
        Input(stringResource(R.string.region_other), if (other) f.region else "", stringResource(R.string.region_hint), mono = true) {
            f.region = it.trim().lowercase()
            model.resolve(f)
        }
    }
    p.placeFields.forEach { field -> FieldInput(f, field) { model.resolve(f) } }
    val e = f.endpoint
    if (e != null) {
        Label(stringResource(R.string.sync_address), 0, showCount = false)
        Text(
            e.endpoint, fontFamily = FontFamily.Monospace, fontSize = 15.sp,
            modifier = Modifier.fillMaxWidth().card(RoundedCornerShape(16.dp), lift = 3.dp).padding(16.dp),
        )
        Primary(stringResource(R.string.address_yes)) { f.go(SetupStep.ACCESS) }
    }
}

@Composable
private fun Steps(p: SyncProvider) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        p.steps.forEachIndexed { i, s ->
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("${i + 1}", color = tq.accent, fontWeight = FontWeight.Bold, fontSize = 15.sp, modifier = Modifier.width(18.dp))
                Text(s, fontSize = 15.sp, lineHeight = 21.sp, modifier = Modifier.weight(1f))
            }
        }
        p.notes?.let { Para(it) }
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            OpenLink(stringResource(R.string.sign_up), p.signup)
            p.docs?.let { OpenLink(stringResource(R.string.docs), it) }
        }
    }
}

@Composable
private fun FieldInput(f: SetupFlow, field: SyncField, changed: () -> Unit = {}) {
    Input(field.label, f.values[field.key].orEmpty(), field.hint, secret = field.secret, mono = true) {
        f.values[field.key] = it
        f.tested = null
        changed()
    }
}

@Composable
private fun Access(f: SetupFlow, model: SyncModel) {
    val p = f.provider
    if (p != null) {
        Title(stringResource(R.string.access_title))
        Para(stringResource(R.string.access_text))
        p.accessFields.forEach { FieldInput(f, it) }
    } else {
        Title(stringResource(R.string.own_folder))
        Para(stringResource(R.string.own_folder_sub))
        f.folderName?.let { Fact(stringResource(R.string.sync_folder), it) }
    }
    val complete = p == null && f.folder != null || p != null && p.accessFields.all { f.value(it.key).isNotEmpty() }
    when {
        f.busy != null -> {}
        f.tested == true -> {
            Works(stringResource(if (f.vault) R.string.test_works_vault else R.string.test_works))
            Primary(stringResource(R.string.next)) { f.go(SetupStep.PASSPHRASE) }
        }
        else -> Primary(stringResource(R.string.test), complete) { model.test(f) }
    }
}

@Composable
private fun Passphrase(f: SetupFlow, model: SyncModel) {
    if (f.vault) {
        Title(stringResource(R.string.pass_join_title))
        Para(stringResource(R.string.pass_join))
        Input(stringResource(R.string.pass_label), f.passphrase, secret = true) { f.passphrase = it }
        if (f.busy == null) Primary(stringResource(R.string.pass_join_yes), f.passphrase.isNotBlank()) { model.finish(f) }
    } else {
        Title(stringResource(R.string.pass_new_title))
        Para(stringResource(R.string.pass_new))
        Input(stringResource(R.string.pass_new_label), f.passphrase, mono = true, wrap = true) { f.passphrase = it; f.written = false }
        Quiet(stringResource(R.string.pass_other)) { model.suggest(f) }
        val tick = rememberTick()
        Row(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).clickable { tick(); f.written = !f.written }.padding(vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Tick(f.written)
            Text(stringResource(R.string.pass_written), fontSize = 16.sp, lineHeight = 21.sp, modifier = Modifier.weight(1f))
        }
        if (f.busy == null) Primary(stringResource(R.string.pass_new_yes), f.written && f.passphrase.isNotBlank()) { model.finish(f) }
    }
}
