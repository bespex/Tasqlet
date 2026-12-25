//! Merging the changes of other devices into the local data (A4, A14).
//!
//! Changes travel in [`Batch`]es: the changes of one observation of one device, with the stamps of
//! all devices that device had merged ("seen up to"). Each path holds a set of concurrent values
//! (a multi-value register): a new value replaces exactly those its author knew, and keeps those
//! it did not know beside it. The [`Policy`] picks the shown value from the whole set, so every
//! device that holds the same set shows the same value, whatever order the batches came in.
//! A local edit knows everything and leaves a single value. Batches of one device must be merged
//! in their order, and a change before those made knowing it ([`in_order`]); changes already merged
//! are skipped.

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

/// One of several concurrent values of a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sibling {
    pub value: Value,
    pub at: Hlc,
}

/// Which of the concurrent values is shown (its stamp is kept) and, if the policy combines them,
/// the value to show instead (e.g. a note with conflict copies).
#[derive(Debug, Clone, PartialEq)]
pub struct Resolution {
    pub winner: usize,
    pub value: Option<Value>,
}

/// Rules for concurrent values of one path. Gets at least two values, sorted by stamp, and must
/// decide from the set alone, so that every device comes to the same result.
pub trait Policy {
    fn resolve(&self, path: &str, values: &[Sibling]) -> Resolution;
}

/// The later stamp wins.
pub struct LastWriterWins;

impl Policy for LastWriterWins {
    fn resolve(&self, _path: &str, values: &[Sibling]) -> Resolution {
        latest(values)
    }
}

/// The value with the latest stamp, unchanged.
pub fn latest(values: &[Sibling]) -> Resolution {
    Resolution {
        winner: values.len().saturating_sub(1),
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

    /// Stamp the changes of `batch`, just observed here, later than everything in `sent`: own
    /// batches this state does not know, because it was not saved after they went out.
    pub(crate) fn restamp_after(&mut self, batch: &mut Batch, sent: &[Batch]) {
        let mut clock = Clock::resume(self.clock.clone());
        for at in sent.iter().flat_map(|b| &b.changes).map(|c| &c.at) {
            clock.observe(at);
        }
        let now = clock.now();
        for change in &mut batch.changes {
            let old = std::mem::replace(&mut change.at, now.clone());
            if let Some(known) = self.fields.get_mut(&change.path) {
                if known.at == old {
                    known.at = now.clone();
                }
                for s in known.concurrent.iter_mut().filter(|s| s.at == old) {
                    s.at = now.clone();
                }
                known.concurrent.sort_by(|a, b| a.at.cmp(&b.at));
            }
        }
        self.clock = clock.last().clone();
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
        let known_before =
            |at: &Hlc| at.device == me || merged.get(&at.device).is_some_and(|m| at <= m);

        for change in &batch.changes {
            let incoming: Vec<Sibling> = std::iter::once(Sibling {
                value: change.value.clone(),
                at: change.at.clone(),
            })
            .chain(change.others.iter().cloned())
            .filter(|s| !known_before(&s.at))
            .collect();
            if incoming.is_empty() {
                continue; // merged before (or my own change, coming back in a snapshot)
            }
            for s in &incoming {
                clock.observe(&s.at);
                if newest.get(&s.at.device).is_none_or(|n| s.at > *n) {
                    newest.insert(s.at.device.clone(), s.at.clone());
                }
            }

            let local_value = doc.get(&change.path).cloned().unwrap_or(Value::Null);
            let local: Vec<Sibling> = match self.fields.get(&change.path) {
                None => Vec::new(),
                Some(k) if !k.concurrent.is_empty() => k.concurrent.clone(),
                Some(k) => vec![Sibling {
                    value: local_value.clone(),
                    at: k.at.clone(),
                }],
            };
            let mut set: Vec<Sibling> = local
                .into_iter()
                .filter(|s| !knew(batch, &s.at))
                .chain(incoming)
                .collect();
            set.sort_by(|a, b| a.at.cmp(&b.at));
            set.dedup_by(|a, b| a.at == b.at);

            let (value, at, concurrent) = if set.len() == 1 {
                let s = set.remove(0);
                (s.value, s.at, Vec::new())
            } else {
                let r = policy.resolve(&change.path, &set);
                let w = &set[r.winner.min(set.len() - 1)];
                (
                    r.value.unwrap_or_else(|| w.value.clone()),
                    w.at.clone(),
                    set.clone(),
                )
            };
            self.fields.insert(
                change.path.clone(),
                Known {
                    fp: fingerprint(&value),
                    at,
                    concurrent,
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

/// The order to merge batches of several devices in: snapshots first, then by stamp. A stamp is later
/// than everything its author had merged, so a change comes before the ones that replaced it. The other
/// way round it would look concurrent to them: a device that joins reads the packets of all devices at
/// once and would, for example, show a reopened task as done. Snapshots hold all their author had merged
/// and have to come before packets, which could hide older values of a device in them.
pub fn in_order(batches: &[Batch]) -> Vec<&Batch> {
    let mut ordered: Vec<&Batch> = batches.iter().collect();
    ordered.sort_by_key(|b| (!b.snapshot, b.changes.iter().map(|c| &c.at).max()));
    ordered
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
    fn a_joining_device_merges_a_change_before_the_one_that_replaced_it() {
        let start = doc(&[("R/@", json!(true)), ("R/title", json!("x"))]);
        let mut b = SyncState::new("b");
        let first = b.observe_batch(&start);
        let mut a = SyncState::new("a");
        let mut da = Doc::new();
        a.merge(&mut da, &first, &LastWriterWins);
        da.insert("R/title".into(), json!("a after b"));
        let second = a.observe_batch(&da);
        // Fetched by device name, "a" comes first.
        let fetched = [second, first];
        let mut late = SyncState::new("late");
        let mut dl = Doc::new();
        for batch in in_order(&fetched) {
            late.merge(&mut dl, batch, &LastWriterWins);
        }
        assert_eq!(dl, da);
        assert!(late.fields.values().all(|k| k.concurrent.is_empty()));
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
