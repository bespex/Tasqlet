package run.bespex.tasqlet

import android.app.Application
import android.content.Intent
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import run.bespex.tasqlet.core.RoundException
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.delay
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import run.bespex.tasqlet.core.Endpoint
import run.bespex.tasqlet.core.FfiException
import run.bespex.tasqlet.core.PairingCode
import run.bespex.tasqlet.core.PairingProblem
import run.bespex.tasqlet.core.Problem
import run.bespex.tasqlet.core.S3Place
import run.bespex.tasqlet.core.SyncProvider
import run.bespex.tasqlet.core.SyncProviders
import run.bespex.tasqlet.core.SyncSetup
import run.bespex.tasqlet.core.SyncStorage
import run.bespex.tasqlet.core.TestResult
import run.bespex.tasqlet.core.TestStep
import run.bespex.tasqlet.core.VaultException
import run.bespex.tasqlet.core.syncCheckKey
import run.bespex.tasqlet.core.syncLoadSetup
import run.bespex.tasqlet.core.syncNewDevice
import run.bespex.tasqlet.core.syncProviders
import run.bespex.tasqlet.core.syncReadPairing
import run.bespex.tasqlet.core.syncRemoveSetup
import run.bespex.tasqlet.core.syncResolve
import run.bespex.tasqlet.core.syncSaveSetup
import run.bespex.tasqlet.core.syncSuggestPassphrase
import run.bespex.tasqlet.core.syncTest
import run.bespex.tasqlet.core.syncUnlock
import java.io.File
import java.util.Locale

/** The steps of setting up, by pairing (scan, confirm) or by hand (choose, place, access, passphrase). */
enum class SetupStep { SCAN, CONFIRM, CHOOSE, PLACE, ACCESS, PASSPHRASE }

/**
 * One run of the setup. Kept in the view model, not in saved state: it may hold the S3 secret and
 * the vault key, which must not land in a bundle on disk.
 */
class SetupFlow(val pairing: Boolean) {
    var step by mutableStateOf(if (pairing) SetupStep.SCAN else SetupStep.CHOOSE)
        private set
    private val back = mutableListOf<SetupStep>()

    /** A message for the user (string resource) and its detail. */
    var problem by mutableStateOf<Pair<Int, String?>?>(null)
    var busy by mutableStateOf<Int?>(null)

    // By pairing.
    var code by mutableStateOf<PairingCode?>(null)

    // By hand.
    var providers by mutableStateOf<SyncProviders?>(null)
    /** The chosen provider; none with [ownFolder]. */
    var provider by mutableStateOf<SyncProvider?>(null)
    var ownFolder by mutableStateOf(false)
    var region by mutableStateOf("")
    val values = mutableStateMapOf<String, String>()
    var endpoint by mutableStateOf<Endpoint?>(null)
    var tested by mutableStateOf<Boolean?>(null)
    /** The storage holds Tasqlet data already: join with its passphrase instead of a new one. */
    var vault by mutableStateOf(false)
    var passphrase by mutableStateOf("")
    var written by mutableStateOf(false)

    // Both: the chosen folder, a content:// tree.
    var folder by mutableStateOf<Uri?>(null)
    var folderName by mutableStateOf<String?>(null)

    fun go(next: SetupStep) {
        back += step
        step = next
        problem = null
    }

    /** One step back; false at the first. */
    fun back(): Boolean {
        if (busy != null || back.isEmpty()) return false
        step = back.removeAt(back.lastIndex)
        problem = null
        // The storage may have changed meanwhile: test again before going on.
        if (step == SetupStep.ACCESS) tested = null
        return true
    }

    fun value(key: String) = values[key].orEmpty().trim()

    /** Where the vault is, once enough is known. */
    fun storage(): SyncStorage? {
        val place = code?.place
        if (place != null) return SyncStorage.S3(place)
        if (pairing || ownFolder) return folder?.let { SyncStorage.Folder(it.toString()) }
        val p = provider ?: return null
        val e = endpoint ?: return null
        return SyncStorage.S3(
            S3Place(p.id, e.endpoint, e.region, e.virtualHosted, value("bucket"), "", value("access_key_id")),
        )
    }

    fun secret(): String? = code?.secret ?: value("secret_access_key").ifEmpty { null }
}

/** How long after a change the round starts, so that a burst of changes makes one round. */
private const val AFTER_CHANGE_MS = 5_000L

/** While the app is on screen, a round this often fetches the other devices' changes. */
private const val EVERY_MS = 60_000L

/** Why the last round failed: a message (string resource) and its detail. */
data class SyncFailure(val text: Int, val detail: String?)

/** The Keystore no longer holds this device's key (restored phone, cleared credentials). */
private class KeyMissing : Exception("no key in the keystore")

/**
 * The sync's setup on this phone (T27): what `sync.json` says, the secrets in the Keystore, and
 * the run of the setup, and the rounds (T28, A10, A41): when the app is opened and every minute while
 * it is on screen, shortly after a change, and on request; nothing in the background. Everything slow (network, Argon2id) runs off the main thread.
 */
class SyncModel(app: Application) : AndroidViewModel(app) {
    private val context get() = getApplication<Application>()
    private val configDir get() = context.filesDir.absolutePath
    private val dataDir get() = File(context.filesDir, "data").absolutePath
    private val secrets by lazy { SecretStore(context) }

    var setup by mutableStateOf<SyncSetup?>(null)
        private set
    var flow by mutableStateOf<SetupFlow?>(null)
        private set

    private val notices = Channel<Int>(Channel.CONFLATED)
    /** What the app says when the setup is done. */
    val notice = notices.receiveAsFlow()

    /** A round is running. */
    var syncing by mutableStateOf(false)
        private set
    /** The round asked for by hand is not done yet. */
    var pulling by mutableStateOf(false)
        private set
    /** End of the last successful round (milliseconds since 1970). */
    var lastSync by mutableStateOf<Long?>(null)
        private set
    var failure by mutableStateOf<SyncFailure?>(null)
        private set

    private var tasks: TasksModel? = null
    private val wake = Channel<Unit>(Channel.CONFLATED)
    /** Held during a round and while the setup is saved or removed, so they never meet half way. */
    private val rounds = Mutex()
    private var pending: Job? = null
    private var watching: Job? = null
    private val loaded = viewModelScope.launch {
        setup = withContext(Dispatchers.IO) { runCatching { syncLoadSetup(configDir) }.getOrNull() }
    }

    init {
        viewModelScope.launch {
            loaded.join()
            for (u in wake) round()
        }
    }

    /** The entries to keep in step. */
    fun attach(model: TasksModel) {
        tasks = model
        model.onChange = ::changed
    }

    private fun changed() {
        pending?.cancel()
        pending = viewModelScope.launch {
            delay(AFTER_CHANGE_MS)
            wake.trySend(Unit)
        }
    }

    /** The app came to the front: fetch the other devices' changes now and then every minute. */
    fun looked() {
        watching?.cancel()
        watching = viewModelScope.launch {
            while (true) {
                wake.trySend(Unit)
                delay(EVERY_MS)
            }
        }
    }

    /** The app is left: send what waits, without the pause. */
    fun leaving() {
        watching?.cancel()
        if (pending?.isActive == true) {
            pending?.cancel()
            wake.trySend(Unit)
        }
    }

    /** Sync now, by pulling down or from the settings. */
    fun syncNow() {
        if (setup == null) return
        pulling = true
        wake.trySend(Unit)
    }

    /** One round; its outcome is kept for the settings, a failed one asked for by hand is also said. */
    private suspend fun round() {
        val model = tasks
        rounds.withLock {
            val s = setup
            if (s != null && model != null) {
                syncing = true
                try {
                    val core = model.core()
                    val changed = withContext(Dispatchers.IO) {
                        val key = secrets.get(SecretStore.vaultKey(s.device)) ?: throw KeyMissing()
                        val secret = (s.storage as? SyncStorage.S3)?.let { secrets.get(SecretStore.s3Secret(s.device)) }
                        core.sync(s, secret, access(s.storage), key)
                    }
                    if (changed) model.refresh()
                    lastSync = System.currentTimeMillis()
                    failure = null
                } catch (e: Exception) {
                    failure = failureOf(e)
                    if (pulling) notices.send(R.string.notice_sync_failed)
                } finally {
                    syncing = false
                }
            }
        }
        pulling = false
    }

    private fun failureOf(e: Exception) = when (e) {
        is RoundException.Storage -> SyncFailure(problemText(e.problem, TestStep.CONNECT), e.detail)
        is RoundException.WrongKey -> SyncFailure(R.string.vault_wrong_key, e.detail)
        is RoundException.NoVault -> SyncFailure(R.string.vault_missing, e.detail)
        is RoundException.Files -> SyncFailure(R.string.sync_files, e.detail)
        is KeyMissing -> SyncFailure(R.string.sync_key_missing, null)
        else -> SyncFailure(R.string.sync_failed, e.message ?: e.javaClass.simpleName)
    }

    fun start(pairing: Boolean) {
        val f = SetupFlow(pairing)
        flow = f
        if (!pairing) loadProviders(f)
    }

    fun close() {
        flow = null
    }

    private val german get() = Locale.getDefault().language == "de"

    private fun loadProviders(f: SetupFlow) = viewModelScope.launch {
        f.providers = withContext(Dispatchers.IO) { syncProviders(context.cacheDir.absolutePath, german) }
    }

    /** The name of a folder for display. */
    fun folderName(uri: String): String = SafFolder.name(context, Uri.parse(uri)) ?: uri

    /** The endpoint for the region and values chosen so far, or null while something is missing. */
    fun resolve(f: SetupFlow) {
        val p = f.provider ?: return
        f.endpoint = try {
            syncResolve(p.id, f.region.ifBlank { null }, p.placeFields.associate { it.key to f.value(it.key) })
        } catch (_: FfiException) {
            null
        }
    }

    /** A folder picked in the system's picker; kept accessible across restarts. */
    fun folderChosen(f: SetupFlow, uri: Uri) {
        context.contentResolver.takePersistableUriPermission(
            uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
        )
        f.folder = uri
        f.folderName = SafFolder.name(context, uri)
        f.tested = null
        if (f.pairing) pairNow(f) else f.go(SetupStep.ACCESS)
    }

    private fun access(storage: SyncStorage) = (storage as? SyncStorage.Folder)?.let { SafFolder(context, Uri.parse(it.uri)) }

    /** A text the camera read: a pairing code to confirm, or why not. */
    fun scanned(f: SetupFlow, text: String) {
        if (f.step != SetupStep.SCAN) return
        try {
            f.code = syncReadPairing(text)
            f.go(SetupStep.CONFIRM)
        } catch (e: PairingProblem.Newer) {
            f.problem = R.string.pair_newer to null
        } catch (e: PairingProblem.Invalid) {
            f.problem = R.string.pair_invalid to e.message
        } catch (e: PairingProblem) {
            f.problem = R.string.pair_not_code to null
        }
    }

    /** Pairing: test the storage of the code, check its key, save. */
    fun pairNow(f: SetupFlow) = run(f, R.string.busy_testing) {
        val storage = f.storage() ?: return@run
        val code = f.code ?: return@run
        val result = withContext(Dispatchers.IO) { syncTest(storage, code.secret, access(storage)) }
        when {
            result is TestResult.Failed -> f.problem = problemText(result.problem, result.step) to result.detail
            result is TestResult.Works && !result.vault -> f.problem = R.string.vault_missing to null
            else -> {
                withContext(Dispatchers.IO) { syncCheckKey(storage, code.secret, access(storage), code.key) }
                save(f, storage, code.secret, code.key)
            }
        }
    }

    /** By hand: the connection test (A24). */
    fun test(f: SetupFlow) = run(f, R.string.busy_testing) {
        val storage = f.storage() ?: return@run
        f.tested = null
        val result = withContext(Dispatchers.IO) { syncTest(storage, f.secret(), access(storage)) }
        when (result) {
            is TestResult.Failed -> f.problem = problemText(result.problem, result.step) to result.detail
            is TestResult.Works -> {
                f.tested = true
                f.vault = result.vault
                f.written = false
                f.passphrase = if (result.vault) "" else syncSuggestPassphrase()
            }
        }
    }

    fun suggest(f: SetupFlow) {
        f.passphrase = syncSuggestPassphrase()
        f.written = false
    }

    /** By hand: make the vault or open it with its passphrase, then save. */
    fun finish(f: SetupFlow) = run(f, R.string.busy_saving) {
        val storage = f.storage() ?: return@run
        val key = withContext(Dispatchers.IO) { syncUnlock(storage, f.secret(), access(storage), f.passphrase, !f.vault) }
        save(f, storage, f.secret(), key)
    }

    /** Secrets into the Keystore first, then `sync.json`: a setup on disk always has its secrets. */
    private suspend fun save(f: SetupFlow, storage: SyncStorage, secret: String?, key: String) {
        val saved = rounds.withLock { withContext(Dispatchers.IO) {
            val device = syncNewDevice()
            secrets.put(SecretStore.vaultKey(device), key)
            if (storage is SyncStorage.S3 && secret != null) secrets.put(SecretStore.s3Secret(device), secret)
            val new = SyncSetup(device, storage)
            syncSaveSetup(configDir, new)
            setup?.takeIf { it.device != device }?.let { forget(it, keep = new) }
            new
        } }
        setup = saved
        failure = null
        lastSync = null
        wake.trySend(Unit)
        if (flow === f) flow = null
        notices.send(R.string.notice_sync_ready)
    }

    /** Drop the secrets of [old] and its folder access, unless the setup [keep] uses that folder. */
    private fun forget(old: SyncSetup, keep: SyncSetup?) {
        secrets.remove(SecretStore.vaultKey(old.device))
        secrets.remove(SecretStore.s3Secret(old.device))
        val folder = (old.storage as? SyncStorage.Folder)?.uri
        if (folder != null && folder != (keep?.storage as? SyncStorage.Folder)?.uri) {
            runCatching {
                context.contentResolver.releasePersistableUriPermission(
                    Uri.parse(folder), Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
                )
            }
        }
    }

    /** End the sync here: setup, secrets and sync state go; the entries and the storage stay. */
    fun remove(done: () -> Unit) = viewModelScope.launch {
        val old = setup ?: return@launch
        rounds.withLock {
            withContext(Dispatchers.IO) {
                syncRemoveSetup(configDir, dataDir)
                forget(old, keep = null)
            }
            setup = null
            failure = null
            lastSync = null
        }
        done()
    }

    /** A step that takes time: shows [busy], turns errors into a message. */
    private fun run(f: SetupFlow, busy: Int, block: suspend () -> Unit) {
        if (f.busy != null) return
        f.problem = null
        f.busy = busy
        viewModelScope.launch {
            try {
                block()
            } catch (e: VaultException.TooShort) {
                f.problem = R.string.vault_too_short to null
            } catch (e: VaultException.Wrong) {
                f.problem = (if (f.pairing) R.string.vault_wrong_key else R.string.vault_wrong) to null
            } catch (e: VaultException.Exists) {
                f.problem = R.string.vault_exists to null
            } catch (e: VaultException.Missing) {
                f.problem = R.string.vault_missing to null
            } catch (e: VaultException.Storage) {
                f.problem = problemText(e.problem, TestStep.CONNECT) to e.detail
            } catch (e: Exception) {
                f.problem = R.string.sync_failed to (e.message ?: e.javaClass.simpleName)
            } finally {
                f.busy = null
            }
        }
    }
}

/** The message for a storage problem (A24), as on the desktop. */
fun problemText(problem: Problem, step: TestStep): Int = when (problem) {
    Problem.UNREACHABLE -> R.string.problem_unreachable
    Problem.UNAUTHORIZED -> R.string.problem_unauthorized
    Problem.FORBIDDEN -> if (step == TestStep.DELETE) R.string.problem_no_delete else R.string.problem_forbidden
    Problem.NOT_FOUND -> R.string.problem_not_found
    Problem.CLOCK_SKEW -> R.string.problem_clock
    Problem.UNAVAILABLE -> R.string.problem_unavailable
    Problem.INCONSISTENT -> R.string.problem_inconsistent
    Problem.OTHER -> R.string.problem_other
}
