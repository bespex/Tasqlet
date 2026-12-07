//! The sync state of a device (A17): its clock and, per field path, the fingerprint of the value it
//! last knew and the stamp of that value. Kept in `sync-state.json` beside the data file. Comparing
//! the current [`Doc`] with it yields the changes, whoever made them: the app, the CLI or the MCP
//! server writing to the files directly (A4).

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::doc::{Doc, fingerprint};
use crate::hlc::{Clock, Hlc};
use crate::merge::Sibling;

/// Version of `sync-state.json`.
pub const STATE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Known {
    /// Fingerprint of the value (see [`fingerprint`]); that of `null` for a vanished path.
    pub fp: String,
    pub at: Hlc,
    /// All concurrent values when there is more than one (see [`crate::merge`]); `at` is then
    /// the stamp of the shown one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub concurrent: Vec<Sibling>,
}

/// One field set to a value at a time. `null` means the path vanished.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub path: String,
    pub value: Value,
    pub at: Hlc,
    /// Further concurrent values (only in snapshots).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Sibling>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncState {
    pub version: u32,
    /// Last stamp this device issued or observed.
    pub clock: Hlc,
    /// Wall time in milliseconds when the device joined; records the app leaves out of the doc
    /// before that (old archive) are not synced.
    pub since: u64,
    pub fields: BTreeMap<String, Known>,
    /// Highest stamp merged from each other device (see [`crate::merge`]).
    #[serde(default)]
    pub seen: BTreeMap<String, Hlc>,
    /// Last packet this device wrote (see [`crate::vault`]).
    #[serde(default)]
    pub sent: u64,
    /// Own packet after which the last snapshot was written.
    #[serde(default)]
    pub snapshot: u64,
    /// Last packet read from each other device.
    #[serde(default)]
    pub read: BTreeMap<String, u64>,
}

impl SyncState {
    pub fn new(device: impl Into<String>) -> Self {
        let mut clock = Clock::new(device);
        let since = clock.now().wall;
        Self {
            version: STATE_VERSION,
            clock: clock.last().clone(),
            since,
            fields: BTreeMap::new(),
            seen: BTreeMap::new(),
            sent: 0,
            snapshot: 0,
            read: BTreeMap::new(),
        }
    }

    pub fn device(&self) -> &str {
        &self.clock.device
    }

    /// Compare `doc` with what this state knew and record the differences as new changes, one
    /// stamp per call (all fields changed by one save share it). Paths missing from `doc` become
    /// `null`, except those already `null`.
    pub fn observe(&mut self, doc: &Doc) -> Vec<Change> {
        let mut clock = Clock::resume(self.clock.clone());
        let mut stamp: Option<Hlc> = None;
        let mut changes = Vec::new();
        let null_fp = fingerprint(&Value::Null);

        let mut record =
            |path: &str, value: &Value, fp: String, fields: &mut BTreeMap<String, Known>| {
                let at = stamp.get_or_insert_with(|| clock.now()).clone();
                fields.insert(
                    path.to_owned(),
                    Known {
                        fp,
                        at: at.clone(),
                        concurrent: Vec::new(),
                    },
                );
                changes.push(Change {
                    path: path.to_owned(),
                    value: value.clone(),
                    at,
                    others: Vec::new(),
                });
            };

        for (path, value) in doc {
            let fp = fingerprint(value);
            if self.fields.get(path).is_none_or(|k| k.fp != fp) {
                record(path, value, fp, &mut self.fields);
            }
        }
        let vanished: Vec<String> = self
            .fields
            .iter()
            .filter(|(path, k)| k.fp != null_fp && !doc.contains_key(*path))
            .map(|(path, _)| path.clone())
            .collect();
        for path in vanished {
            record(&path, &Value::Null, null_fp.clone(), &mut self.fields);
        }
        self.clock = clock.last().clone();
        changes
    }

    /// Read a state file; `None` if there is none (the device has not joined, or lost it and must
    /// join again, A17).
    pub fn load(path: &Path) -> io::Result<Option<Self>> {
        match fs::read(path) {
            Ok(bytes) => {
                let state: Self = serde_json::from_slice(&bytes)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                if state.version != STATE_VERSION {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("sync state version {} not supported", state.version),
                    ));
                }
                Ok(Some(state))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Write the state file: to a temporary file beside it, then rename (two phases, like D21).
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let temp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        let mut file = fs::File::create(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&temp, path)
    }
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

    #[test]
    fn first_observation_reports_everything_with_one_stamp() {
        let mut s = SyncState::new("a");
        let ch = s.observe(&doc(&[("R/@", json!(true)), ("R/title", json!("x"))]));
        assert_eq!(ch.len(), 2);
        assert_eq!(ch[0].at, ch[1].at);
        assert!(
            ch[0].at
                > Hlc {
                    wall: s.since,
                    counter: 0,
                    device: "a".into()
                }
        );
    }

    #[test]
    fn only_changed_and_vanished_fields_are_reported() {
        let mut s = SyncState::new("a");
        let before = s.observe(&doc(&[
            ("R/@", json!(true)),
            ("R/title", json!("x")),
            ("R/note", json!("n")),
        ]));
        let ch = s.observe(&doc(&[("R/@", json!(true)), ("R/title", json!("y"))]));
        let paths: Vec<_> = ch
            .iter()
            .map(|c| (c.path.as_str(), c.value.clone()))
            .collect();
        assert_eq!(paths, [("R/title", json!("y")), ("R/note", Value::Null)]);
        assert!(ch[0].at > before[0].at);
        assert!(
            s.observe(&doc(&[("R/@", json!(true)), ("R/title", json!("y"))]))
                .is_empty()
        );
    }

    #[test]
    fn survives_a_round_trip_through_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sync-state.json");
        assert_eq!(SyncState::load(&path).unwrap(), None);
        let mut s = SyncState::new("a");
        s.observe(&doc(&[("R/@", json!(true))]));
        s.save(&path).unwrap();
        let back = SyncState::load(&path).unwrap().unwrap();
        assert_eq!(back, s);
        assert!(!path.with_extension("json.tmp").exists());
    }
}
