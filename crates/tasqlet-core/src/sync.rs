//! Tasqlet's side of the serverless sync (`android/`, `docs/KONZEPT.md` 2): the
//! [`Store`] as a flat [`Doc`] for `tasqlet-sync`, which knows nothing about items.
//!
//! Every field of an item is synced, `checklist` and `resources` per element. `order`, `active`,
//! `last_active` and `on_break` travel too, but after merging they are recomputed, not trusted
//! (A4). Done items finished before the device joined and never synced stay out (A13); whatever the
//! sync knows stays in, however long ago it was finished (T93).

use chrono::{DateTime, Utc};
use serde_json::Value;
use tasqlet_sync::merge::latest;
pub use tasqlet_sync::{
    Batch, Change, Doc, Hlc, KdfParams, Policy, Resolution, Sibling, SyncError, SyncState, Vault,
    VaultKey,
};

use crate::legacy;
use crate::{Id, Item, State, Store};

/// Record holding the fields of the store itself.
pub const STORE_RECORD: &str = "store";
/// Collections of an item merged per element.
pub const COLLECTIONS: [&str; 2] = ["checklist", "resources"];
/// Name of the sync state file beside `items.json` (A17).
pub const STATE_FILE: &str = "sync-state.json";
/// Start of the line before a conflict copy in a note (A20, A22).
pub const CONFLICT_MARK: &str = "--- Konflikt vom ";

/// Whether a note holds a conflict copy the user has not merged yet (T21).
pub fn has_conflict_copy(note: &str) -> bool {
    note.lines()
        .any(|l| l.starts_with(CONFLICT_MARK) && l.trim_end().ends_with(" ---"))
}

/// Path that says whether an item exists.
fn exists_path(id: Id) -> String {
    format!("{id}/{}", tasqlet_sync::doc::EXISTS)
}

/// The store as seen by the sync with this state. Left out is only what was finished before the
/// device joined and what this sync never knew. Leaving out a known item would report it to all
/// devices as deleted (T93): a joining device gets items finished long before it joined.
pub fn doc_of(store: &Store, state: &SyncState) -> Doc {
    doc_where(store, |item| {
        let finished_before = item.state == State::Done
            && item
                .done_at
                .is_some_and(|at| u64::try_from(at.timestamp_millis()).unwrap_or(0) < state.since);
        !finished_before || state.fields.contains_key(&exists_path(item.id))
    })
}

/// The whole store, to compare two devices in tests.
pub fn full_doc(store: &Store) -> Doc {
    doc_where(store, |_| true)
}

fn doc_where(store: &Store, synced: impl Fn(&Item) -> bool) -> Doc {
    let mut doc = Doc::new();
    doc.insert(format!("{STORE_RECORD}/@"), Value::Bool(true));
    doc.insert(
        format!("{STORE_RECORD}/on_break"),
        Value::Bool(store.on_break()),
    );
    for item in store.items().iter().filter(|it| synced(it)) {
        let Ok(Value::Object(fields)) = serde_json::to_value(&**item) else {
            continue; // items always serialize to an object
        };
        tasqlet_sync::doc::add_record(&mut doc, &item.id.to_string(), &fields, &COLLECTIONS);
    }
    doc
}

/// Tasqlet's rules for concurrent values of one field (A4, A14); everything else: the later stamp.
///
/// - `state`: "done" wins against concurrent other states, so a finished item cannot come back
///   through a device that did not know it was finished. A change made after seeing the "done"
///   (reopening) replaces it and is not concurrent to it.
/// - `done_at`: goes with that: a set date wins against a concurrent `null`.
/// - `note`: the latest text is shown; every other non-empty text is appended as a conflict copy,
///   oldest first, so no text is lost.
pub struct TasqletPolicy;

impl Policy for TasqletPolicy {
    fn resolve(&self, path: &str, values: &[Sibling]) -> Resolution {
        let field = path.rsplit('/').next().unwrap_or_default();
        let is_item_field = path.split('/').count() == 2;
        let last_where = |keep: &dyn Fn(&Value) -> bool| {
            values.iter().rposition(|s| keep(&s.value)).map_or_else(
                || latest(values),
                |winner| Resolution {
                    winner,
                    value: None,
                },
            )
        };
        match field {
            "state" if is_item_field => last_where(&|v| v.as_str() == Some("done")),
            "done_at" if is_item_field => last_where(&|v| !v.is_null()),
            "note" if is_item_field => {
                let mut r = latest(values);
                let shown = values[r.winner].value.as_str().unwrap_or_default();
                let mut note = shown.to_owned();
                for s in &values[..r.winner] {
                    let text = s.value.as_str().unwrap_or_default();
                    if !text.trim().is_empty() && text != shown {
                        note = conflict_note(&note, text, &s.at);
                    }
                }
                if note != shown {
                    r.value = Some(Value::String(note));
                }
                r
            }
            _ => latest(values),
        }
    }
}

/// `note` with another text appended as a conflict copy, dated by that text's stamp (UTC, the
/// same text on every device).
fn conflict_note(note: &str, other: &str, other_at: &Hlc) -> String {
    let when = i64::try_from(other_at.wall)
        .ok()
        .and_then(DateTime::<Utc>::from_timestamp_millis)
        .map_or_else(String::new, |t| t.format("%Y-%m-%d %H:%M UTC").to_string());
    let sep = if note.is_empty() { "" } else { "\n\n" };
    format!("{note}{sep}{CONFLICT_MARK}{when} ---\n{other}")
}

/// Merge batches of other devices into `store` and return the result with its invariants
/// restored (A4): the store is turned into a [`Doc`], the batches merged with [`TasqletPolicy`],
/// and the items rebuilt. Items the sync never knew (finished before joining) stay as they are.
/// Of several active items the one activated last stays active, the next one becomes
/// `last_active`; focus and ideas are ordered by `(order, stamp of order, id)` and renumbered. Run
/// [`SyncState::observe`] on the store before, so local changes are known, and after, so the
/// recomputed fields go out as changes too.
///
/// An entry this version cannot read (a newer Tasqlet wrote it) is an error: left out, it would be
/// reported to all devices as deleted. The caller drops `state` then, as after any failed round.
pub fn merge_into(
    store: &Store,
    state: &mut SyncState,
    batches: &[Batch],
) -> Result<Store, SyncError> {
    let mut doc = doc_of(store, state);
    for batch in tasqlet_sync::merge::in_order(batches) {
        state.merge(&mut doc, batch, &TasqletPolicy);
    }
    let records = tasqlet_sync::doc::records(&doc, &COLLECTIONS);
    let on_break = records
        .get(STORE_RECORD)
        .and_then(|r| r.get("on_break"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut items: Vec<Item> = records
        .iter()
        .filter(|(name, _)| name.as_str() != STORE_RECORD)
        .map(|(name, fields)| {
            let mut fields = fields.clone();
            legacy::convert(&mut fields); // a device with an older version may have sent it
            serde_json::from_value(Value::Object(fields)).map_err(|e| {
                SyncError::Format(format!(
                    "entry {name} of a newer Tasqlet ({e}); update this device"
                ))
            })
        })
        .collect::<Result<_, _>>()?;
    // What the sync does not know even now stays as it is. Known but not in the doc is deleted, also
    // on a device that joins again with the item still in its archive.
    items.extend(
        store
            .items()
            .iter()
            .filter(|it| {
                let path = exists_path(it.id);
                !doc.contains_key(&path) && !state.fields.contains_key(&path)
            })
            .map(|it| (**it).clone()),
    );

    let stamp = |id: Id, field: &str| {
        state
            .fields
            .get(&format!("{id}/{field}"))
            .map(|k| k.at.clone())
    };
    // One active item: the one activated last; the runner-up becomes `last_active`.
    let mut active: Vec<(Option<Hlc>, Id)> = items
        .iter()
        .filter(|it| it.active && it.state == State::Focus)
        .map(|it| (stamp(it.id, "active"), it.id))
        .collect();
    if active.len() > 1 {
        active.sort();
        let keep = active.pop().map(|(_, id)| id);
        let runner_up = active.pop().map(|(_, id)| id);
        for it in &mut items {
            if it.active && Some(it.id) != keep {
                it.active = false;
            }
            if runner_up.is_some() {
                it.last_active = Some(it.id) == runner_up;
            }
        }
    }
    // Gap-free order in focus and in the ideas, the same on every device.
    for state in [State::Focus, State::Idea] {
        let mut ordered: Vec<(bool, u32, Option<Hlc>, Id)> = items
            .iter()
            .filter(|it| it.state == state)
            .map(|it| (!it.active, it.order, stamp(it.id, "order"), it.id))
            .collect();
        ordered.sort();
        for (pos, (_, _, _, id)) in ordered.into_iter().enumerate() {
            if let Some(it) = items.iter_mut().find(|it| it.id == id) {
                it.order = u32::try_from(pos).unwrap_or(u32::MAX);
            }
        }
    }
    items.sort_by_key(|it| (it.created_at, it.id));
    Ok(Store::repaired(on_break, items).0)
}

/// After how many own packets a device writes a snapshot (`docs/KONZEPT.md` 2.1).
pub const SNAPSHOT_EVERY: u64 = 200;

/// One sync round: send local changes, merge those of the other devices, send what the merge
/// recomputed, acknowledge, compact. Returns the merged store. Save the store first, then the
/// state ([`SyncState::save`] to [`STATE_FILE`]); if the round fails, keep both as they were.
///
/// The same round in steps is [`Round`]: an app that keeps working while the storage answers
/// merges into its current store in between.
pub fn sync_round(
    store: &Store,
    state: &mut SyncState,
    vault: &Vault<'_>,
) -> Result<Store, SyncError> {
    let mut round = Round::begin(store, state, vault)?;
    let merged = round.merge(store, state)?;
    round.finish(&merged, state, vault)?;
    Ok(merged)
}

/// A sync round in three steps, so that only the middle one, which needs no storage, has to hold
/// the app's data: [`Round::begin`] sends and fetches, [`Round::merge`] merges into the store as
/// it is by then, [`Round::finish`] sends the rest. Save as with [`sync_round`].
///
/// A device whose state has never seen anything joins (A17): it sends nothing first and takes
/// what the storage holds, so that its old copy does not overwrite newer changes of the other
/// devices. What only it has (items the others never saw) goes out after the merge.
pub struct Round {
    batches: Vec<Batch>,
    joining: bool,
    /// Local changes made between [`Round::begin`] and [`Round::merge`], sent in [`Round::finish`].
    meanwhile: Option<Batch>,
}

impl Round {
    /// Send the local changes (unless joining) and fetch those of the other devices.
    pub fn begin(
        store: &Store,
        state: &mut SyncState,
        vault: &Vault<'_>,
    ) -> Result<Self, SyncError> {
        let joining = joins(state);
        if !joining {
            let local = state.observe_batch(&doc_of(store, state));
            vault.push(state, &local)?;
        }
        let batches = vault.pull(state)?.batches;
        readable(&batches)?;
        Ok(Self {
            batches,
            joining,
            meanwhile: None,
        })
    }

    /// Whether this round is the device's first, taking the storage's data as they are.
    pub fn joining(&self) -> bool {
        self.joining
    }

    /// Whether the other devices sent anything.
    pub fn fetched(&self) -> bool {
        !self.batches.is_empty()
    }

    /// Merge the fetched changes into `current`, the store as it is now; it may have changed since
    /// [`Round::begin`]. No storage access. Fails on an entry this version cannot read; nothing
    /// may be saved or sent then.
    pub fn merge(&mut self, current: &Store, state: &mut SyncState) -> Result<Store, SyncError> {
        if !self.joining {
            let meanwhile = state.observe_batch(&doc_of(current, state));
            if !meanwhile.changes.is_empty() {
                self.meanwhile = Some(meanwhile);
            }
        }
        merge_into(current, state, &self.batches)
    }

    /// Send what changed meanwhile and what the merge recomputed, acknowledge, compact.
    pub fn finish(
        self,
        merged: &Store,
        state: &mut SyncState,
        vault: &Vault<'_>,
    ) -> Result<(), SyncError> {
        if let Some(meanwhile) = &self.meanwhile {
            vault.push(state, meanwhile)?;
        }
        let doc = doc_of(merged, state);
        let recomputed = state.observe_batch(&doc);
        vault.push(state, &recomputed)?;
        vault.ack(state)?;
        vault.compact(state, &doc, SNAPSHOT_EVERY)?;
        Ok(())
    }
}

/// Refuse changes with an item state this version does not know (a newer Tasqlet wrote it): the
/// item could not be read, would be dropped here and reported to all devices as deleted.
fn readable(batches: &[Batch]) -> Result<(), SyncError> {
    let states = batches
        .iter()
        .flat_map(|b| &b.changes)
        .filter(|c| c.path.split('/').count() == 2 && c.path.ends_with("/state"))
        .filter_map(|c| c.value.as_str());
    for state in states {
        if !legacy::is_known_state(state) {
            return Err(SyncError::Format(format!(
                "item state {state:?} of a newer Tasqlet; update this device"
            )));
        }
    }
    Ok(())
}

/// A state that has observed, sent and read nothing yet belongs to a device that joins.
fn joins(state: &SyncState) -> bool {
    state.fields.is_empty() && state.seen.is_empty() && state.read.is_empty() && state.sent == 0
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
        s.add(NewItem::new("Water plants"), Target::Focus, now)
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
        state.observe(&doc_of(&app, &state));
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
            Action::SendTo {
                id: ids[3],
                list: List::Focus,
            },
        ];
        for (n, action) in steps.into_iter().enumerate() {
            let now = Utc::now() + Duration::seconds(n as i64);

            app.apply(action.clone(), now)
                .unwrap_or_else(|e| panic!("{action:?}: {e:?}"));
            let in_app = state.observe(&doc_of(&app, &state));

            let mut on_disk = Storage::open(dir.path()).unwrap().load().unwrap().store;
            on_disk.apply(action.clone(), now).unwrap();
            Storage::open(dir.path()).unwrap().save(&on_disk).unwrap();
            let reloaded = Storage::open(dir.path()).unwrap().load().unwrap().store;
            let on_files = files_state.observe(&doc_of(&reloaded, &files_state));

            assert!(!in_app.is_empty(), "{action:?} changed nothing");
            assert_eq!(pairs(&in_app), pairs(&on_files), "{action:?}");
        }
    }

    #[test]
    fn checklist_items_are_elements_with_position() {
        let s = store_with_tasks();
        let item = &s.items()[0];
        let doc = full_doc(&s);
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
        state.observe(&doc_of(&s, &state));
        let id = s.items()[3].id;
        s.delete(id).unwrap();
        let ch = state.observe(&doc_of(&s, &state));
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
        let doc = doc_of(&s, &joined);
        assert!(!doc.contains_key(&format!("{old}/@")));
        assert!(doc.contains_key(&format!("{new}/@")));
    }

    // ---- merging (T12) --------------------------------------------------------------------

    use crate::store::List;

    /// A simulated device: its store and sync state.
    struct Device {
        store: Store,
        state: SyncState,
    }

    impl Device {
        fn new(name: &str, store: Store) -> Self {
            Self {
                store,
                state: SyncState::new(name),
            }
        }

        /// Changes since the last call, as a batch to send.
        fn send(&mut self) -> Batch {
            self.state.observe_batch(&doc_of(&self.store, &self.state))
        }

        /// Merge batches. Everything local must have been sent before, as [`Round`] does: what is
        /// observed here would never reach the other device.
        fn receive(&mut self, batches: &[Batch]) {
            let unsent = self.state.observe(&doc_of(&self.store, &self.state));
            let joining = self.state.seen.is_empty(); // sends nothing first (A17)
            assert!(joining || unsent.is_empty(), "send first: {unsent:?}");
            self.store = merge_into(&self.store, &mut self.state, batches).expect("readable");
            self.store
                .check_invariants()
                .expect("invariants after merge");
        }

        fn act(&mut self, action: Action) {
            self.store.apply(action, Utc::now()).unwrap();
        }

        fn item(&self, id: Id) -> Option<&Item> {
            self.store.get(id)
        }
    }

    /// Desktop with tasks, phone that joined and got everything.
    fn desk_and_phone() -> (Device, Device) {
        let mut desk = Device::new("desk", store_with_tasks());
        let mut phone = Device::new("phone", Store::new());
        let first = desk.send();
        phone.receive(&[first]);
        phone.send();
        (desk, phone)
    }

    /// Exchange in both directions, then once more so recomputed fields settle.
    fn exchange(a: &mut Device, b: &mut Device) {
        for _ in 0..2 {
            let (from_a, from_b) = (a.send(), b.send());
            a.receive(&[from_b]);
            b.receive(&[from_a]);
        }
    }

    fn assert_same(a: &Device, b: &Device) {
        assert_eq!(full_doc(&a.store), full_doc(&b.store));
    }

    /// The three marks of D58 travel like every field and settle without endless changes.
    #[test]
    fn waiting_set_aside_and_started_marks_travel_and_settle() {
        let (mut desk, mut phone) = desk_and_phone();
        let ids: Vec<Id> = desk
            .store
            .list(State::Focus)
            .iter()
            .map(|it| it.id)
            .collect();
        desk.act(Action::Start(ids[0]));
        desk.act(Action::SetWaiting {
            id: ids[1],
            waiting: true,
        });
        desk.act(Action::SendTo {
            id: ids[2],
            list: crate::List::Idea,
        });
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert!(phone.item(ids[0]).unwrap().started_at.is_some());
        assert!(phone.item(ids[1]).unwrap().waiting_since.is_some());
        assert!(phone.item(ids[2]).unwrap().parked_at.is_some());
        assert!(desk.send().changes.is_empty() && phone.send().changes.is_empty());
        // The phone lifts one and takes the other into focus; the desktop follows.
        phone.act(Action::SetWaiting {
            id: ids[1],
            waiting: false,
        });
        phone.act(Action::Unpark(ids[2]));
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert!(desk.item(ids[1]).unwrap().waiting_since.is_none());
        assert!(desk.item(ids[2]).unwrap().parked_at.is_none());
    }

    /// A device keeps what it cannot read, and does not tell the others it was deleted (D58).
    #[test]
    fn fields_of_a_newer_version_are_kept_and_not_reported_as_deleted() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[0].id;
        let mut items: Vec<Item> = desk.store.items().iter().map(|it| (**it).clone()).collect();
        items
            .iter_mut()
            .find(|it| it.id == id)
            .unwrap()
            .extra
            .insert("from_the_future".into(), serde_json::json!("x"));
        desk.store = Store::repaired(false, items).0;
        exchange(&mut desk, &mut phone);
        assert_eq!(phone.item(id).unwrap().extra["from_the_future"], "x");
        assert_same(&desk, &phone);
        let sent = phone.send();
        assert!(sent.changes.is_empty(), "nothing reported: {sent:?}");
    }

    /// Why 2.15 raises the devices together: a version that does not know the marks takes them
    /// off the item when it writes, and the sync passes that on as a deletion.
    #[test]
    fn a_version_without_the_marks_would_delete_them_on_every_device() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.list(State::Focus)[1].id;
        desk.act(Action::SetWaiting { id, waiting: true });
        exchange(&mut desk, &mut phone);
        // The phone stands in for an older version: what it cannot read is gone from its items.
        let items: Vec<Item> = phone
            .store
            .items()
            .iter()
            .map(|it| {
                let mut it = (**it).clone();
                it.waiting_since = None;
                it.parked_at = None;
                it.started_at = None;
                it.extra.clear();
                it
            })
            .collect();
        phone.store = Store::repaired(false, items).0;
        let sent = phone.send();
        assert!(
            sent.changes
                .iter()
                .any(|c| c.path == format!("{id}/waiting_since") && c.value.is_null()),
            "the loss is reported as a deletion: {sent:?}"
        );
    }

    #[test]
    fn a_joining_device_gets_everything() {
        let (desk, phone) = desk_and_phone();
        assert_same(&desk, &phone);
        assert_eq!(phone.store.items().len(), 5);
    }

    #[test]
    fn done_wins_against_a_concurrent_move() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[1].id;
        desk.act(Action::Finish(id));
        phone.act(Action::SendTo {
            id,
            list: List::Idea,
        });
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert_eq!(desk.item(id).unwrap().state, State::Done);
        assert!(desk.item(id).unwrap().done_at.is_some());
    }

    #[test]
    fn reopening_after_seeing_done_wins() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[1].id;
        desk.act(Action::Finish(id));
        exchange(&mut desk, &mut phone);
        assert_eq!(phone.item(id).unwrap().state, State::Done);
        phone.act(Action::SendTo {
            id,
            list: List::Focus,
        });
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert_eq!(desk.item(id).unwrap().state, State::Focus);
        assert_eq!(desk.item(id).unwrap().done_at, None);
    }

    /// Found by the property test (T14): the desktop must not lose its concurrent move just
    /// because it merged the phone's intermediate "done" before the phone's reopening.
    #[test]
    fn a_move_concurrent_with_finish_and_reopen_converges() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[1].id;
        phone.act(Action::Finish(id));
        let finished = phone.send();
        phone.act(Action::SendTo {
            id,
            list: List::Focus,
        });
        let reopened = phone.send();
        desk.act(Action::SendTo {
            id,
            list: List::Idea,
        });
        let moved = desk.send();
        desk.receive(&[finished]); // desk sees the intermediate "done" first
        let recomputed = desk.send(); // e.g. "set aside", cleared by the "done"
        desk.receive(&[reopened]);
        phone.receive(&[moved, recomputed]);
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        // The reopening knew the finish and replaced it; the move is concurrent to the reopening,
        // so the later of the two wins and the item is not done.
        let state = desk.item(id).unwrap().state;
        assert!(matches!(state, State::Focus | State::Idea), "{state:?}");
    }

    #[test]
    fn concurrent_notes_keep_both_texts() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[0].id;
        desk.act(Action::SetNote {
            id,
            note: "desk text".into(),
        });
        phone.act(Action::SetNote {
            id,
            note: "phone text".into(),
        });
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        let note = &desk.item(id).unwrap().note;
        assert!(
            note.contains("desk text") && note.contains("phone text"),
            "{note}"
        );
        assert!(note.contains("--- Konflikt vom "), "{note}");
        assert!(has_conflict_copy(note), "{note}");
        assert!(!has_conflict_copy("--- Konflikt vom ohne Ende"));
    }

    #[test]
    fn two_devices_starting_different_tasks_end_with_one_active() {
        let (mut desk, mut phone) = desk_and_phone();
        let (a, b) = (desk.store.items()[1].id, desk.store.items()[4].id);
        desk.act(Action::Start(a));
        phone.act(Action::Start(b));
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        let active: Vec<_> = desk
            .store
            .items()
            .iter()
            .filter(|i| i.active)
            .map(|i| i.id)
            .collect();
        assert_eq!(active, [b], "the later start wins");
        assert!(desk.item(a).unwrap().last_active);
    }

    #[test]
    fn tasks_added_on_both_devices_are_all_kept_in_one_gap_free_order() {
        let (mut desk, mut phone) = desk_and_phone();
        desk.store
            .add(NewItem::new("desk new"), Target::Focus, Utc::now())
            .unwrap();
        phone
            .store
            .add(NewItem::new("phone new"), Target::Focus, Utc::now())
            .unwrap();
        phone
            .store
            .add(NewItem::new("phone idea"), Target::Idea, Utc::now())
            .unwrap();
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert_eq!(desk.store.items().len(), 8);
        assert_eq!(desk.store.list(State::Focus).len(), 6);
    }

    #[test]
    fn checklist_items_added_on_both_devices_are_all_kept() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[0].id;
        desk.act(Action::AddCheck {
            id,
            text: "from desk".into(),
        });
        phone.act(Action::AddCheck {
            id,
            text: "from phone".into(),
        });
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        let texts: Vec<_> = desk
            .item(id)
            .unwrap()
            .checklist
            .iter()
            .map(|c| c.text.clone())
            .collect();
        assert_eq!(texts.len(), 4);
        assert!(texts.contains(&"from desk".into()) && texts.contains(&"from phone".into()));
    }

    #[test]
    fn a_deletion_reaches_the_other_device_and_stays() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        let mut desk = Device::new("desk", store_with_tasks());
        let mut phone = Device::new("phone", Store::new());
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();

        let id = desk.store.items()[3].id;
        desk.act(Action::Delete(id));
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        assert!(phone.item(id).is_none());
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        assert!(desk.item(id).is_none());
        assert_same(&desk, &phone);
    }

    #[test]
    fn deleting_wins_against_a_concurrent_edit() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[3].id;
        desk.store.delete(id).unwrap();
        phone.act(Action::Rename {
            id,
            title: "renamed later".into(),
        });
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert!(desk.item(id).is_none());
    }

    /// T93: the tasks finished between the desktop's joining and the phone's reach the phone. They are
    /// older than the phone's joining, and still must not go out as deleted.
    #[test]
    fn items_finished_before_another_device_joined_stay_on_all_devices() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        let mut desk = Device::new("desk", store_with_tasks());
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        let id = desk.store.items()[1].id;
        desk.act(Action::Finish(id));
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));

        let mut phone = Device::new("phone", Store::new());
        for _ in 0..2 {
            phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
            assert_eq!(phone.item(id).unwrap().state, State::Done);
            desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
            assert_eq!(desk.item(id).unwrap().state, State::Done);
        }
        assert_same(&desk, &phone);
    }

    /// T93: a device that lost its sync state joins again with its archive: what the storage knows
    /// stays on all devices, what was deleted meanwhile goes, what was never synced stays here.
    #[test]
    fn finished_items_survive_joining_again() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        let mut store = store_with_tasks();
        let ids: Vec<Id> = store.items().iter().map(|it| it.id).collect();
        let (private, kept, dropped) = (ids[0], ids[1], ids[2]);
        store
            .apply(Action::Finish(private), Utc::now() - Duration::days(30))
            .unwrap();
        let mut desk = Device::new("desk", store);
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        desk.act(Action::Finish(kept));
        desk.act(Action::Finish(dropped));
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        let mut phone = Device::new("phone", Store::new());
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        phone.act(Action::Delete(dropped));
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));

        desk.state = SyncState::new("desk-again");
        for _ in 0..2 {
            desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
            phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
            for d in [&desk, &phone] {
                assert_eq!(d.item(kept).unwrap().state, State::Done);
                assert!(d.item(dropped).is_none(), "deleted stays deleted");
                d.store.check_invariants().unwrap();
            }
            assert!(desk.item(private).is_some());
            assert!(phone.item(private).is_none());
        }
    }

    /// D78: clearing old finished items reaches the other devices, also one that joins again with
    /// them in its archive, and undoing it after a sync brings them back everywhere.
    #[test]
    fn cleared_items_go_on_all_devices_and_undo_brings_them_back() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        let mut desk = Device::new("desk", store_with_tasks());
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        let id = desk.store.items()[1].id;
        desk.act(Action::Finish(id));
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        let mut phone = Device::new("phone", Store::new());
        let mut third = Device::new("third", Store::new());
        for d in [&mut phone, &mut third] {
            d.store = sync_round(&d.store, &mut d.state, &vault).unwrap();
            assert!(d.item(id).is_some());
        }

        let before_clearing = phone.store.clone();
        phone.act(Action::ClearDone {
            before: Utc::now() + Duration::seconds(1),
        });
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        third.state = SyncState::new("third-again");
        for _ in 0..2 {
            for d in [&mut desk, &mut third, &mut phone] {
                d.store = sync_round(&d.store, &mut d.state, &vault).unwrap();
                assert!(d.item(id).is_none());
            }
        }

        phone.store = before_clearing;
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        for d in [&mut desk, &mut third] {
            d.store = sync_round(&d.store, &mut d.state, &vault).unwrap();
            assert_eq!(d.item(id).unwrap().state, State::Done);
        }
        assert_same(&desk, &phone);
    }

    /// A device that joins gets the packets of all devices at once: a task finished on one and reopened
    /// on another is open there too, and a note changed in turns holds no conflict copy.
    #[test]
    fn a_joining_device_follows_the_order_of_the_changes() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        // By name, "desk" is read before "phone".
        let mut phone = Device::new("phone", store_with_tasks());
        let mut desk = Device::new("desk", Store::new());
        let id = phone.store.items()[1].id;
        let note = |note: &str| Action::SetNote {
            id,
            note: note.into(),
        };
        phone.act(note("first"));
        phone.act(Action::Finish(id));
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        desk.act(Action::Start(id));
        desk.act(note("second"));
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();

        let mut late = Device::new("late", Store::new());
        late.store = sync_round(&late.store, &mut late.state, &vault).unwrap();
        assert_same(&desk, &late);
        assert_eq!(late.item(id).unwrap().state, State::Focus);
        assert_eq!(late.item(id).unwrap().note, "second");
    }

    /// T93: a device that reported finished items as deleted while still holding them (the
    /// error before T93) brings them back with its next round.
    #[test]
    fn a_device_still_holding_a_wrongly_deleted_item_brings_it_back() {
        let (mut desk, mut phone) = desk_and_phone();
        let id = desk.store.items()[1].id;
        desk.act(Action::Finish(id));
        exchange(&mut desk, &mut phone);
        let mut without = phone.store.clone();
        without.delete(id).unwrap();
        let wrong = phone.state.observe_batch(&full_doc(&without));
        desk.receive(&[wrong]);
        assert!(desk.item(id).is_none());
        exchange(&mut desk, &mut phone);
        assert_eq!(desk.item(id).unwrap().state, State::Done);
        assert_same(&desk, &phone);
    }

    #[test]
    fn items_finished_before_joining_stay_on_the_desktop() {
        let mut store = store_with_tasks();
        let old = store.items()[2].id;
        store
            .apply(Action::Finish(old), Utc::now() - Duration::days(30))
            .unwrap();
        let mut desk = Device::new("desk", store);
        let mut phone = Device::new("phone", Store::new());
        let first = desk.send();
        phone.receive(&[first]);
        exchange(&mut desk, &mut phone);
        assert!(phone.item(old).is_none());
        assert_eq!(desk.item(old).unwrap().state, State::Done);
    }

    // ---- through an encrypted vault (T13) -------------------------------------------------

    #[test]
    fn desktop_and_phone_sync_through_an_encrypted_folder() {
        use tasqlet_sync::folder::FolderTransport;
        let dir = tempfile::tempdir().unwrap();
        let folder = FolderTransport::open(dir.path()).unwrap();
        let fast = KdfParams {
            memory_kib: 64,
            passes: 1,
        };
        let desk_vault = Vault::create(&folder, "passphrase", fast).unwrap();
        let phone_vault = Vault::with_key(&folder, desk_vault.key().clone()).unwrap();

        let mut desk = Device::new("desk", store_with_tasks());
        let mut phone = Device::new("phone", Store::new());
        desk.store = sync_round(&desk.store, &mut desk.state, &desk_vault).unwrap();
        phone.store = sync_round(&phone.store, &mut phone.state, &phone_vault).unwrap();
        assert_same(&desk, &phone);

        let id = phone.store.items()[1].id;
        phone.act(Action::Finish(id));
        desk.act(Action::SetNote {
            id,
            note: "while the phone finished it".into(),
        });
        for _ in 0..2 {
            phone.store = sync_round(&phone.store, &mut phone.state, &phone_vault).unwrap();
            desk.store = sync_round(&desk.store, &mut desk.state, &desk_vault).unwrap();
        }
        assert_same(&desk, &phone);
        assert_eq!(desk.item(id).unwrap().state, State::Done);
        assert_eq!(desk.item(id).unwrap().note, "while the phone finished it");
        desk.store.check_invariants().unwrap();
    }

    fn folder_vaults(dir: &std::path::Path) -> tasqlet_sync::folder::FolderTransport {
        tasqlet_sync::folder::FolderTransport::open(dir).unwrap()
    }

    fn fast() -> KdfParams {
        KdfParams {
            memory_kib: 64,
            passes: 1,
        }
    }

    /// T34, A17: a device with an old copy of the data joins; it takes the newer state of the
    /// storage instead of sending its old values, and what only it has goes out after the merge.
    #[test]
    fn a_device_with_an_old_copy_joins_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();

        let mut desk = Device::new("desk", store_with_tasks());
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        let old_copy = desk.store.clone();
        let id = desk.store.items()[0].id;
        desk.act(Action::Rename {
            id,
            title: "Write the final report".into(),
        });
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();

        let mut second = Device::new("second", old_copy);
        let only_here = NewItem::new("Only on the second desktop");
        let only_id = only_here.id;
        second
            .store
            .add(only_here, Target::Idea, Utc::now())
            .unwrap();
        let mut round = Round::begin(&second.store, &mut second.state, &vault).unwrap();
        assert!(round.joining());
        second.store = round.merge(&second.store, &mut second.state).unwrap();
        round
            .finish(&second.store, &mut second.state, &vault)
            .unwrap();
        assert_eq!(second.item(id).unwrap().title, "Write the final report");

        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        assert!(desk.item(only_id).is_some());
        second.store = sync_round(&second.store, &mut second.state, &vault).unwrap();
        assert_same(&desk, &second);
        second.store.check_invariants().unwrap();
    }

    /// T34: a change made while the round waits for the storage is merged in and sent, not lost.
    #[test]
    fn a_change_during_the_round_is_kept_and_sent() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        let mut desk = Device::new("desk", store_with_tasks());
        let mut phone = Device::new("phone", Store::new());
        desk.store = sync_round(&desk.store, &mut desk.state, &vault).unwrap();
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();

        let id = desk.store.items()[1].id;
        phone.act(Action::SetNote {
            id,
            note: "from the phone".into(),
        });
        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();

        let mut round = Round::begin(&desk.store, &mut desk.state, &vault).unwrap();
        assert!(!round.joining());
        assert!(round.fetched());
        desk.act(Action::Rename {
            id,
            title: "Renamed meanwhile".into(),
        });
        desk.store = round.merge(&desk.store, &mut desk.state).unwrap();
        round.finish(&desk.store, &mut desk.state, &vault).unwrap();
        assert_eq!(desk.item(id).unwrap().title, "Renamed meanwhile");
        assert_eq!(desk.item(id).unwrap().note, "from the phone");

        phone.store = sync_round(&phone.store, &mut phone.state, &vault).unwrap();
        assert_eq!(phone.item(id).unwrap().title, "Renamed meanwhile");
        assert_same(&desk, &phone);
    }

    // ---- devices with a version up to 0.6 (D53) -------------------------------------------

    /// What an old device sends: the fields of the item `id` in one of the states now gone.
    fn old_fields(id: Id, title: &str, state: &str, order: u32, person: Option<&str>) -> Doc {
        let mut doc = Doc::new();
        let now = Utc::now();
        let fields = serde_json::json!({
            "id": id, "title": title, "state": state, "active": false, "last_active": false,
            "order": order, "note": "", "checklist": [], "resources": [], "date": null,
            "delegated_to": person, "delegated_at": person.map(|_| now), "tags": [],
            "created_at": now, "updated_at": now, "done_at": null,
        });
        let fields = fields.as_object().unwrap();
        tasqlet_sync::doc::add_record(&mut doc, &id.to_string(), fields, &COLLECTIONS);
        doc
    }

    fn focus_titles(d: &Device) -> Vec<String> {
        let list = d.store.list(State::Focus);
        list.iter().map(|it| it.title.clone()).collect()
    }

    #[test]
    fn entries_of_an_old_device_join_the_end_of_focus_and_are_never_deleted() {
        let (mut desk, mut phone) = desk_and_phone();
        let (small, handed) = (Id::generate(), Id::generate());
        // The old device knows everything so far and adds two entries.
        let mut old = SyncState::new("old");
        let mut old_doc = Doc::new();
        let all = Batch {
            changes: SyncState::new("desk").observe(&full_doc(&desk.store)),
            ..desk.send()
        };
        old.merge(&mut old_doc, &all, &TasqletPolicy);
        old.observe(&old_doc);
        old_doc.extend(old_fields(small, "Small", "intermezzo", 0, None));
        old_doc.extend(old_fields(handed, "Handed", "delegated", 0, Some("Jonas")));
        let batch = old.observe_batch(&old_doc);

        desk.receive(std::slice::from_ref(&batch));
        phone.receive(&[batch]);
        let before = ["Write report", "Call Anna", "Water plants", "Book train"];
        let mut expected: Vec<String> = before.map(String::from).to_vec();
        expected.extend(["Small".to_string(), "Handed".to_string()]);
        assert_eq!(focus_titles(&desk), expected);
        assert_eq!(desk.item(handed).unwrap().note, "Delegiert an Jonas");

        // Both converted it on their own: that settles without conflict or endless changes.
        let sent = desk.send();
        assert!(
            sent.changes
                .iter()
                .all(|c| !c.path.ends_with("/@") || !c.value.is_null()),
            "nothing reported as deleted: {sent:?}"
        );
        let converted = phone.send();
        phone.receive(std::slice::from_ref(&sent));
        desk.receive(&[converted]);
        exchange(&mut desk, &mut phone);
        assert_same(&desk, &phone);
        assert_eq!(focus_titles(&phone), expected);
        assert_eq!(phone.item(handed).unwrap().note, "Delegiert an Jonas");
        assert!(desk.send().changes.is_empty() && phone.send().changes.is_empty());

        // The old device gets states it knows.
        old.merge(&mut old_doc, &sent, &TasqletPolicy);
        assert_eq!(old_doc[&format!("{small}/state")], "focus");
        assert_eq!(old_doc[&format!("{handed}/state")], "focus");
        assert!(!old_doc.contains_key(&format!("{handed}/delegated_to")));
    }

    #[test]
    fn a_state_of_a_newer_version_stops_the_round_instead_of_deleting() {
        let dir = tempfile::tempdir().unwrap();
        let folder = folder_vaults(dir.path());
        let vault = Vault::create(&folder, "passphrase", fast()).unwrap();
        let mut newer = SyncState::new("newer");
        let batch = newer.observe_batch(&old_fields(Id::generate(), "X", "someday", 0, None));
        vault.push(&mut newer, &batch).unwrap();
        let mut desk = Device::new("desk", store_with_tasks());
        let result = sync_round(&desk.store, &mut desk.state, &vault);
        assert!(matches!(result, Err(SyncError::Format(_))), "{result:?}");
    }

    /// A batch of a newer device: the entry `id` with one step and one link, each changed by `edit`.
    fn newer_entry(id: Id, edit: impl FnOnce(&mut Value)) -> Batch {
        let now = Utc::now();
        let mut fields = serde_json::json!({
            "id": id, "title": "From the future", "state": "focus", "active": false,
            "last_active": false, "order": 9, "note": "", "date": null, "tags": [],
            "checklist": [{"id": Id::generate(), "text": "Step", "done": false}],
            "resources": [{"id": Id::generate(), "type": "url", "target": "https://example.org",
                "label": null, "used_at": null}],
            "created_at": now, "updated_at": now, "done_at": null,
        });
        edit(&mut fields);
        let mut doc = Doc::new();
        let fields = fields.as_object().unwrap();
        tasqlet_sync::doc::add_record(&mut doc, &id.to_string(), fields, &COLLECTIONS);
        SyncState::new("newer").observe_batch(&doc)
    }

    #[test]
    fn unknown_fields_of_steps_and_links_are_kept_and_not_reported_as_changed() {
        let (mut desk, _) = desk_and_phone();
        let id = Id::generate();
        let batch = newer_entry(id, |f| {
            f["checklist"][0]["due"] = "soon".into();
            f["resources"][0]["pinned"] = true.into();
        });
        desk.receive(&[batch]);
        let item = desk.item(id).unwrap();
        assert_eq!(item.checklist[0].extra["due"], "soon");
        assert_eq!(item.resources[0].extra["pinned"], true);
        let sent = desk.send();
        assert!(
            sent.changes
                .iter()
                .all(|c| !c.path.ends_with("/due") && !c.path.ends_with("/pinned")),
            "the unknown fields are neither cleared nor rewritten: {sent:?}"
        );
    }

    #[test]
    fn an_unreadable_entry_of_a_newer_version_stops_the_merge_instead_of_deleting() {
        let (mut desk, _) = desk_and_phone();
        let batch = newer_entry(Id::generate(), |f| {
            f["resources"][0]["type"] = "calendar".into();
        });
        let before = desk.store.clone();
        let result = merge_into(&desk.store, &mut desk.state, &[batch]);
        assert!(matches!(result, Err(SyncError::Format(_))), "{result:?}");
        assert_eq!(desk.store, before);
    }
}
