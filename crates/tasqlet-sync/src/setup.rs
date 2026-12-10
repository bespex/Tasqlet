//! The setup of a sync on one device (Tasqlet-Android `docs/KONZEPT.md` 4.3, T19): which storage,
//! which device this is, and the vault it opens. Shared by the desktop and the phone.
//!
//! [`Setup`] holds no secret and goes to `sync.json` in the config folder. The secrets — the S3
//! secret key and the vault key — belong in the keyring or the Android Keystore (A5); the app keeps
//! them there and hands them to [`transport`] and [`crate::Vault::with_key`]. The passphrase itself
//! is not kept: the vault key derived from it is enough to sync and to pair another device.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::crypto::{CryptoError, KdfParams, VaultKey, random};
use crate::folder::FolderTransport;
use crate::providers::Addressing;
use crate::{SyncError, Transport, TransportError, Vault};

/// File name in the config folder.
pub const SETUP_FILE: &str = "sync.json";

/// Words of a suggested passphrase: about 62 bits from a list of 1296 words.
pub const SUGGESTED_WORDS: usize = 6;

/// Shortest passphrase accepted for a new vault, in characters.
pub const MIN_PASSPHRASE_CHARS: usize = 12;

/// Where the vault lives. The endpoint of S3 is the one the user confirmed (A25), not derived again
/// from the provider list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Storage {
    /// A folder another program keeps in sync (Syncthing, a Nextcloud client, a network share).
    Folder { path: PathBuf },
    S3 {
        /// Id in the provider list, for display.
        provider: String,
        endpoint: String,
        region: String,
        addressing: Addressing,
        bucket: String,
        /// Folder inside the bucket, empty for the root.
        #[serde(default)]
        prefix: String,
        access_key_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// This device's name in the storage (`ops/<device>/…`), random, from [`new_device_id`].
    pub device: String,
    pub storage: Storage,
}

impl Setup {
    /// Read the file; `None` if there is none (no sync set up).
    pub fn load(path: &Path) -> io::Result<Option<Self>> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Write the file: beside the target, then renamed.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let dir = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;
        let mut bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        bytes.push(b'\n');
        let temp = dir.join(format!(".{SETUP_FILE}.tmp-{}", std::process::id()));
        std::fs::write(&temp, &bytes)?;
        std::fs::rename(&temp, path).inspect_err(|_| {
            let _ = std::fs::remove_file(&temp);
        })
    }

    /// Remove the file; a missing one is no error.
    pub fn remove(path: &Path) -> io::Result<()> {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// A new random device name: 12 hex digits, valid in object names (see [`crate::Key`]).
pub fn new_device_id() -> Result<String, CryptoError> {
    Ok(random::<6>()?.iter().map(|b| format!("{b:02x}")).collect())
}

const WORDS: &str = include_str!("../words/eff-short-1.txt");

/// A random passphrase of `words` words from the short list of the EFF, separated by `-`.
pub fn suggest_passphrase(words: usize) -> Result<String, CryptoError> {
    let list: Vec<&str> = WORDS.lines().collect();
    let n = u16::try_from(list.len()).expect("the word list is short");
    // Rejection sampling: only values below the largest multiple of n, so every word is equally likely.
    let limit = u16::MAX - u16::MAX % n;
    let mut out = Vec::with_capacity(words);
    while out.len() < words {
        let v = u16::from_le_bytes(random::<2>()?);
        if v < limit {
            out.push(list[usize::from(v % n)]);
        }
    }
    Ok(out.join("-"))
}

/// Why a passphrase is not accepted for a new vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassphraseProblem {
    TooShort,
}

/// Check a passphrase for a new vault (an existing vault takes what it was made with).
pub fn check_passphrase(passphrase: &str) -> Result<(), PassphraseProblem> {
    if passphrase.trim().chars().count() < MIN_PASSPHRASE_CHARS {
        return Err(PassphraseProblem::TooShort);
    }
    Ok(())
}

/// The transport of a storage. `secret` is the S3 secret key; a folder needs none and must exist,
/// so a typo is not taken for a new empty storage.
pub fn transport(
    storage: &Storage,
    secret: Option<&str>,
) -> Result<Box<dyn Transport>, TransportError> {
    match storage {
        Storage::Folder { path } => {
            if !path.is_dir() {
                return Err(TransportError::NotFound(path.display().to_string()));
            }
            Ok(Box::new(FolderTransport::open(path)?))
        }
        #[cfg(feature = "s3")]
        Storage::S3 {
            endpoint,
            region,
            addressing,
            bucket,
            prefix,
            access_key_id,
            ..
        } => Ok(Box::new(crate::s3::S3Transport::new(
            crate::s3::S3Config {
                endpoint: endpoint.clone(),
                region: region.clone(),
                bucket: bucket.clone(),
                prefix: prefix.clone(),
                addressing: *addressing,
                access_key_id: access_key_id.clone(),
                secret_access_key: secret.unwrap_or_default().to_owned(),
            },
        )?)),
        #[cfg(not(feature = "s3"))]
        Storage::S3 { .. } => {
            let _ = secret;
            Err(TransportError::Other("S3 is not built in".into()))
        }
    }
}

/// Whether the storage holds a vault already: then the setup asks for its passphrase, otherwise it
/// creates one.
pub fn has_vault(t: &dyn Transport) -> Result<bool, TransportError> {
    Vault::exists(t)
}

/// Create a vault with a new passphrase, or open the existing one, and return its key for the
/// keyring. A wrong passphrase for an existing vault is [`SyncError::Crypto`].
pub fn unlock(t: &dyn Transport, passphrase: &str, create: bool) -> Result<VaultKey, SyncError> {
    let vault = if create {
        Vault::create(t, passphrase, KdfParams::default())?
    } else {
        Vault::open(t, passphrase)?
    };
    Ok(vault.key().clone())
}

/// The vault key as text for a keyring entry, and back.
pub fn encode_key(key: &VaultKey) -> String {
    key.to_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn decode_key(text: &str) -> Option<VaultKey> {
    let text = text.trim();
    if text.len() != 64 {
        return None;
    }
    let mut bytes = [0u8; 32];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(VaultKey::from_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Key;

    #[test]
    fn the_setup_file_holds_no_secret_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cfg").join(SETUP_FILE);
        assert_eq!(Setup::load(&path).unwrap(), None);
        let setup = Setup {
            device: new_device_id().unwrap(),
            storage: Storage::S3 {
                provider: "backblaze-b2".into(),
                endpoint: "https://s3.eu-central-003.backblazeb2.com".into(),
                region: "eu-central-003".into(),
                addressing: Addressing::Path,
                bucket: "b".into(),
                prefix: String::new(),
                access_key_id: "id".into(),
            },
        };
        setup.save(&path).unwrap();
        assert_eq!(Setup::load(&path).unwrap(), Some(setup));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"kind\": \"s3\""), "{text}");
        assert!(!text.contains("secret"), "{text}");
        Setup::remove(&path).unwrap();
        Setup::remove(&path).unwrap();
        assert_eq!(Setup::load(&path).unwrap(), None);
        std::fs::write(&path, "{ half").unwrap();
        assert!(Setup::load(&path).is_err());
    }

    #[test]
    fn device_ids_are_object_names() {
        let a = new_device_id().unwrap();
        assert_eq!(a.len(), 12);
        assert_eq!(Key::check(&format!("ops/{a}/1.enc")), Ok(()));
        assert_ne!(a, new_device_id().unwrap());
    }

    #[test]
    fn suggested_passphrases_are_long_enough_and_differ() {
        assert_eq!(WORDS.lines().count(), 1296);
        let p = suggest_passphrase(SUGGESTED_WORDS).unwrap();
        // "yo-yo" has a dash of its own, so a passphrase may split into more parts.
        assert!(p.split('-').count() >= SUGGESTED_WORDS, "{p}");
        assert_eq!(check_passphrase(&p), Ok(()));
        assert_ne!(p, suggest_passphrase(SUGGESTED_WORDS).unwrap());
        assert_eq!(
            check_passphrase("short words"),
            Err(PassphraseProblem::TooShort)
        );
    }

    #[test]
    fn a_folder_must_exist() {
        let dir = tempfile::tempdir().unwrap();
        let missing = Storage::Folder {
            path: dir.path().join("typo"),
        };
        assert!(matches!(
            transport(&missing, None).err(),
            Some(TransportError::NotFound(_))
        ));
        assert!(!dir.path().join("typo").exists());
        let folder = Storage::Folder {
            path: dir.path().to_owned(),
        };
        assert_eq!(crate::probe(&*transport(&folder, None).unwrap()), Ok(()));
    }

    #[test]
    fn create_then_join_with_the_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::Folder {
            path: dir.path().to_owned(),
        };
        let t = transport(&storage, None).unwrap();
        assert!(!has_vault(&*t).unwrap());
        let key = unlock(&*t, "correct horse battery", true).unwrap();
        assert!(has_vault(&*t).unwrap());
        assert!(
            unlock(&*t, "correct horse battery", true).is_err(),
            "only one vault"
        );
        assert!(matches!(
            unlock(&*t, "wrong horse battery", false),
            Err(SyncError::Crypto(_))
        ));
        let joined = unlock(&*t, "correct horse battery", false).unwrap();
        assert!(joined == key);
        let restored = decode_key(&encode_key(&key)).unwrap();
        assert!(Vault::with_key(&*t, restored).is_ok());
        assert!(decode_key("zz").is_none());
    }
}
