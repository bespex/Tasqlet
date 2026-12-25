//! Property test (roadmap T14 in `android/`): two devices act and sync through an
//! encrypted folder in any interleaving. Afterwards both hold the same valid data, and another
//! round changes nothing. A device may lose its sync state and join again at any time; whatever
//! nobody deleted is then still there (T93).

use std::collections::HashSet;

use chrono::{Duration, Utc};
use proptest::prelude::*;
use tasqlet_core::sync::{KdfParams, SyncState, Vault, doc_of, sync_round};
use tasqlet_core::{Action, Id, List, NewItem, State, Store, Target};
use tasqlet_sync::folder::FolderTransport;

#[derive(Debug, Clone)]
enum Step {
    Add(String, u8),
    Start(usize),
    ToNext(usize),
    MoveBy(usize, i32),
    Finish(usize),
    SplitRest(usize),
    SetWaiting(usize, bool),
    Unpark(usize),
    SendTo(usize, u8),
    Rename(usize, String),
    SetNote(usize, String),
    AddCheck(usize, String),
    ToggleCheck(usize, usize),
    Delete(usize),
    ClearDone,
    Pause,
    Resume,
}

#[derive(Debug, Clone)]
enum Op {
    Act(bool, Step),
    Sync(bool),
    /// Lose the sync state and join again with the data as they are.
    Rejoin(bool),
}

fn step() -> impl Strategy<Value = Step> {
    let i = any::<usize>();
    prop_oneof![
        4 => ("[a-d]{1,3}", 0u8..3).prop_map(|(t, g)| Step::Add(t, g)),
        3 => i.prop_map(Step::Start),
        1 => i.prop_map(Step::ToNext),
        2 => (i, -2i32..=2).prop_map(|(i, d)| Step::MoveBy(i, d)),
        3 => i.prop_map(Step::Finish),
        2 => i.prop_map(Step::SplitRest),
        2 => (i, any::<bool>()).prop_map(|(i, w)| Step::SetWaiting(i, w)),
        1 => i.prop_map(Step::Unpark),
        2 => (i, 0u8..2).prop_map(|(i, l)| Step::SendTo(i, l)),
        2 => (i, "[x-z]{1,3}").prop_map(|(i, t)| Step::Rename(i, t)),
        3 => (i, "[p-r ]{0,5}").prop_map(|(i, n)| Step::SetNote(i, n)),
        2 => (i, "[k-m]{1,2}").prop_map(|(i, t)| Step::AddCheck(i, t)),
        2 => (i, any::<usize>()).prop_map(|(i, c)| Step::ToggleCheck(i, c)),
        1 => i.prop_map(Step::Delete),
        1 => Just(Step::ClearDone),
        1 => Just(Step::Pause),
        1 => Just(Step::Resume),
    ]
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        12 => (any::<bool>(), step()).prop_map(|(d, s)| Op::Act(d, s)),
        4 => any::<bool>().prop_map(Op::Sync),
        1 => any::<bool>().prop_map(Op::Rejoin),
    ]
}

struct Device {
    store: Store,
    state: SyncState,
}

fn act(store: &mut Store, step: Step) {
    let ids: Vec<Id> = store.items().iter().map(|it| it.id).collect();
    let pick = |i: usize| ids.get(i % ids.len().max(1)).copied();
    // The real time: what is finished lies before a later joining.
    let now = Utc::now();
    let action = match step {
        Step::Add(title, target) => {
            let target = match target {
                0 => Target::Now,
                1 => Target::Focus,
                _ => Target::Idea,
            };
            Some(Action::Add {
                item: NewItem::new(title),
                target,
            })
        }
        Step::Start(i) => pick(i).map(Action::Start),
        Step::ToNext(i) => pick(i).map(Action::ToNext),
        Step::MoveBy(i, delta) => pick(i).map(|id| Action::MoveBy { id, delta }),
        Step::Finish(i) => pick(i).map(Action::Finish),
        Step::SplitRest(i) => pick(i).map(|id| Action::SplitRest {
            id,
            note: "rest".into(),
        }),
        Step::SetWaiting(i, waiting) => pick(i).map(|id| Action::SetWaiting { id, waiting }),
        Step::Unpark(i) => pick(i).map(Action::Unpark),
        Step::SendTo(i, l) => {
            let list = [List::Focus, List::Idea][l as usize];
            pick(i).map(|id| Action::SendTo { id, list })
        }
        Step::Rename(i, title) => pick(i).map(|id| Action::Rename { id, title }),
        Step::SetNote(i, note) => pick(i).map(|id| Action::SetNote { id, note }),
        Step::AddCheck(i, text) => pick(i).map(|id| Action::AddCheck { id, text }),
        Step::ToggleCheck(i, c) => pick(i).and_then(|id| {
            let list = &store.get(id)?.checklist;
            let check = list.get(c % list.len().max(1))?.id;
            Some(Action::ToggleCheck { id, check })
        }),
        Step::Delete(i) => {
            if let Some(id) = pick(i) {
                let _ = store.delete(id);
            }
            None
        }
        Step::ClearDone => Some(Action::ClearDone {
            before: now - Duration::milliseconds(2),
        }),
        Step::Pause => Some(Action::Pause),
        Step::Resume => Some(Action::Resume),
    };
    if let Some(action) = action {
        let _ = store.apply(action, now); // a refused action changes nothing
    }
}

fn round(dev: &mut Device, vault: &Vault<'_>) -> Result<(), TestCaseError> {
    dev.store = sync_round(&dev.store, &mut dev.state, vault)
        .map_err(|e| TestCaseError::fail(format!("sync failed: {e}")))?;
    dev.store
        .check_invariants()
        .map_err(|v| TestCaseError::fail(format!("{v} after sync on {}", dev.state.device())))?;
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn any_interleaving_of_actions_and_syncs_converges(ops in prop::collection::vec(op(), 1..60)) {
        let dir = tempfile::tempdir().unwrap();
        let folder = FolderTransport::open(dir.path()).unwrap();
        let vault = Vault::create(&folder, "pw", KdfParams { memory_kib: 64, passes: 1 }).unwrap();
        let mut devs = [
            Device { store: Store::new(), state: SyncState::new("desk") },
            Device { store: Store::new(), state: SyncState::new("phone") },
        ];
        let ids = |d: &Device| d.store.items().iter().map(|it| it.id).collect::<HashSet<Id>>();
        let (mut created, mut deleted) = (HashSet::new(), HashSet::new());
        for (n, op) in ops.into_iter().enumerate() {
            match op {
                Op::Act(d, step) => {
                    let dev = &mut devs[usize::from(d)];
                    let before = ids(dev);
                    act(&mut dev.store, step);
                    let after = ids(dev);
                    created.extend(after.difference(&before).copied());
                    deleted.extend(before.difference(&after).copied());
                }
                Op::Sync(d) => round(&mut devs[usize::from(d)], &vault)?,
                Op::Rejoin(d) => devs[usize::from(d)].state = SyncState::new(format!("again-{n}")),
            }
        }
        // Settle: alternate until nothing moves.
        for _ in 0..3 {
            for d in &mut devs {
                round(d, &vault)?;
            }
        }
        // Finished before joining and never synced: only on its own device (A13), but there.
        prop_assert_eq!(
            doc_of(&devs[0].store, &devs[0].state),
            doc_of(&devs[1].store, &devs[1].state),
            "devices differ"
        );
        let (here, there) = (ids(&devs[0]), ids(&devs[1]));
        for id in created.difference(&deleted) {
            prop_assert!(here.contains(id) || there.contains(id), "{id} is lost");
        }
        prop_assert!(devs[0].store.items().iter().all(|it| it.state != State::Done || it.done_at.is_some()));
        for d in &mut devs {
            let pending = d.state.observe(&doc_of(&d.store, &d.state));
            prop_assert!(pending.is_empty(), "still changing: {:?}", pending);
        }
    }
}
