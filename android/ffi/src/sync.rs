//! Setting up the sync on the phone (T27): provider list, endpoint, connection test, vault and the
//! pairing code of the desktop. Only a translation of `tasqlet_sync::{providers, probe, setup,
//! pairing}`; the rules are there (A24, A25, A27, A29).
//!
//! The secrets (S3 secret key, vault key) pass through here on their way to the Android Keystore and
//! are never written by this crate. `sync.json` holds the storage without them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tasqlet_core::sync::{Round, STATE_FILE, SyncState};
use tasqlet_sync::pairing::{Pairing, PairingError};
use tasqlet_sync::providers::{self, Addressing, Provider, ProviderList, Source};
use tasqlet_sync::setup::{self, PassphraseProblem, Setup, Storage};
use tasqlet_sync::{ProbeCause, ProbeStep, SyncError, Transport, TransportError, Vault};

use crate::{FfiError, Tasks};

// ---- storage -------------------------------------------------------------------------------

/// An S3 bucket as the setup stores it: the endpoint is the one the user confirmed (A25).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct S3Place {
    /// Id in the provider list, for display.
    pub provider: String,
    pub endpoint: String,
    pub region: String,
    /// The bucket goes into the host name (`bucket.host`) rather than the path.
    pub virtual_hosted: bool,
    pub bucket: String,
    pub prefix: String,
    pub access_key_id: String,
}

/// Where the vault lives.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum SyncStorage {
    /// A folder another app keeps in step (Syncthing and the like), as a `content://` tree.
    Folder {
        uri: String,
    },
    S3 {
        place: S3Place,
    },
}

impl From<SyncStorage> for Storage {
    fn from(s: SyncStorage) -> Self {
        match s {
            SyncStorage::Folder { uri } => Storage::Folder {
                path: PathBuf::from(uri),
            },
            SyncStorage::S3 { place } => Storage::S3 {
                provider: place.provider,
                endpoint: place.endpoint,
                region: place.region,
                addressing: if place.virtual_hosted {
                    Addressing::Virtual
                } else {
                    Addressing::Path
                },
                bucket: place.bucket,
                prefix: place.prefix,
                access_key_id: place.access_key_id,
            },
        }
    }
}

impl From<Storage> for SyncStorage {
    fn from(s: Storage) -> Self {
        match s {
            Storage::Folder { path } => SyncStorage::Folder {
                uri: path.to_string_lossy().into_owned(),
            },
            Storage::S3 {
                provider,
                endpoint,
                region,
                addressing,
                bucket,
                prefix,
                access_key_id,
            } => SyncStorage::S3 {
                place: S3Place {
                    provider,
                    endpoint,
                    region,
                    virtual_hosted: addressing == Addressing::Virtual,
                    bucket,
                    prefix,
                    access_key_id,
                },
            },
        }
    }
}

/// What a storage error means for the user (A24); the apps own the texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Problem {
    Unreachable,
    Unauthorized,
    Forbidden,
    NotFound,
    ClockSkew,
    Unavailable,
    /// The storage does not give back what was written.
    Inconsistent,
    Other,
}

fn problem(e: &TransportError) -> Problem {
    match e {
        TransportError::Unreachable(_) => Problem::Unreachable,
        TransportError::Unauthorized(_) => Problem::Unauthorized,
        TransportError::Forbidden(_) => Problem::Forbidden,
        TransportError::NotFound(_) => Problem::NotFound,
        TransportError::ClockSkew(_) => Problem::ClockSkew,
        TransportError::Unavailable(_) => Problem::Unavailable,
        TransportError::InvalidKey(_) | TransportError::Other(_) => Problem::Other,
    }
}

// ---- folder over the Storage Access Framework -------------------------------------------------

/// Why the folder app could not do it, sorted like [`TransportError`].
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FolderError {
    #[error("{detail}")]
    NotFound { detail: String },
    #[error("{detail}")]
    Forbidden { detail: String },
    #[error("{detail}")]
    Unavailable { detail: String },
    #[error("{detail}")]
    Other { detail: String },
}

impl From<uniffi::UnexpectedUniFFICallbackError> for FolderError {
    fn from(e: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Other {
            detail: e.reason.clone(),
        }
    }
}

/// A folder chosen by the user, written in Kotlin with `DocumentsContract` (A18). The same
/// contract as [`Transport`]: keys like `ops/<device>/3.enc`, whole objects or none.
#[uniffi::export(with_foreign)]
pub trait FolderAccess: Send + Sync {
    fn list(&self, prefix: String) -> Result<Vec<String>, FolderError>;
    fn get(&self, key: String) -> Result<Option<Vec<u8>>, FolderError>;
    fn put(&self, key: String, data: Vec<u8>) -> Result<(), FolderError>;
    fn delete(&self, key: String) -> Result<(), FolderError>;
}

struct Folder(Arc<dyn FolderAccess>);

fn transport_error(e: FolderError) -> TransportError {
    match e {
        FolderError::NotFound { detail } => TransportError::NotFound(detail),
        FolderError::Forbidden { detail } => TransportError::Forbidden(detail),
        FolderError::Unavailable { detail } => TransportError::Unavailable(detail),
        FolderError::Other { detail } => TransportError::Other(detail),
    }
}

impl Transport for Folder {
    fn list(&self, prefix: &str) -> Result<Vec<String>, TransportError> {
        self.0.list(prefix.to_owned()).map_err(transport_error)
    }
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, TransportError> {
        tasqlet_sync::Key::check(key)?;
        self.0.get(key.to_owned()).map_err(transport_error)
    }
    fn put(&self, key: &str, data: &[u8]) -> Result<(), TransportError> {
        tasqlet_sync::Key::check(key)?;
        self.0
            .put(key.to_owned(), data.to_vec())
            .map_err(transport_error)
    }
    fn delete(&self, key: &str) -> Result<(), TransportError> {
        tasqlet_sync::Key::check(key)?;
        self.0.delete(key.to_owned()).map_err(transport_error)
    }
}

/// The transport of a storage: a folder through `folder`, S3 with its `secret`.
fn transport(
    storage: &SyncStorage,
    secret: Option<&str>,
    folder: Option<Arc<dyn FolderAccess>>,
) -> Result<Box<dyn Transport>, TransportError> {
    match storage {
        SyncStorage::Folder { .. } => folder
            .map(|f| Box::new(Folder(f)) as Box<dyn Transport>)
            .ok_or_else(|| TransportError::NotFound("no folder chosen".into())),
        SyncStorage::S3 { .. } => setup::transport(&storage.clone().into(), secret),
    }
}

// ---- provider list -------------------------------------------------------------------------

/// The provider list last loaded, to resolve the endpoint the user picks from it.
static LIST: Mutex<Option<ProviderList>> = Mutex::new(None);

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SyncRegion {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SyncField {
    pub key: String,
    pub label: String,
    pub hint: Option<String>,
    /// The value goes to the Keystore, never into a file.
    pub secret: bool,
}

/// A provider in the user's language.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SyncProvider {
    pub id: String,
    pub name: String,
    /// Known regions; the user may enter another one if the provider has any (A27).
    pub regions: Vec<SyncRegion>,
    /// Values the endpoint needs besides the region (Cloudflare's account id): asked before the
    /// endpoint is shown for confirmation.
    pub place_fields: Vec<SyncField>,
    /// Bucket, key id, secret and anything else: asked after the endpoint is confirmed (A7).
    pub access_fields: Vec<SyncField>,
    pub signup: String,
    pub docs: Option<String>,
    pub steps: Vec<String>,
    pub pricing: String,
    pub notes: Option<String>,
    pub tested: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SyncProviders {
    pub providers: Vec<SyncProvider>,
    /// The list was fetched now; otherwise it is the copy of `updated`.
    pub fresh: bool,
    pub updated: String,
}

fn placeholders(template: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        out.push(after[..end].to_owned());
        rest = &after[end + 1..];
    }
    out
}

fn provider(p: &Provider, german: bool) -> SyncProvider {
    let pick = |t: &providers::Text| if german { t.de.clone() } else { t.en.clone() };
    let place = placeholders(&p.endpoint.template);
    let field = |f: &providers::Field| SyncField {
        key: f.key.clone(),
        label: pick(&f.label),
        hint: f.hint.as_ref().map(pick),
        secret: f.secret,
    };
    SyncProvider {
        id: p.id.clone(),
        name: p.name.clone(),
        regions: p
            .endpoint
            .regions
            .iter()
            .map(|r| SyncRegion {
                id: r.id.clone(),
                label: r.label.clone(),
            })
            .collect(),
        place_fields: p
            .fields
            .iter()
            .filter(|f| place.contains(&f.key))
            .map(field)
            .collect(),
        access_fields: p
            .fields
            .iter()
            .filter(|f| !place.contains(&f.key))
            .map(field)
            .collect(),
        signup: p.links.signup.clone(),
        docs: p.links.docs.clone(),
        steps: if german {
            p.steps.de.clone()
        } else {
            p.steps.en.clone()
        },
        pricing: pick(&p.pricing),
        notes: p.notes.as_ref().map(pick),
        tested: p.tested,
    }
}

/// The provider list: fetched if possible, else the cached or the bundled copy (A25). Blocking.
#[uniffi::export]
pub fn sync_providers(cache_dir: String, german: bool) -> SyncProviders {
    sync_providers_from(Path::new(&cache_dir), providers::fetch(), german)
}

fn sync_providers_from(
    cache_dir: &Path,
    fetched: Result<Vec<u8>, String>,
    german: bool,
) -> SyncProviders {
    let loaded = providers::load(cache_dir, fetched);
    let out = SyncProviders {
        providers: loaded
            .list
            .providers
            .iter()
            .map(|p| provider(p, german))
            .collect(),
        fresh: loaded.source == Source::Fresh,
        updated: loaded.list.updated.clone(),
    };
    *LIST.lock().unwrap_or_else(|e| e.into_inner()) = Some(loaded.list);
    out
}

/// The endpoint for the chosen region and values, to show for confirmation (A7).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Endpoint {
    pub endpoint: String,
    pub region: String,
    pub virtual_hosted: bool,
}

#[uniffi::export]
pub fn sync_resolve(
    provider: String,
    region: Option<String>,
    values: HashMap<String, String>,
) -> Result<Endpoint, FfiError> {
    let list = LIST.lock().unwrap_or_else(|e| e.into_inner());
    let p = list
        .as_ref()
        .and_then(|l| l.providers.iter().find(|p| p.id == provider))
        .ok_or_else(|| crate::refused("unknown provider"))?;
    let region = region.filter(|r| !r.trim().is_empty());
    let r = p
        .resolve(region.as_deref(), |k| values.get(k).cloned())
        .map_err(crate::refused)?;
    Ok(Endpoint {
        endpoint: r.endpoint,
        region: r.signing_region,
        virtual_hosted: r.addressing == Addressing::Virtual,
    })
}

// ---- connection test and vault ---------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TestStep {
    Connect,
    Write,
    Read,
    List,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum TestResult {
    /// Writing, reading, listing and deleting worked; `vault` says whether Tasqlet data are there.
    Works { vault: bool },
    Failed {
        step: TestStep,
        problem: Problem,
        detail: String,
    },
}

/// The connection test (A24), then whether the storage holds a vault. Blocking.
#[uniffi::export]
pub fn sync_test(
    storage: SyncStorage,
    secret: Option<String>,
    folder: Option<Arc<dyn FolderAccess>>,
) -> TestResult {
    let failed = |step, e: &TransportError| TestResult::Failed {
        step,
        problem: problem(e),
        detail: e.to_string(),
    };
    let t = match transport(&storage, secret.as_deref(), folder) {
        Ok(t) => t,
        Err(e) => return failed(TestStep::Connect, &e),
    };
    if let Err(e) = tasqlet_sync::probe(&*t) {
        let step = match e.step {
            ProbeStep::Write => TestStep::Write,
            ProbeStep::Read => TestStep::Read,
            ProbeStep::List => TestStep::List,
            ProbeStep::Delete => TestStep::Delete,
        };
        return match e.cause {
            ProbeCause::Transport(e) => failed(step, &e),
            ProbeCause::Inconsistent(detail) => TestResult::Failed {
                step,
                problem: Problem::Inconsistent,
                detail,
            },
        };
    }
    match setup::has_vault(&*t) {
        Ok(vault) => TestResult::Works { vault },
        Err(e) => failed(TestStep::Read, &e),
    }
}

/// Why the vault could not be made or opened.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum VaultError {
    /// A new passphrase needs at least 12 characters.
    #[error("passphrase too short")]
    TooShort,
    /// The passphrase or key does not open the Tasqlet data in the storage.
    #[error("wrong passphrase or key")]
    Wrong,
    /// Meanwhile someone made a vault there.
    #[error("there is a vault already")]
    Exists,
    /// There are no Tasqlet data in the storage (any more).
    #[error("no Tasqlet data in this storage")]
    Missing,
    #[error("{detail}")]
    Storage { problem: Problem, detail: String },
    #[error("{detail}")]
    Other { detail: String },
}

fn vault_error(e: SyncError, create: bool) -> VaultError {
    match e {
        SyncError::Crypto(_) => VaultError::Wrong,
        SyncError::NoVault => VaultError::Missing,
        SyncError::Transport(e) => VaultError::Storage {
            problem: problem(&e),
            detail: e.to_string(),
        },
        SyncError::Format(msg) if create && msg.contains("vault already") => VaultError::Exists,
        other => VaultError::Other {
            detail: other.to_string(),
        },
    }
}

fn opened(
    storage: &SyncStorage,
    secret: Option<&str>,
    folder: Option<Arc<dyn FolderAccess>>,
) -> Result<Box<dyn Transport>, VaultError> {
    transport(storage, secret, folder).map_err(|e| VaultError::Storage {
        problem: problem(&e),
        detail: e.to_string(),
    })
}

/// Create the vault with a new passphrase (`create`) or open the existing one, and return its key
/// as text for the Keystore. Blocking (Argon2id).
#[uniffi::export]
pub fn sync_unlock(
    storage: SyncStorage,
    secret: Option<String>,
    folder: Option<Arc<dyn FolderAccess>>,
    passphrase: String,
    create: bool,
) -> Result<String, VaultError> {
    if create && setup::check_passphrase(&passphrase) == Err(PassphraseProblem::TooShort) {
        return Err(VaultError::TooShort);
    }
    let t = opened(&storage, secret.as_deref(), folder)?;
    let key = setup::unlock(&*t, passphrase.trim(), create).map_err(|e| vault_error(e, create))?;
    Ok(setup::encode_key(&key))
}

/// Check that a key (from a pairing code) opens the vault in the storage. Blocking.
#[uniffi::export]
pub fn sync_check_key(
    storage: SyncStorage,
    secret: Option<String>,
    folder: Option<Arc<dyn FolderAccess>>,
    key: String,
) -> Result<(), VaultError> {
    let key = setup::decode_key(&key).ok_or(VaultError::Wrong)?;
    let t = opened(&storage, secret.as_deref(), folder)?;
    Vault::with_key(&*t, key)
        .map(|_| ())
        .map_err(|e| vault_error(e, false))
}

/// A passphrase to suggest for a new vault: six words of the EFF's short list.
#[uniffi::export]
pub fn sync_suggest_passphrase() -> Result<String, FfiError> {
    setup::suggest_passphrase(setup::SUGGESTED_WORDS).map_err(crate::refused)
}

/// A new random name of this device in the storage.
#[uniffi::export]
pub fn sync_new_device() -> Result<String, FfiError> {
    setup::new_device_id().map_err(crate::refused)
}

// ---- setup file ----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SyncSetup {
    pub device: String,
    pub storage: SyncStorage,
}

/// The setup in `dir/sync.json`, or none.
#[uniffi::export]
pub fn sync_load_setup(dir: String) -> Result<Option<SyncSetup>, FfiError> {
    let setup =
        Setup::load(&Path::new(&dir).join(setup::SETUP_FILE)).map_err(crate::storage_error)?;
    Ok(setup.map(|s| SyncSetup {
        device: s.device,
        storage: s.storage.into(),
    }))
}

/// Write `dir/sync.json`; it holds no secret.
#[uniffi::export]
pub fn sync_save_setup(dir: String, setup: SyncSetup) -> Result<(), FfiError> {
    Setup {
        device: setup.device,
        storage: setup.storage.into(),
    }
    .save(&Path::new(&dir).join(setup::SETUP_FILE))
    .map_err(crate::storage_error)
}

/// Remove `dir/sync.json` and the sync state beside the data in `data_dir`; the data stay.
#[uniffi::export]
pub fn sync_remove_setup(dir: String, data_dir: String) -> Result<(), FfiError> {
    Setup::remove(&Path::new(&dir).join(setup::SETUP_FILE)).map_err(crate::storage_error)?;
    match std::fs::remove_file(Path::new(&data_dir).join(tasqlet_core::sync::STATE_FILE)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(crate::storage_error(e)),
        _ => Ok(()),
    }
}

// ---- rounds ----------------------------------------------------------------------------------

/// Why a sync round failed (A28); the entries on the phone are unharmed.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum RoundError {
    #[error("{detail}")]
    Storage { problem: Problem, detail: String },
    /// The key does not open the data in the storage (any more).
    #[error("{detail}")]
    WrongKey { detail: String },
    #[error("{detail}")]
    NoVault { detail: String },
    /// The storage holds something this app cannot read.
    #[error("{detail}")]
    Unexpected { detail: String },
    /// The files on the phone cannot be read or written.
    #[error("{detail}")]
    Files { detail: String },
}

fn round_error(e: SyncError) -> RoundError {
    let detail = e.to_string();
    match e {
        SyncError::Transport(t) => RoundError::Storage {
            problem: problem(&t),
            detail,
        },
        SyncError::Crypto(_) => RoundError::WrongKey { detail },
        SyncError::NoVault => RoundError::NoVault { detail },
        SyncError::Format(_) | SyncError::Gap { .. } => RoundError::Unexpected { detail },
    }
}

fn files(e: impl std::fmt::Display) -> RoundError {
    RoundError::Files {
        detail: e.to_string(),
    }
}

#[uniffi::export]
impl Tasks {
    /// One sync round (A28), as the desktop runs it: send and fetch, merge, send the rest. Says
    /// whether the entries changed; then the undo history is gone, as after a change from
    /// outside. Blocking; the entries stay usable while the storage answers.
    pub fn sync(
        &self,
        setup: SyncSetup,
        secret: Option<String>,
        folder: Option<Arc<dyn FolderAccess>>,
        key: String,
    ) -> Result<bool, RoundError> {
        let _round = self.round.lock().unwrap_or_else(|e| e.into_inner());
        let key = setup::decode_key(&key).ok_or_else(|| RoundError::WrongKey {
            detail: "the stored key is damaged".into(),
        })?;
        let transport = transport(&setup.storage, secret.as_deref(), folder).map_err(|e| {
            RoundError::Storage {
                problem: problem(&e),
                detail: e.to_string(),
            }
        })?;
        let vault = Vault::with_key(&*transport, key).map_err(round_error)?;
        let state_path = self.storage.dir().join(STATE_FILE);
        // A state of another setup (other device ID) does not fit: join again (A17).
        let mut state = match SyncState::load(&state_path).map_err(files)? {
            Some(s) if s.device() == setup.device => s,
            _ => SyncState::new(&setup.device),
        };
        let store = self.lock().store().clone();
        let mut round = match Round::begin(&store, &mut state, &vault) {
            // Packets this device still needed are gone: join again (A17).
            Err(SyncError::Gap { .. }) => {
                state = SyncState::new(&setup.device);
                Round::begin(&store, &mut state, &vault)
            }
            other => other,
        }
        .map_err(round_error)?;

        // The store is written before the sync state, so the state never runs ahead of it.
        let (merged, changed) = {
            let mut session = self.lock();
            let merged = round
                .merge(session.store(), &mut state)
                .map_err(round_error)?;
            let changed = merged != *session.store();
            if changed {
                self.storage.save(&merged).map_err(files)?;
                session.replace(merged.clone());
            }
            (merged, changed)
        };
        round
            .finish(&merged, &mut state, &vault)
            .map_err(round_error)?;
        state.save(&state_path).map_err(files)?;
        Ok(changed)
    }
}

// ---- pairing -------------------------------------------------------------------------------

/// What the desktop's code carries (A29). For a folder only the key: the phone picks the folder.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairingCode {
    pub place: Option<S3Place>,
    pub secret: Option<String>,
    /// The vault key as text, for the Keystore.
    pub key: String,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PairingProblem {
    /// Not a Tasqlet pairing code.
    #[error("not a Tasqlet pairing code")]
    NotPairing,
    /// A code of a newer Tasqlet: update the app.
    #[error("pairing code of version {version}")]
    Newer { version: String },
    #[error("{detail}")]
    Invalid { detail: String },
}

/// Read a scanned text strictly; the app shows the storage for confirmation before using it.
#[uniffi::export]
pub fn sync_read_pairing(text: String) -> Result<PairingCode, PairingProblem> {
    let p = Pairing::decode(&text).map_err(|e| match e {
        PairingError::NotPairing => PairingProblem::NotPairing,
        PairingError::Version(version) => PairingProblem::Newer { version },
        other => PairingProblem::Invalid {
            detail: other.to_string(),
        },
    })?;
    let place = match p.storage.map(SyncStorage::from) {
        Some(SyncStorage::S3 { place }) => Some(place),
        _ => None,
    };
    Ok(PairingCode {
        place,
        secret: p.secret,
        key: setup::encode_key(&p.key),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use tasqlet_sync::VaultKey;

    /// A folder in memory, as the Kotlin side would be.
    #[derive(Default)]
    struct Memory(Mutex<BTreeMap<String, Vec<u8>>>);

    impl FolderAccess for Memory {
        fn list(&self, prefix: String) -> Result<Vec<String>, FolderError> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .keys()
                .filter(|k| k.starts_with(&prefix))
                .cloned()
                .collect())
        }
        fn get(&self, key: String) -> Result<Option<Vec<u8>>, FolderError> {
            Ok(self.0.lock().unwrap().get(&key).cloned())
        }
        fn put(&self, key: String, data: Vec<u8>) -> Result<(), FolderError> {
            self.0.lock().unwrap().insert(key, data);
            Ok(())
        }
        fn delete(&self, key: String) -> Result<(), FolderError> {
            self.0.lock().unwrap().remove(&key);
            Ok(())
        }
    }

    struct Refusing;

    impl FolderAccess for Refusing {
        fn list(&self, _: String) -> Result<Vec<String>, FolderError> {
            Ok(Vec::new())
        }
        fn get(&self, _: String) -> Result<Option<Vec<u8>>, FolderError> {
            Ok(None)
        }
        fn put(&self, _: String, _: Vec<u8>) -> Result<(), FolderError> {
            Err(FolderError::Forbidden {
                detail: "read only".into(),
            })
        }
        fn delete(&self, _: String) -> Result<(), FolderError> {
            Ok(())
        }
    }

    fn folder() -> SyncStorage {
        SyncStorage::Folder {
            uri: "content://tree/sync".into(),
        }
    }

    #[test]
    fn a_folder_is_tested_then_gets_a_vault_that_the_key_opens() {
        let mem: Arc<dyn FolderAccess> = Arc::new(Memory::default());
        assert_eq!(
            sync_test(folder(), None, Some(mem.clone())),
            TestResult::Works { vault: false }
        );
        assert!(matches!(
            sync_unlock(folder(), None, Some(mem.clone()), "short".into(), true),
            Err(VaultError::TooShort)
        ));
        let key = sync_unlock(
            folder(),
            None,
            Some(mem.clone()),
            "correct horse battery".into(),
            true,
        )
        .unwrap();
        assert_eq!(
            sync_test(folder(), None, Some(mem.clone())),
            TestResult::Works { vault: true }
        );
        sync_check_key(folder(), None, Some(mem.clone()), key.clone()).unwrap();
        let other = setup::encode_key(&VaultKey::from_bytes([7; 32]));
        assert!(matches!(
            sync_check_key(folder(), None, Some(mem.clone()), other),
            Err(VaultError::Wrong)
        ));
        // Joining: the passphrase opens the vault and gives the same key.
        let again = sync_unlock(
            folder(),
            None,
            Some(mem.clone()),
            " correct horse battery ".into(),
            false,
        )
        .unwrap();
        assert_eq!(again, key);
        assert!(matches!(
            sync_unlock(
                folder(),
                None,
                Some(mem.clone()),
                "wrong one!!!!!".into(),
                false
            ),
            Err(VaultError::Wrong)
        ));
        assert!(matches!(
            sync_unlock(folder(), None, Some(mem), "another passphrase".into(), true),
            Err(VaultError::Exists)
        ));
    }

    #[test]
    fn two_phones_join_and_exchange_their_entries() {
        use crate::{CaptureTarget, ListKind};

        let mem: Arc<dyn FolderAccess> = Arc::new(Memory::default());
        let key = sync_unlock(
            folder(),
            None,
            Some(mem.clone()),
            "correct horse battery".into(),
            true,
        )
        .unwrap();
        let device = |name: &str| {
            let dir = tempfile::tempdir().unwrap();
            let tasks = Tasks::open(dir.path().display().to_string()).unwrap();
            let setup = SyncSetup {
                device: name.into(),
                storage: folder(),
            };
            (dir, tasks, setup)
        };
        let (_a, desk, desk_setup) = device("desk");
        let (_b, phone, phone_setup) = device("phone");
        let sync = |t: &Tasks, s: &SyncSetup| {
            t.sync(s.clone(), None, Some(mem.clone()), key.clone())
                .unwrap()
        };
        let titles = |t: &Tasks| {
            let mut v: Vec<_> = t.overview().entries.into_iter().map(|e| e.title).collect();
            v.sort();
            v
        };

        desk.capture("from the desk".into(), CaptureTarget::Idea)
            .unwrap();
        sync(&desk, &desk_setup);
        let own = phone
            .capture("from the phone".into(), CaptureTarget::Idea)
            .unwrap()
            .id;

        assert!(sync(&phone, &phone_setup));
        assert_eq!(titles(&phone), ["from the desk", "from the phone"]);
        assert!(!phone.overview().can_undo);
        assert!(sync(&desk, &desk_setup));
        assert_eq!(titles(&desk), titles(&phone));

        // Without news the round changes nothing and keeps the undo history.
        phone.send_to(own, ListKind::Focus).unwrap();
        assert!(!sync(&phone, &phone_setup));
        assert!(phone.overview().can_undo);
        assert!(sync(&desk, &desk_setup));
        assert!(
            desk.overview()
                .entries
                .iter()
                .any(|e| e.title == "from the phone" && e.list == ListKind::Focus)
        );

        let other = setup::encode_key(&VaultKey::from_bytes([7; 32]));
        assert!(matches!(
            phone.sync(phone_setup, None, Some(mem.clone()), other),
            Err(RoundError::WrongKey { .. })
        ));
    }

    #[test]
    fn a_failing_folder_says_where_and_why() {
        assert_eq!(
            sync_test(folder(), None, Some(Arc::new(Refusing))),
            TestResult::Failed {
                step: TestStep::Write,
                problem: Problem::Forbidden,
                detail: "access denied: read only".into(),
            }
        );
        assert!(matches!(
            sync_test(folder(), None, None),
            TestResult::Failed {
                step: TestStep::Connect,
                problem: Problem::NotFound,
                ..
            }
        ));
        let mem: Arc<dyn FolderAccess> = Arc::new(Memory::default());
        assert!(matches!(
            sync_check_key(folder(), None, Some(mem), "00".repeat(32)),
            Err(VaultError::Missing)
        ));
    }

    #[test]
    fn the_providers_split_place_and_access_fields_and_resolve() {
        let dir = tempfile::tempdir().unwrap();
        let list = sync_providers_from(dir.path(), Err("offline".into()), true);
        assert!(!list.fresh);
        let r2 = list
            .providers
            .iter()
            .find(|p| p.id == "cloudflare-r2")
            .unwrap();
        let keys = |f: &[SyncField]| f.iter().map(|f| f.key.clone()).collect::<Vec<_>>();
        assert_eq!(keys(&r2.place_fields), ["account_id"]);
        assert_eq!(
            keys(&r2.access_fields),
            ["bucket", "access_key_id", "secret_access_key"]
        );
        assert!(r2.access_fields[2].secret);
        let b2 = list
            .providers
            .iter()
            .find(|p| p.id == "backblaze-b2")
            .unwrap();
        assert!(b2.place_fields.is_empty() && !b2.regions.is_empty());
        let e = sync_resolve(
            "backblaze-b2".into(),
            Some("eu-central-003".into()),
            HashMap::new(),
        )
        .unwrap();
        assert_eq!(e.endpoint, "https://s3.eu-central-003.backblazeb2.com");
        assert_eq!(e.region, "eu-central-003");
        assert!(
            sync_resolve(
                "backblaze-b2".into(),
                Some("evil.com/x".into()),
                HashMap::new()
            )
            .is_err()
        );
        assert!(sync_resolve("nope".into(), None, HashMap::new()).is_err());
    }

    #[test]
    fn a_pairing_code_reads_back_and_others_are_refused() {
        let storage: Storage = SyncStorage::S3 {
            place: S3Place {
                provider: "backblaze-b2".into(),
                endpoint: "https://s3.eu-central-003.backblazeb2.com".into(),
                region: "eu-central-003".into(),
                virtual_hosted: false,
                bucket: "my-tasks".into(),
                prefix: String::new(),
                access_key_id: "0031abc".into(),
            },
        }
        .into();
        let key = VaultKey::from_bytes([3; 32]);
        let text = Pairing::of(&storage, Some("s3cr3t"), &key)
            .unwrap()
            .encode();
        let code = sync_read_pairing(text).unwrap();
        assert_eq!(code.place.as_ref().unwrap().bucket, "my-tasks");
        assert_eq!(code.secret.as_deref(), Some("s3cr3t"));
        assert_eq!(code.key, setup::encode_key(&key));

        let folder_text = Pairing::of(
            &Storage::Folder {
                path: "/home/a/sync".into(),
            },
            None,
            &key,
        )
        .unwrap()
        .encode();
        let code = sync_read_pairing(folder_text).unwrap();
        assert_eq!((code.place, code.secret), (None, None));

        assert!(matches!(
            sync_read_pairing("https://example.org".into()),
            Err(PairingProblem::NotPairing)
        ));
        assert!(matches!(
            sync_read_pairing("tasqlet-pair:9:{}".into()),
            Err(PairingProblem::Newer { .. })
        ));
        assert!(matches!(
            sync_read_pairing("tasqlet-pair:1:{\"key\":\"x\"}".into()),
            Err(PairingProblem::Invalid { .. })
        ));
    }

    #[test]
    fn the_setup_file_holds_the_storage_and_goes_away() {
        let dir = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let d = dir.path().display().to_string();
        assert_eq!(sync_load_setup(d.clone()).unwrap(), None);
        let setup = SyncSetup {
            device: sync_new_device().unwrap(),
            storage: folder(),
        };
        sync_save_setup(d.clone(), setup.clone()).unwrap();
        assert_eq!(sync_load_setup(d.clone()).unwrap(), Some(setup));
        std::fs::write(data.path().join(tasqlet_core::sync::STATE_FILE), "{}").unwrap();
        sync_remove_setup(d.clone(), data.path().display().to_string()).unwrap();
        assert_eq!(sync_load_setup(d).unwrap(), None);
        assert!(!data.path().join(tasqlet_core::sync::STATE_FILE).exists());
    }
}
