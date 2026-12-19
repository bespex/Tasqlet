//! Running the sync (Tasqlet-Android T34, A10, A17): a round shortly after every change, when the
//! popover opens, every few minutes, at start and right after the setup. Nothing happens without a setup (`sync.json`) or
//! while the data are read-only.
//!
//! The rounds run one after another on a thread of their own. The storage is only talked to
//! outside the lock on the items ([`Round`]): the app stays usable while it answers, and what
//! changes meanwhile is merged in and sent. The store is written before the sync state, so the
//! state never runs ahead of the file.
//!
//! The outcome (running, last success, error) is kept for the status display (T21) and sent to
//! the webview as [`ACTIVITY`].

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::Serialize;
use tasqlet_core::sync::{Round, STATE_FILE, SyncError, SyncState, Vault};
use tasqlet_sync::setup::{self, Setup, Storage};
use tauri::{AppHandle, Emitter, Manager};

use crate::data::{self, Data};
use crate::sync_setup::{S3_SECRET, VAULT_KEY, entry, kind, setup_path};

/// Event to the webview whenever the activity changes.
pub const ACTIVITY: &str = "sync-activity";

/// How long after a change the round starts, so that a burst of changes makes one round.
const AFTER_CHANGE: Duration = Duration::from_secs(5);
/// Rounds without local changes, to fetch those of the other devices (A10: every few minutes).
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Opening the popover starts a round unless the last one began less than this ago.
const LOOK_GAP: Duration = Duration::from_secs(30);

enum Nudge {
    Changed,
    Looked,
    Now,
}

static NUDGE: OnceLock<Sender<Nudge>> = OnceLock::new();
/// Held during a round, and by setup and removal, so they never meet half way.
static ROUND: Mutex<()> = Mutex::new(());
static ACTIVITY_NOW: Mutex<Activity> = Mutex::new(Activity {
    running: false,
    last_ok: None,
    error: None,
});

/// What the status display shows.
#[derive(Debug, Clone, Serialize)]
pub struct Activity {
    pub running: bool,
    /// End of the last successful round.
    pub last_ok: Option<DateTime<Utc>>,
    /// The last round failed: why.
    pub error: Option<Failure>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Failure {
    /// `unreachable`, `unauthorized`, `forbidden`, `not_found`, `clock_skew`, `unavailable`,
    /// `other` (as in the connection test, A24), or `keyring`, `wrong_key`, `no_vault`,
    /// `unexpected`, `files`.
    pub kind: String,
    pub detail: String,
}

impl Failure {
    fn new(kind: &str, detail: impl ToString) -> Self {
        Self {
            kind: kind.to_owned(),
            detail: detail.to_string(),
        }
    }

    fn of(e: &SyncError) -> Self {
        match e {
            SyncError::Transport(t) => Self::new(kind(t), t),
            SyncError::Crypto(c) => Self::new("wrong_key", c),
            SyncError::NoVault => Self::new("no_vault", e),
            SyncError::Format(_) | SyncError::Gap { .. } => Self::new("unexpected", e),
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The items changed here: sync shortly.
pub fn changed() {
    if let Some(tx) = NUDGE.get() {
        let _ = tx.send(Nudge::Changed);
    }
}

/// The popover opened: fetch the other devices' changes, unless that just happened.
pub fn looked() {
    if let Some(tx) = NUDGE.get() {
        let _ = tx.send(Nudge::Looked);
    }
}

/// Sync right away, e.g. after the setup.
pub fn now() {
    if let Some(tx) = NUDGE.get() {
        let _ = tx.send(Nudge::Now);
    }
}

/// Keep rounds away while the setup changes.
pub fn exclusive() -> MutexGuard<'static, ()> {
    lock(&ROUND)
}

/// Forget the outcome of earlier rounds, after the sync was ended.
pub fn reset(app: &AppHandle) {
    {
        let mut a = lock(&ACTIVITY_NOW);
        a.last_ok = None;
        a.error = None;
    }
    let _ = app.emit(ACTIVITY, activity());
    crate::tray::refresh(app);
}

/// Whether the last round failed, for the hint in tray and popover (T37).
pub fn failed() -> bool {
    lock(&ACTIVITY_NOW).error.is_some()
}

fn activity() -> Activity {
    lock(&ACTIVITY_NOW).clone()
}

/// An open entry whose note holds a conflict copy.
#[derive(Debug, Clone, Serialize)]
pub struct Conflict {
    pub id: String,
    pub title: String,
}

/// What the status display shows (T21): the activity, and the open entries with a conflict copy
/// in the note, while a sync is set up.
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    #[serde(flatten)]
    pub activity: Activity,
    pub conflicts: Vec<Conflict>,
}

#[tauri::command]
pub fn sync_activity(app: AppHandle) -> Status {
    let conflicts = app
        .state::<Data>()
        .store()
        .items()
        .iter()
        .filter(|it| it.state != tasqlet_core::State::Done)
        .filter(|it| tasqlet_core::sync::has_conflict_copy(&it.note))
        .map(|it| Conflict {
            id: it.id.to_string(),
            title: it.title.clone(),
        })
        .collect();
    Status {
        activity: activity(),
        conflicts,
    }
}

/// Sync now, from the status display.
#[tauri::command]
pub fn sync_now() {
    now();
}

/// Start the thread that runs the rounds; the first one runs at once.
pub fn start(app: &AppHandle) {
    let (tx, rx) = mpsc::channel();
    if NUDGE.set(tx).is_err() {
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("tasqlet-sync".into())
        .spawn(move || {
            let mut due = Instant::now();
            let mut last: Option<Instant> = None;
            loop {
                match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
                    Ok(Nudge::Changed) => due = due.min(Instant::now() + AFTER_CHANGE),
                    Ok(Nudge::Looked) => {
                        if last.is_none_or(|t| t.elapsed() >= LOOK_GAP) {
                            due = Instant::now();
                        }
                    }
                    Ok(Nudge::Now) => due = Instant::now(),
                    Err(RecvTimeoutError::Timeout) => {
                        last = Some(Instant::now());
                        run(&app);
                        due = Instant::now() + EVERY;
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
    if let Err(e) = spawned {
        eprintln!("tasqlet: sync not started: {e}");
    }
}

/// One round with its activity: running, then success or error.
fn run(app: &AppHandle) {
    let _round = exclusive();
    let setup = match Setup::load(&match setup_path() {
        Ok(p) => p,
        Err(_) => return,
    }) {
        Ok(Some(setup)) => setup,
        Ok(None) => return,
        Err(e) => {
            finish(app, Err(Failure::new("files", format!("sync.json: {e}"))));
            return;
        }
    };
    if !app.state::<Data>().writable() {
        return;
    }
    lock(&ACTIVITY_NOW).running = true;
    let _ = app.emit(ACTIVITY, activity());
    let outcome = round(app, &setup);
    finish(app, outcome);
}

fn finish(app: &AppHandle, outcome: Result<(), Failure>) {
    {
        let mut a = lock(&ACTIVITY_NOW);
        a.running = false;
        match outcome {
            Ok(()) => {
                a.last_ok = Some(Utc::now());
                a.error = None;
            }
            Err(f) => {
                eprintln!("tasqlet: sync failed ({}): {}", f.kind, f.detail);
                a.error = Some(f);
            }
        }
    }
    let _ = app.emit(ACTIVITY, activity());
    crate::tray::refresh(app);
}

fn round(app: &AppHandle, setup: &Setup) -> Result<(), Failure> {
    let secret = |name: &str| {
        entry(name, &setup.device)
            .and_then(|e| e.get_password().map_err(|e| e.to_string()))
            .map_err(|e| Failure::new("keyring", e))
    };
    let key = setup::decode_key(&secret(VAULT_KEY)?)
        .ok_or_else(|| Failure::new("keyring", "the vault key in the keyring is damaged"))?;
    let s3 = match setup.storage {
        Storage::S3 { .. } => Some(secret(S3_SECRET)?),
        Storage::Folder { .. } => None,
    };
    let transport =
        setup::transport(&setup.storage, s3.as_deref()).map_err(|e| Failure::new(kind(&e), &e))?;
    let vault = Vault::with_key(&*transport, key).map_err(|e| Failure::of(&e))?;

    let data = app.state::<Data>();
    let state_path = data::data_dir().join(STATE_FILE);
    // A state of another setup (other device ID) does not fit: join again (A17).
    let mut state = match SyncState::load(&state_path) {
        Ok(Some(s)) if s.device() == setup.device => s,
        Ok(_) => SyncState::new(&setup.device),
        Err(e) => return Err(Failure::new("files", format!("{STATE_FILE}: {e}"))),
    };
    let store = data.store();
    let mut round = match Round::begin(&store, &mut state, &vault) {
        // Packets this device still needed are gone: join again (A17).
        Err(SyncError::Gap { .. }) => {
            state = SyncState::new(&setup.device);
            Round::begin(&store, &mut state, &vault)
        }
        other => other,
    }
    .map_err(|e| Failure::of(&e))?;

    // An entry of a newer Tasqlet that this version cannot read: the data stay as they are and
    // nothing is sent, or the entry would be reported to all devices as deleted.
    let mut unreadable = None;
    let saved = data.merge_and_save(|current| {
        round.merge(current, &mut state).unwrap_or_else(|e| {
            unreadable = Some(e);
            current.clone()
        })
    });
    if let Some(e) = unreadable {
        return Err(Failure::of(&e));
    }
    let (merged, differs) = match saved {
        None => return Ok(()), // read-only meanwhile: nothing is written
        Some(result) => result.map_err(|e| Failure::new("files", e))?,
    };
    if differs {
        data::changed(app);
    }
    round
        .finish(&merged, &mut state, &vault)
        .map_err(|e| Failure::of(&e))?;
    state
        .save(&state_path)
        .map_err(|e| Failure::new("files", format!("{STATE_FILE}: {e}")))
}
