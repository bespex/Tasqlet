//! The bridge from the Tasqlet core to the Android app (UniFFI). It only translates: the rules,
//! the data model and the storage are in `tasqlet-core` (Tasqlet-Android `CLAUDE.md`, A1).
//!
//! The phone sees open entries only: delegated ones stay invisible and done ones out of sight
//! (A12); both are kept in the data unchanged.

uniffi::setup_scaffolding!();

use tasqlet_core::State;
use tasqlet_core::storage::Storage;

/// The lists the phone shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ListKind {
    Focus,
    Intermezzo,
    Idea,
}

/// An open entry as the lists show it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub list: ListKind,
    /// The task being worked on.
    pub active: bool,
    pub steps_done: u32,
    pub steps_total: u32,
}

/// What the lists show: focus in its order, intermezzo in its order, ideas newest first.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Overview {
    pub entries: Vec<Entry>,
    pub on_break: bool,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    /// The data folder cannot be used or its files cannot be read.
    #[error("{detail}")]
    Storage { detail: String },
}

/// The open entries in the data folder `dir`; an empty folder has none.
#[uniffi::export]
pub fn load_overview(dir: String) -> Result<Overview, FfiError> {
    let storage = |e: &dyn std::fmt::Display| FfiError::Storage {
        detail: e.to_string(),
    };
    let store = Storage::open(&dir)
        .map_err(|e| storage(&e))?
        .load()
        .map_err(|e| storage(&e))?
        .store;
    let entries = [
        (State::Focus, ListKind::Focus),
        (State::Intermezzo, ListKind::Intermezzo),
        (State::Idea, ListKind::Idea),
    ]
    .into_iter()
    .flat_map(|(state, list)| {
        store.list(state).into_iter().map(move |it| Entry {
            id: it.id.to_string(),
            title: it.title.clone(),
            list,
            active: it.active,
            steps_done: count(it.checklist.iter().filter(|c| c.done)),
            steps_total: count(it.checklist.iter()),
        })
    })
    .collect();
    Ok(Overview {
        entries,
        on_break: store.on_break(),
    })
}

fn count<T>(items: impl Iterator<Item = T>) -> u32 {
    u32::try_from(items.count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use tasqlet_core::{Action, NewItem, Store, Target};

    #[test]
    fn shows_open_entries_but_not_delegated_or_done() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::new();
        let now = Utc::now();
        let mut report = NewItem::new("Write report");
        report.checklist = vec!["outline".into(), "draft".into()];
        let report_id = report.id;
        store.add(report, Target::Now, now).unwrap();
        store
            .add(NewItem::new("Call Anna"), Target::Focus, now)
            .unwrap();
        store
            .add(NewItem::new("Water plants"), Target::Intermezzo, now)
            .unwrap();
        store
            .add(NewItem::new("Garden idea"), Target::Idea, now)
            .unwrap();
        let handed = NewItem::new("Ask Ben");
        let handed_id = handed.id;
        store.add(handed, Target::Focus, now).unwrap();
        store
            .apply(
                Action::Delegate {
                    id: handed_id,
                    to: "Ben".into(),
                },
                now,
            )
            .unwrap();
        let done = NewItem::new("Book train");
        let done_id = done.id;
        store.add(done, Target::Focus, now).unwrap();
        store.apply(Action::Finish(done_id), now).unwrap();
        Storage::open(dir.path()).unwrap().save(&store).unwrap();

        let o = load_overview(dir.path().display().to_string()).unwrap();
        let titles: Vec<_> = o
            .entries
            .iter()
            .map(|e| (e.title.as_str(), e.list))
            .collect();
        assert_eq!(
            titles,
            [
                ("Write report", ListKind::Focus),
                ("Call Anna", ListKind::Focus),
                ("Water plants", ListKind::Intermezzo),
                ("Garden idea", ListKind::Idea),
            ]
        );
        let report = &o.entries[0];
        assert_eq!(report.id, report_id.to_string());
        assert!(report.active);
        assert_eq!((report.steps_done, report.steps_total), (0, 2));
    }

    #[test]
    fn an_empty_folder_has_no_entries() {
        let dir = tempfile::tempdir().unwrap();
        let o = load_overview(dir.path().display().to_string()).unwrap();
        assert!(o.entries.is_empty());
    }
}
