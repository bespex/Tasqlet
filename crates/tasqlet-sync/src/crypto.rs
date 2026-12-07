//! End-to-end encryption (A5): XChaCha20-Poly1305 with a random nonce per object, the key derived
//! from a passphrase with Argon2id. The storage only ever sees ciphertext. Every object is bound
//! to its name through the associated data, so a packet cannot be moved to another device or
//! number, or replayed under another name.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};

const NONCE_LEN: usize = 24;

/// Argon2id cost. The default follows the OWASP recommendation (19 MiB, 2 passes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub passes: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self {
            memory_kib: 19 * 1024,
            passes: 2,
        }
    }
}

/// The key of one vault. Never written to a file or log (A5): on the desktop it belongs in the
/// keyring, on the phone in the Android Keystore, between them in the pairing QR code.
#[derive(Clone, PartialEq, Eq)]
pub struct VaultKey([u8; 32]);

impl std::fmt::Debug for VaultKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("VaultKey(..)")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CryptoError(pub String);

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CryptoError {}

impl VaultKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        self.0
    }

    pub fn derive(passphrase: &str, salt: &[u8], params: KdfParams) -> Result<Self, CryptoError> {
        let params = Params::new(params.memory_kib, params.passes, 1, Some(32))
            .map_err(|e| CryptoError(format!("key derivation: {e}")))?;
        let mut key = [0u8; 32];
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(passphrase.as_bytes(), salt, &mut key)
            .map_err(|e| CryptoError(format!("key derivation: {e}")))?;
        Ok(Self(key))
    }

    /// `nonce | ciphertext with tag`; `name` is authenticated, not stored.
    pub fn seal(&self, name: &str, plain: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let nonce: [u8; NONCE_LEN] = random()?;
        let ct = XChaCha20Poly1305::new((&self.0).into())
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: plain,
                    aad: name.as_bytes(),
                },
            )
            .map_err(|_| CryptoError("encryption failed".into()))?;
        Ok([nonce.as_slice(), &ct].concat())
    }

    pub fn open(&self, name: &str, sealed: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if sealed.len() < NONCE_LEN + 16 {
            return Err(CryptoError(format!("{name}: too short")));
        }
        let (nonce, ct) = sealed.split_at(NONCE_LEN);
        XChaCha20Poly1305::new((&self.0).into())
            .decrypt(
                XNonce::from_slice(nonce),
                Payload {
                    msg: ct,
                    aad: name.as_bytes(),
                },
            )
            .map_err(|_| CryptoError(format!("{name}: wrong key or changed data")))
    }
}

pub fn random<const N: usize>() -> Result<[u8; N], CryptoError> {
    let mut bytes = [0u8; N];
    getrandom::getrandom(&mut bytes).map_err(|e| CryptoError(format!("random: {e}")))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams {
        memory_kib: 64,
        passes: 1,
    };

    #[test]
    fn sealed_data_opens_only_with_key_and_name() {
        let key = VaultKey::derive("pass", b"saltsaltsaltsalt", FAST).unwrap();
        let sealed = key.seal("ops/a/1", b"hello").unwrap();
        assert_eq!(key.open("ops/a/1", &sealed).unwrap(), b"hello");
        assert!(
            key.open("ops/a/2", &sealed).is_err(),
            "moved to another name"
        );
        let other = VaultKey::derive("wrong", b"saltsaltsaltsalt", FAST).unwrap();
        assert!(other.open("ops/a/1", &sealed).is_err());
        let mut changed = sealed.clone();
        *changed.last_mut().unwrap() ^= 1;
        assert!(key.open("ops/a/1", &changed).is_err());
        assert_ne!(
            key.seal("ops/a/1", b"hello").unwrap(),
            sealed,
            "fresh nonce each time"
        );
    }
}
