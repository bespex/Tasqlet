//! Setup of the sync in the settings (Tasqlet-Android T19, A24 to A26): provider list, endpoint,
//! connection test, vault and keyring. The rules are in `tasqlet_sync::setup`; this is the bridge.
//!
//! `sync.json` in the config folder holds the storage without secrets. The S3 secret key and the
//! vault key live in the keyring (Secret Service, A5); the passphrase is not kept.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use keyring::Entry;
use serde_json::{Value, json};
use tasqlet_core::ResourceType;
use tasqlet_sync::providers::{self, ProviderList, Source};
use tasqlet_sync::setup::{self, PassphraseProblem, Setup, Storage};
use tasqlet_sync::{ProbeCause, ProbeStep, SyncError, TransportError};

const KEYRING_SERVICE: &str = "tasqlet";
pub(crate) const S3_SECRET: &str = "sync-s3-secret";
pub(crate) const VAULT_KEY: &str = "sync-vault-key";

/// The provider list last loaded, for resolving the endpoint the user picks from it.
static LIST: Mutex<Option<ProviderList>> = Mutex::new(None);

fn config_dir() -> Result<PathBuf, String> {
    tasqlet_core::jira::config_dir().ok_or_else(|| "no config folder".to_owned())
}

pub(crate) fn setup_path() -> Result<PathBuf, String> {
    Ok(config_dir()?.join(setup::SETUP_FILE))
}

/// The cache of the provider list: under the config folder when it is redirected (tests,
/// development), else `~/.cache/tasqlet`.
fn cache_dir() -> Result<PathBuf, String> {
    if std::env::var_os(tasqlet_core::jira::CONFIG_DIR_ENV).is_some() {
        return Ok(config_dir()?.join("cache"));
    }
    dirs::cache_dir()
        .map(|d| d.join("tasqlet"))
        .ok_or_else(|| "no cache folder".to_owned())
}

/// Blocking work (network, keyring over D-Bus, Argon2id) off the async workers, given up after a
/// while: a keyring call can hang while the secret service restarts.
async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    match tokio::time::timeout(
        Duration::from_secs(90),
        tauri::async_runtime::spawn_blocking(job),
    )
    .await
    {
        Ok(Ok(result)) => result,
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("timeout".to_owned()),
    }
}

/// The provider list for the assistant: fetched if possible, else cache or bundled copy.
#[tauri::command]
pub async fn sync_providers() -> Result<Value, String> {
    blocking(|| {
        let loaded = providers::load(&cache_dir()?, providers::fetch());
        for problem in &loaded.problems {
            eprintln!("tasqlet: provider list: {problem}");
        }
        let value = json!({
            "source": match loaded.source {
                Source::Fresh => "fresh",
                Source::Cache => "cache",
                Source::Bundled => "bundled",
            },
            "updated": loaded.list.updated,
            "providers": loaded.list.providers,
        });
        *LIST.lock().unwrap_or_else(|e| e.into_inner()) = Some(loaded.list);
        Ok(value)
    })
    .await
}

/// The endpoint of a provider for the chosen region and values, to show for confirmation (A7).
#[tauri::command]
pub fn sync_resolve(
    provider: String,
    region: Option<String>,
    values: HashMap<String, String>,
) -> Result<Value, String> {
    let list = LIST.lock().unwrap_or_else(|e| e.into_inner());
    let p = list
        .as_ref()
        .and_then(|l| l.providers.iter().find(|p| p.id == provider))
        .ok_or("unknown provider")?;
    let r = p
        .resolve(region.as_deref(), |k| values.get(k).cloned())
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "endpoint": r.endpoint,
        "region": r.signing_region,
        "addressing": r.addressing,
    }))
}

/// Open a link of the provider list (sign-up, documentation) in the browser.
#[tauri::command]
pub fn sync_open_link(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("only https links".into());
    }
    crate::open::launch_checked(ResourceType::Url, &url)
}

/// What the interface needs to tell a transport error apart (A24); the text is the detail.
pub(crate) fn kind(e: &TransportError) -> &'static str {
    match e {
        TransportError::InvalidKey(_) => "other",
        TransportError::Unreachable(_) => "unreachable",
        TransportError::Unauthorized(_) => "unauthorized",
        TransportError::Forbidden(_) => "forbidden",
        TransportError::NotFound(_) => "not_found",
        TransportError::ClockSkew(_) => "clock_skew",
        TransportError::Unavailable(_) => "unavailable",
        TransportError::Other(_) => "other",
    }
}

fn failure(step: &str, e: &TransportError) -> Value {
    json!({"ok": false, "step": step, "kind": kind(e), "detail": e.to_string()})
}

/// Run the connection test (A24) and look whether the storage holds a vault already.
#[tauri::command]
pub async fn sync_test(storage: Storage, secret: Option<String>) -> Result<Value, String> {
    blocking(move || {
        let t = match setup::transport(&storage, secret.as_deref()) {
            Ok(t) => t,
            Err(e) => return Ok(failure("connect", &e)),
        };
        if let Err(e) = tasqlet_sync::probe(&*t) {
            let step = match e.step {
                ProbeStep::Write => "write",
                ProbeStep::Read => "read",
                ProbeStep::List => "list",
                ProbeStep::Delete => "delete",
            };
            return Ok(match e.cause {
                ProbeCause::Transport(e) => failure(step, &e),
                ProbeCause::Inconsistent(detail) => {
                    json!({"ok": false, "step": step, "kind": "inconsistent", "detail": detail})
                }
            });
        }
        match setup::has_vault(&*t) {
            Ok(vault) => Ok(json!({"ok": true, "vault": vault})),
            Err(e) => Ok(failure("read", &e)),
        }
    })
    .await
}

/// A passphrase to suggest for a new vault.
#[tauri::command]
pub fn sync_suggest_passphrase() -> Result<String, String> {
    setup::suggest_passphrase(setup::SUGGESTED_WORDS).map_err(|e| e.to_string())
}

/// The keyring entry `name` of one setup. The device ID is part of the name, so that instances with
/// their own config folder (tests, two desktops on one machine) keep their secrets apart.
pub(crate) fn entry(name: &str, device: &str) -> Result<Entry, String> {
    Entry::new(KEYRING_SERVICE, &format!("{name}:{device}")).map_err(|e| format!("keyring: {e}"))
}

fn forget(name: &str, device: &str) -> Result<(), String> {
    match entry(name, device)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("keyring: {e}")),
    }
}

/// Create the vault (`create`) or open the existing one with its passphrase, put the secrets into
/// the keyring and write `sync.json`. Errors the interface tells apart come as codes:
/// `too_short`, `wrong_passphrase`, `vault_exists`, `no_vault`, `transport:<kind>:<detail>`.
#[tauri::command]
pub async fn sync_save(
    storage: Storage,
    secret: Option<String>,
    passphrase: String,
    create: bool,
) -> Result<Value, String> {
    let saved = blocking(move || {
        if create && setup::check_passphrase(&passphrase) == Err(PassphraseProblem::TooShort) {
            return Err("too_short".into());
        }
        let t = setup::transport(&storage, secret.as_deref())
            .map_err(|e| format!("transport:{}:{e}", kind(&e)))?;
        let key = setup::unlock(&*t, passphrase.trim(), create).map_err(|e| match e {
            SyncError::Crypto(_) => "wrong_passphrase".to_owned(),
            SyncError::NoVault => "no_vault".to_owned(),
            SyncError::Transport(e) => format!("transport:{}:{e}", kind(&e)),
            SyncError::Format(msg) if create && msg.contains("vault already") => {
                "vault_exists".to_owned()
            }
            other => other.to_string(),
        })?;
        let _rounds = crate::sync_run::exclusive();
        let path = setup_path()?;
        let previous = Setup::load(&path).map_err(|e| format!("sync.json: {e}"))?;
        let device = setup::new_device_id().map_err(|e| e.to_string())?;
        // Secrets first: a sync.json on disk means its secrets are in the keyring.
        entry(VAULT_KEY, &device)?
            .set_password(&setup::encode_key(&key))
            .map_err(|e| format!("keyring: {e}"))?;
        if let (Storage::S3 { .. }, Some(s)) = (&storage, &secret) {
            entry(S3_SECRET, &device)?
                .set_password(s)
                .map_err(|e| format!("keyring: {e}"))?;
        }
        let setup = Setup { device, storage };
        setup.save(&path).map_err(|e| format!("sync.json: {e}"))?;
        // A setup made again replaces the previous one; its secrets are no longer needed.
        if let Some(old) = previous.filter(|old| old.device != setup.device) {
            forget(VAULT_KEY, &old.device)?;
            forget(S3_SECRET, &old.device)?;
        }
        Ok(status_of(Some(&setup)))
    })
    .await;
    if saved.is_ok() {
        crate::sync_run::now();
    }
    saved
}

fn status_of(setup: Option<&Setup>) -> Value {
    match setup {
        None => Value::Null,
        Some(s) => json!({"device": s.device, "storage": s.storage}),
    }
}

/// The current setup, or `null`.
#[tauri::command]
pub fn sync_status() -> Result<Value, String> {
    let setup = Setup::load(&setup_path()?).map_err(|e| format!("sync.json: {e}"))?;
    Ok(status_of(setup.as_ref()))
}

/// End the sync on this device: setup, secrets and the sync state go; the data stay, and so does
/// the vault in the storage for the other devices.
#[tauri::command]
pub async fn sync_remove(app: tauri::AppHandle) -> Result<(), String> {
    let removed = blocking(|| {
        let _rounds = crate::sync_run::exclusive();
        let path = setup_path()?;
        let setup = Setup::load(&path).map_err(|e| format!("sync.json: {e}"))?;
        Setup::remove(&path).map_err(|e| format!("sync.json: {e}"))?;
        let state = crate::data::data_dir().join(tasqlet_core::sync::STATE_FILE);
        match std::fs::remove_file(&state) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("{}: {e}", state.display()));
            }
            _ => {}
        }
        match setup {
            Some(s) => {
                forget(VAULT_KEY, &s.device)?;
                forget(S3_SECRET, &s.device)
            }
            None => Ok(()),
        }
    })
    .await;
    crate::sync_run::reset(&app);
    removed
}
