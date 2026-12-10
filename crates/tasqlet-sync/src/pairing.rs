//! Pairing another device by QR code (Tasqlet-Android T20, A29): the device that has the sync
//! shows a code with the storage access and the vault key, the new device reads it and is set up
//! without typing. Shared by the desktop (shows) and the phone (reads).
//!
//! The text is `tasqlet-pair:1:` followed by compact JSON. The prefix keeps other scanner apps from
//! taking it for a link. For S3 it carries endpoint, region, bucket, prefix, key ID and secret key;
//! for a folder nothing of the place, since the new device picks its own path to the same folder.
//! No device ID: the new device makes its own.
//!
//! The code is worth as much as the passphrase. [`Pairing::decode`] reads it strictly, because a
//! code can come from anywhere: a forged one could point to a storage of someone else. The app shows
//! the storage of a read code and lets the user confirm it before using it (A7).

use serde::{Deserialize, Serialize};

use crate::crypto::VaultKey;
use crate::providers::{Addressing, is_label};
use crate::setup::{Storage, decode_key, encode_key};

/// Start of every pairing text; the version follows.
pub const PREFIX: &str = "tasqlet-pair:";
const VERSION: u32 = 1;

/// What a pairing code carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pairing {
    /// The storage for S3; `None` for a folder, which the new device picks itself.
    pub storage: Option<Storage>,
    /// The S3 secret key, with an S3 storage.
    pub secret: Option<String>,
    pub key: VaultKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairingError {
    /// Not a Tasqlet pairing code at all.
    NotPairing,
    /// A pairing code of a newer version: update the app.
    Version(String),
    /// A pairing code that does not read right.
    Invalid(String),
    /// An S3 storage without its secret key, when making a code.
    NoSecret,
}

impl std::fmt::Display for PairingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotPairing => f.write_str("not a Tasqlet pairing code"),
            Self::Version(v) => write!(f, "pairing code of version {v}, this app reads {VERSION}"),
            Self::Invalid(why) => write!(f, "pairing code does not read right: {why}"),
            Self::NoSecret => f.write_str("the S3 secret key is missing"),
        }
    }
}

impl std::error::Error for PairingError {}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    key: String,
    place: Place,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Place {
    Folder,
    S3 {
        provider: String,
        endpoint: String,
        region: String,
        addressing: Addressing,
        bucket: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        prefix: String,
        access_key_id: String,
        secret: String,
    },
}

impl Pairing {
    /// The code for this device's storage. `secret` is the S3 secret key.
    pub fn of(
        storage: &Storage,
        secret: Option<&str>,
        key: &VaultKey,
    ) -> Result<Self, PairingError> {
        match storage {
            Storage::Folder { .. } => Ok(Self {
                storage: None,
                secret: None,
                key: key.clone(),
            }),
            Storage::S3 { .. } => {
                let secret = secret
                    .filter(|s| !s.is_empty())
                    .ok_or(PairingError::NoSecret)?;
                Ok(Self {
                    storage: Some(storage.clone()),
                    secret: Some(secret.to_owned()),
                    key: key.clone(),
                })
            }
        }
    }

    /// The text for the QR code.
    pub fn encode(&self) -> String {
        let place = match &self.storage {
            Some(Storage::S3 {
                provider,
                endpoint,
                region,
                addressing,
                bucket,
                prefix,
                access_key_id,
            }) => Place::S3 {
                provider: provider.clone(),
                endpoint: endpoint.clone(),
                region: region.clone(),
                addressing: *addressing,
                bucket: bucket.clone(),
                prefix: prefix.clone(),
                access_key_id: access_key_id.clone(),
                secret: self.secret.clone().unwrap_or_default(),
            },
            _ => Place::Folder,
        };
        let wire = Wire {
            key: encode_key(&self.key),
            place,
        };
        let json = serde_json::to_string(&wire).expect("pairing serialises");
        format!("{PREFIX}{VERSION}:{json}")
    }

    /// Read a scanned text. Every field is checked, see the module documentation.
    pub fn decode(text: &str) -> Result<Self, PairingError> {
        let rest = text
            .trim()
            .strip_prefix(PREFIX)
            .ok_or(PairingError::NotPairing)?;
        let (version, json) = rest.split_once(':').ok_or(PairingError::NotPairing)?;
        if version != VERSION.to_string() {
            return Err(PairingError::Version(version.chars().take(8).collect()));
        }
        let invalid = |why: &str| PairingError::Invalid(why.to_owned());
        let wire: Wire = serde_json::from_str(json).map_err(|e| invalid(&e.to_string()))?;
        let key = decode_key(&wire.key).ok_or_else(|| invalid("vault key"))?;
        let (storage, secret) = match wire.place {
            Place::Folder => (None, None),
            Place::S3 {
                provider,
                endpoint,
                region,
                addressing,
                bucket,
                prefix,
                access_key_id,
                secret,
            } => {
                if !is_https_host(&endpoint) {
                    return Err(invalid("endpoint"));
                }
                if !region.is_empty() && !is_label(&region) {
                    return Err(invalid("region"));
                }
                if !is_bucket(&bucket) {
                    return Err(invalid("bucket"));
                }
                if !is_plain(&provider, 64)
                    || !is_plain(&access_key_id, 256)
                    || !is_plain(&secret, 256)
                    || (!prefix.is_empty() && !is_prefix(&prefix))
                {
                    return Err(invalid("access"));
                }
                (
                    Some(Storage::S3 {
                        provider,
                        endpoint,
                        region,
                        addressing,
                        bucket,
                        prefix,
                        access_key_id,
                    }),
                    Some(secret),
                )
            }
        };
        Ok(Self {
            storage,
            secret,
            key,
        })
    }
}

/// `https://` and a host of DNS labels, nothing after it: the code cannot smuggle a path, a port or
/// credentials into the endpoint.
fn is_https_host(endpoint: &str) -> bool {
    endpoint.strip_prefix("https://").is_some_and(|host| {
        host.len() <= 253 && host.split('.').count() >= 2 && host.split('.').all(is_label)
    })
}

/// Bucket names as the providers allow them: 3 to 63 letters (Backblaze allows capitals), digits,
/// dots, dashes and underscores.
fn is_bucket(s: &str) -> bool {
    (3..=63).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
}

/// A folder inside the bucket: path segments without `..`.
fn is_prefix(s: &str) -> bool {
    s.len() <= 256
        && s.split('/')
            .filter(|p| !p.is_empty())
            .all(|p| p != ".." && p != ".")
        && s.chars().all(|c| !c.is_control())
}

/// Printable ASCII without spaces, not empty, at most `max` long.
fn is_plain(s: &str, max: usize) -> bool {
    (1..=max).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_graphic())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> VaultKey {
        VaultKey::from_bytes([7; 32])
    }

    fn s3() -> Storage {
        Storage::S3 {
            provider: "backblaze-b2".into(),
            endpoint: "https://s3.eu-central-003.backblazeb2.com".into(),
            region: "eu-central-003".into(),
            addressing: Addressing::Path,
            bucket: "tasqlet-sync".into(),
            prefix: String::new(),
            access_key_id: "003abcdef0123456789000001".into(),
        }
    }

    #[test]
    fn an_s3_code_reads_back_whole() {
        let p = Pairing::of(&s3(), Some("K003secret/with+chars"), &key()).unwrap();
        let text = p.encode();
        assert!(text.starts_with("tasqlet-pair:1:{"), "{text}");
        assert!(text.len() < 400, "{} characters", text.len());
        assert_eq!(Pairing::decode(&text).unwrap(), p);

        let p = Pairing::of(&storage_named("Tasqlet"), Some("secret"), &key()).unwrap();
        assert_eq!(
            Pairing::decode(&p.encode()).unwrap(),
            p,
            "capitals in the bucket"
        );
    }

    fn storage_named(bucket: &str) -> Storage {
        let mut storage = s3();
        if let Storage::S3 { bucket: b, .. } = &mut storage {
            *b = bucket.into();
        }
        storage
    }

    #[test]
    fn a_folder_code_carries_only_the_key() {
        let folder = Storage::Folder {
            path: "/home/someone/Sync/Tasqlet".into(),
        };
        let text = Pairing::of(&folder, None, &key()).unwrap().encode();
        assert!(!text.contains("home"), "{text}");
        let p = Pairing::decode(&text).unwrap();
        assert_eq!((p.storage, p.secret, p.key), (None, None, key()));
    }

    #[test]
    fn s3_without_secret_makes_no_code() {
        assert_eq!(
            Pairing::of(&s3(), None, &key()),
            Err(PairingError::NoSecret)
        );
        assert_eq!(
            Pairing::of(&s3(), Some(""), &key()),
            Err(PairingError::NoSecret)
        );
    }

    #[test]
    fn foreign_and_newer_codes_are_told_apart() {
        assert_eq!(
            Pairing::decode("https://example.com"),
            Err(PairingError::NotPairing)
        );
        assert!(matches!(
            Pairing::decode("tasqlet-pair:2:{}"),
            Err(PairingError::Version(v)) if v == "2"
        ));
    }

    /// A forged code must not point the phone anywhere but a plain https host.
    #[test]
    fn forged_fields_are_refused() {
        let good = Pairing::of(&s3(), Some("secret"), &key()).unwrap().encode();
        let forge = |from: &str, to: &str| {
            assert!(good.contains(from), "{from}");
            Pairing::decode(&good.replace(from, to))
        };
        for (from, to) in [
            ("https://s3.eu", "http://s3.eu"),
            ("backblazeb2.com\"", "backblazeb2.com/x\""),
            ("backblazeb2.com\"", "backblazeb2.com:8443\""),
            ("https://s3.eu", "https://user@s3.eu"),
            ("\"eu-central-003\"", "\"eu.central\""),
            ("tasqlet-sync", "Tasqlet Sync"),
            ("\"secret\"", "\"\""),
            ("\"secret\"", "\"sec ret\""),
            ("\"key\":\"0707", "\"key\":\"zz07"),
        ] {
            assert!(
                matches!(forge(from, to), Err(PairingError::Invalid(_))),
                "{from} -> {to}"
            );
        }
        assert!(matches!(
            Pairing::decode(&good.replace("{\"key\"", "{\"extra\":1,\"key\"")),
            Err(PairingError::Invalid(_))
        ));
    }
}
