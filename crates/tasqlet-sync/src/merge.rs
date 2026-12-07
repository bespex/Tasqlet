//! Merging the changes of other devices into the local data (A4, A14).
//!
//! Changes travel in [`Batch`]es: the changes of one observation of one device, with the stamps of
//! all devices that device had incorporated ("seen up to"). For a path changed on both sides this
//! tells apart a later, deliberate change (the remote device knew the local value: it wins) from a
//! concurrent one (neither knew the other: the [`Policy`] decides, by default the later stamp).
//! Batches of one device must be merged in their order; changes already merged are skipped.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::doc::{Doc, fingerprint};
use crate::hlc::{Clock, Hlc};
use crate::state::{Change, Known, SyncState};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub device: String,
    /// Highest stamp of each other device the author had merged when it made these changes.
    pub seen: BTreeMap<String, Hlc>,
    pub changes: Vec<Change>,
    /// The whole data of a device instead of the changes of one observation (see
    /// [`crate::vault`]); `seen` then includes the author's own last stamp.
    #[serde(default)]
    pub snapshot: bool,
}

/// One side of a conflict.
#[derive(Debug, Clone, Copy)]
pub struct Side<'a> {
    pub value: &'a Value,
    pub at: &'a Hlc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    Local,
    Remote,
}

/// Outcome of a concurrent change: which side wins (its stamp is kept) and, if the policy combines
/// both, the value to store instead of the winner's (e.g. a note with a conflict copy).
#[derive(Debug, Clone, PartialEq)]
pub struct Resolution {
    pub winner: Winner,
    pub value: Option<Value>,
}

/// Rules for concurrent changes of one path. Must give the same result on every device, whichever
/// side is local: `resolve(p, a, b)` and `resolve(p, b, a)` must pick the same side and value.
pub trait Policy {
    fn resolve(&self, path: &str, local: Side<'_>, remote: Side<'_>) -> Resolution;
}

/// The later stamp wins.
pub struct LastWriterWins;

impl Policy for LastWriterWins {
    fn resolve(&self, _path: &str, local: Side<'_>, remote: Side<'_>) -> Resolution {
        later(local, remote)
    }
}

/// The side with the later stamp, value unchanged.
pub fn later(local: Side<'_>, remote: Side<'_>) -> Resolution {
    let winner = if remote.at > local.at {
        Winner::Remote
    } else {
        Winner::Local
    };
    Resolution {
        winner,
        value: None,
    }
}

impl SyncState {
    /// Wrap changes from [`SyncState::observe`] for sending.
    pub fn batch(&self, changes: Vec<Change>) -> Batch {
        Batch {
            device: self.device().to_owned(),
            seen: self.seen.clone(),
            changes,
            snapshot: false,
        }
    }

    /// [`SyncState::observe`] and [`SyncState::batch`] in one step.
    pub fn observe_batch(&mut self, doc: &Doc) -> Batch {
        let changes = self.observe(doc);
        self.batch(changes)
    }

    /// Merge a batch of another device into `doc` (the local data, as observed last). Returns the
    /// paths whose value in `doc` changed.
    pub fn merge(&mut self, doc: &mut Doc, batch: &Batch, policy: &impl Policy) -> Vec<String> {
        let mut clock = Clock::resume(self.clock.clone());
        let mut changed = Vec::new();
        let me = self.device().to_owned();
        // What was merged before this batch, per device that made a change.
        let merged = self.seen.clone();
        let mut newest = self.seen.clone();

        for change in &batch.changes {
            let author = &change.at.device;
            let known_before = *author == me || merged.get(author).is_some_and(|m| change.at <= *m);
            if known_before {
                continue; // merged before (or my own change, coming back in a snapshot)
            }
            clock.observe(&change.at);
            if newest.get(author).is_none_or(|n| change.at > *n) {
                newest.insert(author.clone(), change.at.clone());
            }
            let local_value = doc.get(&change.path).cloned().unwrap_or(Value::Null);
            let (value, at) = match self.fields.get(&change.path) {
                None => (change.value.clone(), change.at.clone()),
                Some(known) if knew(batch, &known.at) => (change.value.clone(), change.at.clone()),
                Some(known) => {
                    let local = Side {
                        value: &local_value,
                        at: &known.at,
                    };
                    let remote = Side {
                        value: &change.value,
                        at: &change.at,
                    };
                    let r = policy.resolve(&change.path, local, remote);
                    let (side_value, side_at) = match r.winner {
                        Winner::Local => (&local_value, &known.at),
                        Winner::Remote => (&change.value, &change.at),
                    };
                    (
                        r.value.unwrap_or_else(|| side_value.clone()),
                        side_at.clone(),
                    )
                }
            };
            self.fields.insert(
                change.path.clone(),
                Known {
                    fp: fingerprint(&value),
                    at,
                },
            );
            if value != local_value {
                changed.push(change.path.clone());
            }
            if value.is_null() {
                doc.remove(&change.path);
            } else {
                doc.insert(change.path.clone(), value);
            }
        }
        if batch.snapshot {
            // A snapshot stands for everything its author had merged, not only the values in it.
            for (device, at) in &batch.seen {
                if *device != me && newest.get(device).is_none_or(|n| at > n) {
                    newest.insert(device.clone(), at.clone());
                }
            }
        }
        self.seen = newest;
        self.clock = clock.last().clone();
        changed
    }
}

/// Whether the author of `batch` knew the value stamped `at` when it made its changes.
fn knew(batch: &Batch, at: &Hlc) -> bool {
    at.device == batch.device || batch.seen.get(&at.device).is_some_and(|s| s >= at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn doc(pairs: &[(&str, Value)]) -> Doc {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect()
    }

    /// Two devices that start from the same synced data.
    fn pair(start: &Doc) -> (SyncState, Doc, SyncState, Doc) {
        let mut a = SyncState::new("a");
        let b0 = a.observe_batch(start);
        let mut b = SyncState::new("b");
        let mut db = Doc::new();
        b.merge(&mut db, &b0, &LastWriterWins);
        b.observe(&db);
        (a, start.clone(), b, db)
    }

    #[test]
    fn a_new_remote_field_is_taken() {
        let (_a, _da, mut b, db) = pair(&doc(&[("R/@", json!(true)), ("R/title", json!("x"))]));
        assert_eq!(db["R/title"], json!("x"));
        assert!(b.observe(&db).is_empty(), "merged values are known");
    }

    #[test]
    fn concurrent_changes_end_equal_on_both_devices() {
        let start = doc(&[("R/@", json!(true)), ("R/title", json!("x"))]);
        let (mut a, mut da, mut b, mut db) = pair(&start);
        da.insert("R/title".into(), json!("from a"));
        db.insert("R/title".into(), json!("from b"));
        let ba = a.observe_batch(&da);
        let bb = b.observe_batch(&db);
        a.merge(&mut da, &bb, &LastWriterWins);
        b.merge(&mut db, &ba, &LastWriterWins);
        assert_eq!(da, db);
        assert_eq!(a.fields, b.fields);
    }

    #[test]
    fn a_change_made_after_seeing_the_other_wins_even_with_an_older_clock() {
        let start = doc(&[("R/@", json!(true)), ("R/title", json!("x"))]);
        let (mut a, mut da, mut b, mut db) = pair(&start);
        da.insert("R/title".into(), json!("a1"));
        let ba = a.observe_batch(&da);
        b.merge(&mut db, &ba, &LastWriterWins);
        b.observe(&db);
        db.insert("R/title".into(), json!("b after a"));
        let bb = b.observe_batch(&db);
        a.merge(&mut da, &bb, &LastWriterWins);
        assert_eq!(da["R/title"], json!("b after a"));
    }

    #[test]
    fn a_batch_merged_twice_changes_nothing() {
        let start = doc(&[("R/@", json!(true)), ("R/title", json!("x"))]);
        let (mut a, mut da, mut b, mut db) = pair(&start);
        da.insert("R/title".into(), json!("a1"));
        let ba = a.observe_batch(&da);
        b.merge(&mut db, &ba, &LastWriterWins);
        b.observe(&db);
        db.insert("R/title".into(), json!("b2"));
        b.observe(&db);
        assert!(b.merge(&mut db, &ba, &LastWriterWins).is_empty());
        assert_eq!(db["R/title"], json!("b2"));
    }

    #[test]
    fn a_vanished_value_is_removed_from_the_doc() {
        let start = doc(&[("R/@", json!(true)), ("R/note", json!("n"))]);
        let (mut a, mut da, mut b, mut db) = pair(&start);
        da.remove("R/note");
        let ba = a.observe_batch(&da);
        assert_eq!(b.merge(&mut db, &ba, &LastWriterWins), ["R/note"]);
        assert!(!db.contains_key("R/note"));
        assert!(b.observe(&db).is_empty());
    }
}
