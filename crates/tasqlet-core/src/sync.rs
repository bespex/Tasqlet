//! Tasqlet's side of the serverless sync (repository `Tasqlet-Android`, `docs/KONZEPT.md` 2): the
//! [`Store`] as a flat [`Doc`] for `tasqlet-sync`, which knows nothing about items.
//!
//! Every field of an item is synced, `checklist` and `resources` per element. `order`, `active`,
//! `last_active` and `on_break` travel too, but after merging they are recomputed, not trusted
//! (A4). Done items finished before the device joined stay out (the archive is not synced, A13).

use serde_json::Value;
pub use tasqlet_sync::{Change, Doc, SyncState};

use crate::{State, Store};

/// Record holding the fields of the store itself.
pub const STORE_RECORD: &str = "store";
/// Collections of an item merged per element.
pub const COLLECTIONS: [&str; 2] = ["checklist", "resources"];
/// Name of the sync state file beside `items.json` (A17).
pub const STATE_FILE: &str = "sync-state.json";

/// The store as seen by the sync. `since` is [`SyncState::since`].
pub fn doc_of(store: &Store, since: u64) -> Doc {
    let mut doc = Doc::new();
    doc.insert(format!("{STORE_RECORD}/@"), Value::Bool(true));
    doc.insert(
        format!("{STORE_RECORD}/on_break"),
        Value::Bool(store.on_break()),
    );
    for item in store.items() {
        let finished_before = item.state == State::Done
            && item
                .done_at
                .is_some_and(|at| u64::try_from(at.timestamp_millis()).unwrap_or(0) < since);
        if finished_before {
            continue;
        }
        let Ok(Value::Object(fields)) = serde_json::to_value(&**item) else {
            continue; // items always serialize to an object
        };
        tasqlet_sync::doc::add_record(&mut doc, &item.id.to_string(), &fields, &COLLECTIONS);
    }
    doc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Storage;
    use crate::{Action, NewItem, Target};
    use chrono::{Duration, Utc};

    fn store_with_tasks() -> Store {
        let mut s = Store::new();
        let now = Utc::now();
        let mut first = NewItem::new("Write report");
        first.checklist = vec!["outline".into(), "draft".into()];
        s.add(first, Target::Focus, now).unwrap();
        s.add(NewItem::new("Call Anna"), Target::Focus, now)
            .unwrap();
        s.add(NewItem::new("Water plants"), Target::Intermezzo, now)
            .unwrap();
        s.add(NewItem::new("Garden idea"), Target::Idea, now)
            .unwrap();
        s.add(NewItem::new("Book train"), Target::Focus, now)
            .unwrap();
        s
    }

    fn pairs(changes: &[Change]) -> Vec<(String, Value)> {
        changes
            .iter()
            .map(|c| (c.path.clone(), c.value.clone()))
            .collect()
    }

    /// T11: a change made directly on the files (CLI, MCP) yields the same changes as the same
    /// change made in the running app.
    #[test]
    fn changes_on_the_files_equal_changes_in_the_app() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::open(dir.path()).unwrap();
        let mut app = store_with_tasks();
        storage.save(&app).unwrap();

        let mut state = SyncState::new("desk");
        state.observe(&doc_of(&app, state.since));
        let mut files_state = state.clone();

        let ids: Vec<_> = app.items().iter().map(|i| i.id).collect();
        let check = app.items()[0].checklist[1].id;
        let steps = vec![
            Action::Rename {
                id: ids[0],
                title: "Write the report".into(),
            },
            Action::ToggleCheck { id: ids[0], check },
            Action::MoveCheck {
                id: ids[0],
                check,
                delta: -1,
            },
            Action::SetNote {
                id: ids[1],
                note: "ask about\nthe trip".into(),
            },
            Action::Start(ids[1]),
            Action::MoveBy {
                id: ids[4],
                delta: -1,
            },
            Action::Pause,
            Action::Finish(ids[2]),
            Action::Delegate {
                id: ids[3],
                to: "Ben".into(),
            },
        ];
        for (n, action) in steps.into_iter().enumerate() {
            let now = Utc::now() + Duration::seconds(n as i64);

            app.apply(action.clone(), now)
                .unwrap_or_else(|e| panic!("{action:?}: {e:?}"));
            let in_app = state.observe(&doc_of(&app, state.since));

            let mut on_disk = Storage::open(dir.path()).unwrap().load().unwrap().store;
            on_disk.apply(action.clone(), now).unwrap();
            Storage::open(dir.path()).unwrap().save(&on_disk).unwrap();
            let reloaded = Storage::open(dir.path()).unwrap().load().unwrap().store;
            let on_files = files_state.observe(&doc_of(&reloaded, files_state.since));

            assert!(!in_app.is_empty(), "{action:?} changed nothing");
            assert_eq!(pairs(&in_app), pairs(&on_files), "{action:?}");
        }
    }

    #[test]
    fn checklist_items_are_elements_with_position() {
        let s = store_with_tasks();
        let item = &s.items()[0];
        let doc = doc_of(&s, 0);
        let c = &item.checklist[1];
        assert_eq!(
            doc[&format!("{}/checklist/{}/#", item.id, c.id)],
            Value::from(1)
        );
        assert_eq!(
            doc[&format!("{}/checklist/{}/text", item.id, c.id)],
            Value::from("draft")
        );
        assert_eq!(
            doc[&format!("{}/title", item.id)],
            Value::from("Write report")
        );
        assert_eq!(doc["store/on_break"], Value::Bool(false));
    }

    #[test]
    fn deleting_an_item_marks_it_and_its_fields_gone() {
        let mut s = store_with_tasks();
        let mut state = SyncState::new("desk");
        state.observe(&doc_of(&s, state.since));
        let id = s.items()[3].id;
        s.delete(id).unwrap();
        let ch = state.observe(&doc_of(&s, state.since));
        assert!(
            ch.iter()
                .any(|c| c.path == format!("{id}/@") && c.value.is_null())
        );
        assert!(
            ch.iter()
                .all(|c| c.path.starts_with(&id.to_string()) && c.value.is_null())
        );
    }

    #[test]
    fn items_done_before_joining_stay_out() {
        let mut s = store_with_tasks();
        let (old, new) = (s.items()[2].id, s.items()[0].id);
        s.apply(Action::Finish(old), Utc::now() - Duration::days(30))
            .unwrap();
        let joined = SyncState::new("desk");
        s.apply(Action::Finish(new), Utc::now() + Duration::seconds(1))
            .unwrap();
        let doc = doc_of(&s, joined.since);
        assert!(!doc.contains_key(&format!("{old}/@")));
        assert!(doc.contains_key(&format!("{new}/@")));
    }
}
