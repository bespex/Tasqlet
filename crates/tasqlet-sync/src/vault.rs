//! The objects of one sync in a storage (A3, `docs/KONZEPT.md` 2.1 of `Tasqlet-Android`):
//!
//! ```text
//! tasqlet/meta.json                 format, key derivation, salt, key check (no secret)
//! tasqlet/ops/<device>/<n>.enc      batches of a device, numbered from 1, never rewritten
//! tasqlet/snapshots/<device>/<n>.enc  all data of a device after its packet n
//! tasqlet/acks/<device>.enc         which packets of each device it has merged
//! ```
//!
//! Every device writes only its own names, so no storage needs locks. A device joining later
//! starts from the newest snapshot of each device and then reads the packets after it. A device
//! deletes its own packets once it has a snapshot after them and every other known device has
//! acknowledged them.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::crypto::{CryptoError, KdfParams, VaultKey, random};
use crate::doc::Doc;
use crate::merge::Batch;
use crate::state::{Change, SyncState};
use crate::{Transport, TransportError};

pub const FORMAT: u32 = 1;
const ROOT: &str = "tasqlet";
const CHECK_NAME: &str = "tasqlet/meta.json#check";
const CHECK_TEXT: &[u8] = b"tasqlet vault key check";

#[derive(Debug)]
pub enum SyncError {
    Transport(TransportError),
    Crypto(CryptoError),
    /// An object that opened fine but does not have the expected shape.
    Format(String),
    /// There is no vault in this storage yet.
    NoVault,
    /// Packets this device still needs are gone; it has to join again (A17).
    Gap {
        device: String,
        needed: u64,
        first: u64,
    },
}

impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Transport(e) => e.fmt(f),
            Self::Crypto(e) => e.fmt(f),
            Self::Format(msg) => write!(f, "unexpected data: {msg}"),
            Self::NoVault => f.write_str("no sync data in this storage"),
            Self::Gap {
                device,
                needed,
                first,
            } => {
                write!(
                    f,
                    "packet {needed} of {device} is gone (first left: {first}); join again"
                )
            }
        }
    }
}

impl std::error::Error for SyncError {}

impl From<TransportError> for SyncError {
    fn from(e: TransportError) -> Self {
        Self::Transport(e)
    }
}

impl From<CryptoError> for SyncError {
    fn from(e: CryptoError) -> Self {
        Self::Crypto(e)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Meta {
    format: u32,
    kdf: KdfParams,
    salt: String,
    check: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SnapshotFile {
    /// Last packet of each device the snapshot contains, the author's own included.
    covers: BTreeMap<String, u64>,
    batch: Batch,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct AckFile {
    read: BTreeMap<String, u64>,
}

/// What [`Vault::pull`] found: batches to merge, in this order.
pub struct Pulled {
    pub batches: Vec<Batch>,
}

pub struct Vault<'t> {
    transport: &'t dyn Transport,
    key: VaultKey,
}

impl<'t> Vault<'t> {
    /// Create a vault in an empty storage, protected by `passphrase`. Fails if there is one.
    pub fn create(
        transport: &'t dyn Transport,
        passphrase: &str,
        kdf: KdfParams,
    ) -> Result<Self, SyncError> {
        if transport.get(&meta_name())?.is_some() {
            return Err(SyncError::Format("there is a vault already".into()));
        }
        let salt: [u8; 16] = random()?;
        let key = VaultKey::derive(passphrase, &salt, kdf)?;
        let meta = Meta {
            format: FORMAT,
            kdf,
            salt: hex(&salt),
            check: hex(&key.seal(CHECK_NAME, CHECK_TEXT)?),
        };
        let json =
            serde_json::to_vec_pretty(&meta).map_err(|e| SyncError::Format(e.to_string()))?;
        transport.put(&meta_name(), &json)?;
        Ok(Self { transport, key })
    }

    /// Whether the storage holds a vault.
    pub fn exists(transport: &dyn Transport) -> Result<bool, TransportError> {
        Ok(transport.get(&meta_name())?.is_some())
    }

    /// Open the vault with its passphrase (a new desktop).
    pub fn open(transport: &'t dyn Transport, passphrase: &str) -> Result<Self, SyncError> {
        let meta = Self::meta(transport)?;
        let salt = unhex(&meta.salt).ok_or_else(|| SyncError::Format("salt".into()))?;
        let key = VaultKey::derive(passphrase, &salt, meta.kdf)?;
        Self::with_key(transport, key)
    }

    /// Open the vault with its key (from the keyring or the pairing QR code).
    pub fn with_key(transport: &'t dyn Transport, key: VaultKey) -> Result<Self, SyncError> {
        let meta = Self::meta(transport)?;
        let check = unhex(&meta.check).ok_or_else(|| SyncError::Format("check".into()))?;
        key.open(CHECK_NAME, &check)?;
        Ok(Self { transport, key })
    }

    pub fn key(&self) -> &VaultKey {
        &self.key
    }

    fn meta(transport: &dyn Transport) -> Result<Meta, SyncError> {
        let bytes = transport.get(&meta_name())?.ok_or(SyncError::NoVault)?;
        let meta: Meta =
            serde_json::from_slice(&bytes).map_err(|e| SyncError::Format(format!("meta: {e}")))?;
        if meta.format != FORMAT {
            return Err(SyncError::Format(format!(
                "format {} not supported",
                meta.format
            )));
        }
        Ok(meta)
    }

    /// Write a batch of this device as its next packet. Empty batches are not written.
    pub fn push(&self, state: &mut SyncState, batch: &Batch) -> Result<(), SyncError> {
        if batch.changes.is_empty() {
            return Ok(());
        }
        // A packet written before a crash or a broken round, without the state saved, keeps its
        // number: never write over an existing packet (A3).
        let device = state.device().to_owned();
        let unknown: Vec<u64> = self
            .transport
            .list(&format!("{ROOT}/ops/{device}/"))?
            .iter()
            .filter_map(|k| parse_numbered(k, "ops").map(|(_, n)| n))
            .filter(|n| *n > state.sent)
            .collect();
        let n = unknown.iter().max().copied().unwrap_or(state.sent) + 1;
        let name = packet_name(&device, n);
        if unknown.is_empty() {
            self.put_sealed(&name, batch)?;
        } else {
            // The clock does not know the stamps in it either. With the wall clock behind them, the
            // new changes could carry the same ones, and the others would drop them as merged.
            let mut sent = Vec::new();
            for m in unknown {
                sent.push(self.get_sealed::<Batch>(&packet_name(&device, m))?);
            }
            let mut batch = batch.clone();
            state.restamp_after(&mut batch, &sent);
            self.put_sealed(&name, &batch)?;
        }
        state.sent = n;
        Ok(())
    }

    /// The batches of other devices this device has not merged yet; for a device that has never
    /// pulled, first the newest snapshot of every device. Advances the read positions in `state`,
    /// so save the state only after the merged data.
    pub fn pull(&self, state: &mut SyncState) -> Result<Pulled, SyncError> {
        let me = state.device().to_owned();
        let mut batches = Vec::new();
        if state.read.is_empty() && state.seen.is_empty() {
            for (device, n) in
                newest_per_device(&self.transport.list(&format!("{ROOT}/snapshots/"))?)
            {
                if device == me {
                    continue;
                }
                let snap: SnapshotFile = self.get_sealed(&snapshot_name(&device, n))?;
                for (d, covered) in &snap.covers {
                    if *d != me && state.read.get(d).is_none_or(|r| covered > r) {
                        state.read.insert(d.clone(), *covered);
                    }
                }
                batches.push(snap.batch);
            }
        }
        let mut packets: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for key in self.transport.list(&format!("{ROOT}/ops/"))? {
            if let Some((device, n)) = parse_numbered(&key, "ops") {
                packets.entry(device).or_default().push(n);
            }
        }
        for (device, mut numbers) in packets {
            if device == me {
                continue;
            }
            numbers.sort_unstable();
            let read = state.read.get(&device).copied().unwrap_or(0);
            let new: Vec<u64> = numbers.into_iter().filter(|n| *n > read).collect();
            if let Some(&first) = new.first()
                && first != read + 1
            {
                return Err(SyncError::Gap {
                    device,
                    needed: read + 1,
                    first,
                });
            }
            for n in new {
                batches.push(self.get_sealed(&packet_name(&device, n))?);
                state.read.insert(device.clone(), n);
            }
        }
        Ok(Pulled { batches })
    }

    /// Tell the other devices which of their packets this device has merged.
    pub fn ack(&self, state: &SyncState) -> Result<(), SyncError> {
        self.put_sealed(
            &ack_name(state.device()),
            &AckFile {
                read: state.read.clone(),
            },
        )
    }

    /// When `every` packets have been written since the last snapshot, write a new one of `doc`
    /// (the data as last observed) and drop the older one. Then delete own packets that the newest
    /// snapshot covers and all other known devices have acknowledged.
    pub fn compact(&self, state: &mut SyncState, doc: &Doc, every: u64) -> Result<(), SyncError> {
        let me = state.device().to_owned();
        let mine = format!("{ROOT}/snapshots/{me}/");
        if state.sent >= state.snapshot + every {
            let mut seen = state.seen.clone();
            seen.insert(me.clone(), state.clock.clone());
            let changes = state
                .fields
                .iter()
                .map(|(path, known)| match known.concurrent.split_first() {
                    Some((first, rest)) => Change {
                        path: path.clone(),
                        value: first.value.clone(),
                        at: first.at.clone(),
                        others: rest.to_vec(),
                    },
                    None => Change {
                        path: path.clone(),
                        value: doc.get(path).cloned().unwrap_or(Value::Null),
                        at: known.at.clone(),
                        others: Vec::new(),
                    },
                })
                .collect();
            let mut covers = state.read.clone();
            covers.insert(me.clone(), state.sent);
            let batch = Batch {
                device: me.clone(),
                seen,
                changes,
                snapshot: true,
            };
            self.put_sealed(
                &snapshot_name(&me, state.sent),
                &SnapshotFile { covers, batch },
            )?;
            for key in self.transport.list(&mine)? {
                if parse_numbered(&key, "snapshots").is_some_and(|(_, n)| n < state.sent) {
                    self.transport.delete(&key)?;
                }
            }
            state.snapshot = state.sent;
        }

        let mut deletable = state.snapshot;
        for key in self.transport.list(&format!("{ROOT}/acks/"))? {
            let Some(device) = key
                .strip_prefix(&format!("{ROOT}/acks/"))
                .and_then(|k| k.strip_suffix(".enc"))
            else {
                continue;
            };
            if device == me {
                continue;
            }
            let ack: AckFile = self.get_sealed(&key)?;
            deletable = deletable.min(ack.read.get(&me).copied().unwrap_or(0));
        }
        for key in self.transport.list(&format!("{ROOT}/ops/{me}/"))? {
            if parse_numbered(&key, "ops").is_some_and(|(_, n)| n <= deletable) {
                self.transport.delete(&key)?;
            }
        }
        Ok(())
    }

    fn put_sealed<T: Serialize>(&self, name: &str, value: &T) -> Result<(), SyncError> {
        let json = serde_json::to_vec(value).map_err(|e| SyncError::Format(e.to_string()))?;
        self.transport.put(name, &self.key.seal(name, &json)?)?;
        Ok(())
    }

    fn get_sealed<T: DeserializeOwned>(&self, name: &str) -> Result<T, SyncError> {
        let sealed = self
            .transport
            .get(name)?
            .ok_or_else(|| SyncError::Format(format!("{name} vanished")))?;
        let json = self.key.open(name, &sealed)?;
        serde_json::from_slice(&json).map_err(|e| SyncError::Format(format!("{name}: {e}")))
    }
}

fn meta_name() -> String {
    format!("{ROOT}/meta.json")
}

fn packet_name(device: &str, n: u64) -> String {
    format!("{ROOT}/ops/{device}/{n:012}.enc")
}

fn snapshot_name(device: &str, n: u64) -> String {
    format!("{ROOT}/snapshots/{device}/{n:012}.enc")
}

fn ack_name(device: &str) -> String {
    format!("{ROOT}/acks/{device}.enc")
}

/// `tasqlet/<kind>/<device>/<n>.enc` → `(device, n)`.
fn parse_numbered(key: &str, kind: &str) -> Option<(String, u64)> {
    let rest = key.strip_prefix(&format!("{ROOT}/{kind}/"))?;
    let (device, file) = rest.split_once('/')?;
    let n = file.strip_suffix(".enc")?.parse().ok()?;
    Some((device.to_owned(), n))
}

fn newest_per_device(keys: &[String]) -> BTreeMap<String, u64> {
    let mut out: BTreeMap<String, u64> = BTreeMap::new();
    for key in keys {
        if let Some((device, n)) = parse_numbered(key, "snapshots") {
            let e = out.entry(device).or_default();
            *e = (*e).max(n);
        }
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folder::FolderTransport;
    use crate::merge::LastWriterWins;
    use serde_json::json;

    const FAST: KdfParams = KdfParams {
        memory_kib: 64,
        passes: 1,
    };

    struct Dev {
        state: SyncState,
        doc: Doc,
    }

    impl Dev {
        fn new(name: &str) -> Self {
            Self {
                state: SyncState::new(name),
                doc: Doc::new(),
            }
        }

        fn set(&mut self, path: &str, value: Value) {
            self.doc.insert(path.into(), value);
        }

        /// One sync round as the apps will run it: observe, push, pull, merge, ack, compact.
        fn sync(&mut self, vault: &Vault<'_>, every: u64) {
            let batch = self.state.observe_batch(&self.doc);
            vault.push(&mut self.state, &batch).unwrap();
            for b in vault.pull(&mut self.state).unwrap().batches {
                self.state.merge(&mut self.doc, &b, &LastWriterWins);
            }
            self.state.observe(&self.doc);
            vault.ack(&self.state).unwrap();
            vault.compact(&mut self.state, &self.doc, every).unwrap();
        }
    }

    fn storage() -> (tempfile::TempDir, FolderTransport) {
        let dir = tempfile::tempdir().unwrap();
        let t = FolderTransport::open(dir.path().join("s")).unwrap();
        (dir, t)
    }

    #[test]
    fn two_devices_sync_through_an_encrypted_folder() {
        let (_d, t) = storage();
        let vault = Vault::create(&t, "correct horse", FAST).unwrap();
        let (mut a, mut b) = (Dev::new("a"), Dev::new("b"));
        a.set("R/@", json!(true));
        a.set("R/title", json!("secret title"));
        a.sync(&vault, 100);
        b.sync(&vault, 100);
        assert_eq!(b.doc, a.doc);
        b.set("R/title", json!("changed on b"));
        b.sync(&vault, 100);
        a.sync(&vault, 100);
        assert_eq!(a.doc["R/title"], json!("changed on b"));

        for key in t.list("").unwrap() {
            let bytes = t.get(&key).unwrap().unwrap();
            let text = String::from_utf8_lossy(&bytes);
            assert!(
                !text.contains("secret") && !text.contains("changed"),
                "{key} leaks plaintext"
            );
        }
    }

    #[test]
    fn opening_needs_the_right_passphrase_or_key() {
        let (_d, t) = storage();
        let key = Vault::create(&t, "right", FAST).unwrap().key().clone();
        assert!(matches!(
            Vault::open(&t, "wrong"),
            Err(SyncError::Crypto(_))
        ));
        assert_eq!(Vault::open(&t, "right").unwrap().key(), &key);
        assert!(Vault::with_key(&t, key).is_ok());
        assert!(matches!(
            Vault::create(&t, "again", FAST),
            Err(SyncError::Format(_))
        ));
        let (_d2, empty) = storage();
        assert!(matches!(Vault::open(&empty, "x"), Err(SyncError::NoVault)));
    }

    #[test]
    fn changed_or_moved_packets_are_refused() {
        let (_d, t) = storage();
        let vault = Vault::create(&t, "pw", FAST).unwrap();
        let mut a = Dev::new("a");
        a.set("R/@", json!(true));
        a.sync(&vault, 100);
        a.set("R/title", json!("x"));
        a.sync(&vault, 100);
        let (p1, p2) = (packet_name("a", 1), packet_name("a", 2));

        // Swap two packets: each is bound to its name.
        let (b1, b2) = (t.get(&p1).unwrap().unwrap(), t.get(&p2).unwrap().unwrap());
        t.put(&p1, &b2).unwrap();
        t.put(&p2, &b1).unwrap();
        let mut b = Dev::new("b");
        assert!(matches!(
            vault.pull(&mut b.state),
            Err(SyncError::Crypto(_))
        ));

        // Flip one bit.
        let mut bad = b1.clone();
        bad[30] ^= 1;
        t.put(&p1, &bad).unwrap();
        t.put(&p2, &b2).unwrap();
        let mut b = Dev::new("b");
        assert!(matches!(
            vault.pull(&mut b.state),
            Err(SyncError::Crypto(_))
        ));
    }

    #[test]
    fn packets_go_only_after_a_snapshot_and_everyones_ack_and_late_devices_join_by_snapshot() {
        let (_d, t) = storage();
        let vault = Vault::create(&t, "pw", FAST).unwrap();
        let (mut a, mut b) = (Dev::new("a"), Dev::new("b"));
        a.set("R/@", json!(true));
        a.sync(&vault, 3);
        b.sync(&vault, 3);
        for i in 0..5 {
            a.set("R/title", json!(format!("v{i}")));
            a.sync(&vault, 3);
        }
        // a wrote 6 packets and a snapshot after packet 6; b has acknowledged only packet 1.
        let ops_a = |t: &FolderTransport| t.list("tasqlet/ops/a/").unwrap().len();
        assert_eq!(
            t.list("tasqlet/snapshots/a/").unwrap(),
            [snapshot_name("a", 6)]
        );
        assert_eq!(ops_a(&t), 5, "packets 2..6 wait for b");

        b.sync(&vault, 3);
        assert_eq!(b.doc["R/title"], json!("v4"));
        a.sync(&vault, 3);
        assert_eq!(ops_a(&t), 0, "all covered and acknowledged");

        // b changes something after the snapshot; a new device c joins.
        b.set("R/note", json!("from b"));
        b.sync(&vault, 3);
        let mut c = Dev::new("c");
        c.sync(&vault, 3);
        assert_eq!(c.doc, b.doc);
        assert_eq!(c.doc["R/title"], json!("v4"));

        // c's later change reaches both.
        c.set("R/title", json!("from c"));
        c.sync(&vault, 3);
        a.sync(&vault, 3);
        b.sync(&vault, 3);
        assert_eq!(a.doc, c.doc);
        assert_eq!(b.doc, c.doc);
    }

    #[test]
    fn a_packet_written_before_a_crash_is_never_overwritten() {
        let (_d, t) = storage();
        let vault = Vault::create(&t, "pw", FAST).unwrap();
        let mut a = Dev::new("a");
        a.set("R/@", json!(true));
        let saved = a.state.clone();
        a.sync(&vault, 100); // packet 1 written, then "crash": the state is not saved
        a.state = saved;
        a.set("R/title", json!("after restart"));
        a.sync(&vault, 100);
        assert_eq!(t.list("tasqlet/ops/a/").unwrap().len(), 2);
        let mut b = Dev::new("b");
        b.sync(&vault, 100);
        assert_eq!(b.doc, a.doc);
    }

    /// The same with a wall clock behind the last stamp (another device is ahead): only the counter
    /// moves, so without care the next change would carry the stamp of the lost packet.
    #[test]
    fn a_change_after_an_unsaved_packet_reaches_the_others_even_with_a_clock_behind() {
        let (_d, t) = storage();
        let vault = Vault::create(&t, "pw", FAST).unwrap();
        let (mut a, mut b) = (Dev::new("a"), Dev::new("b"));
        a.state.clock.wall += 60_000;
        a.set("R/@", json!(true));
        let saved = a.state.clone();
        a.sync(&vault, 100);
        b.sync(&vault, 100);
        a.state = saved;
        a.set("R/title", json!("after restart"));
        a.sync(&vault, 100);
        b.sync(&vault, 100);
        assert_eq!(b.doc, a.doc);
    }

    #[test]
    fn a_device_missing_deleted_packets_is_told_to_join_again() {
        let (_d, t) = storage();
        let vault = Vault::create(&t, "pw", FAST).unwrap();
        let mut a = Dev::new("a");
        a.set("R/@", json!(true));
        a.sync(&vault, 100);
        a.set("R/title", json!("x"));
        a.sync(&vault, 100);
        t.delete(&packet_name("a", 1)).unwrap(); // lost, e.g. by hand
        let mut late = SyncState::new("late");
        late.read.insert("a".into(), 0);
        late.seen.insert(
            "a".into(),
            crate::Hlc {
                wall: 0,
                counter: 0,
                device: "a".into(),
            },
        );
        assert!(matches!(
            vault.pull(&mut late),
            Err(SyncError::Gap {
                needed: 1,
                first: 2,
                ..
            })
        ));
    }
}
