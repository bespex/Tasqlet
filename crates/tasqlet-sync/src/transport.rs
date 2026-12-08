use std::fmt;

/// Error of a storage transport, sorted by what the user can do about it, so that setup and status
/// can show an understandable message (the apps own the texts). The text is the detail for logs and
/// a "details" line; foreign transports (Kotlin over UniFFI, HTTP providers) pick the closest kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    /// The key is not a valid object name (see [`Key`]); a bug, not a user error.
    InvalidKey(String),
    /// The storage could not be reached: no network, name not resolved, connection refused, timeout,
    /// TLS failure.
    Unreachable(String),
    /// The storage rejected the credentials: unknown key ID or wrong secret. At providers whose keys
    /// belong to one region (Backblaze B2) also the wrong region.
    Unauthorized(String),
    /// The credentials are valid, but not for this action or place: a key limited to another bucket
    /// or without the right to delete, a folder without write permission.
    Forbidden(String),
    /// The bucket or folder does not exist.
    NotFound(String),
    /// The storage refused the request because the clock of this device is off.
    ClockSkew(String),
    /// The storage is there but cannot serve now: server error, throttling, quota, disk full.
    Unavailable(String),
    /// Anything else the transport reports.
    Other(String),
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey(key) => write!(f, "invalid key: {key:?}"),
            Self::Unreachable(msg) => write!(f, "storage unreachable: {msg}"),
            Self::Unauthorized(msg) => write!(f, "credentials rejected: {msg}"),
            Self::Forbidden(msg) => write!(f, "access denied: {msg}"),
            Self::NotFound(msg) => write!(f, "bucket or folder not found: {msg}"),
            Self::ClockSkew(msg) => write!(f, "device clock is off: {msg}"),
            Self::Unavailable(msg) => write!(f, "storage unavailable: {msg}"),
            Self::Other(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for TransportError {}

/// A storage the sync core writes its objects to (A6).
///
/// Keys are relative names with `/` as separator, such as `ops/<device>/12.enc` (see [`Key`]).
/// The contract, checked by [`crate::conformance::check`]:
///
/// - `list(prefix)` returns every stored key that starts with `prefix`, in any order; an empty
///   prefix lists all. Unfinished writes are never listed.
/// - `get` returns `None` for a missing key.
/// - `put` stores the whole object or nothing: a reader never sees half an object. Writing an
///   existing key replaces it (the core never does that for packets, but `meta` may need it).
/// - `delete` of a missing key is no error.
pub trait Transport: Send + Sync {
    fn list(&self, prefix: &str) -> Result<Vec<String>, TransportError>;
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, TransportError>;
    fn put(&self, key: &str, data: &[u8]) -> Result<(), TransportError>;
    fn delete(&self, key: &str) -> Result<(), TransportError>;
}

/// Rules for object names, shared by all transports so that every storage accepts the same keys:
/// segments of ASCII letters, digits, `-`, `_` and `.`, separated by single `/`; no empty segment,
/// no segment starting with `.` (hidden files, `.` and `..`), at most 512 bytes.
pub struct Key;

impl Key {
    pub const MAX_LEN: usize = 512;

    pub fn check(key: &str) -> Result<(), TransportError> {
        let bad = || TransportError::InvalidKey(key.to_owned());
        if key.is_empty() || key.len() > Self::MAX_LEN {
            return Err(bad());
        }
        for segment in key.split('/') {
            let valid = !segment.is_empty()
                && !segment.starts_with('.')
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
            if !valid {
                return Err(bad());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_names_of_the_layout() {
        for key in [
            "meta.enc",
            "ops/dev-1/12.enc",
            "snapshots/dev_1-0001.enc",
            "a",
        ] {
            assert_eq!(Key::check(key), Ok(()), "{key}");
        }
    }

    #[test]
    fn rejects_paths_that_could_escape_or_hide() {
        let long = "a".repeat(Key::MAX_LEN + 1);
        for key in [
            "", "/ops/1", "ops/", "ops//1", "../x", "ops/../x", "./x", ".tmp", "ops/.1", "a b",
            "a\\b", "ä", &long,
        ] {
            assert!(Key::check(key).is_err(), "{key:?}");
        }
    }
}
