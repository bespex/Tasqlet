//! All items plus the global break flag, with the transitions of `docs/KONZEPT.md` 2.4 and the
//! invariants of 2.3.
//!
//! Every transition first checks whether it applies and only then changes anything, so an `Err`
//! always leaves the store as it was. After each change the ordered lists are renumbered.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};

use crate::markdown::{match_checklist, parse_list, title_from_content};
use crate::model::{ChecklistItem, Id, Item, NewItem, NewResource, Resource, State, Target};

/// A change to the store, as the interface asks for it. Every action is undoable
/// (see [`crate::Session`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Capture a new item.
    Add { item: NewItem, target: Target },
    /// "In den Fokus nehmen": make the item active on #1.
    Start(Id),
    /// "Als Nächstes": put the item on #2, the current work stays.
    ToNext(Id),
    /// "Verschieben": move a focus item within #2 … n by `delta` places.
    MoveBy { id: Id, delta: i32 },
    /// "Erledigt".
    Finish(Id),
    /// Mark a focus task as waiting ("wartet"), or lift the mark (D58). Marking sends it to the end of
    /// "Danach"; the next task stands as "Bereit".
    SetWaiting { id: Id, waiting: bool },
    /// "Ist noch eine Idee": a set-aside task becomes an ordinary idea (D58).
    Unpark(Id),
    /// The open steps of a finished item become a new task at the end of "Danach" (D56).
    /// `note` points back to it ("Rest von ‹Titel›"), worded by the interface in its language.
    SplitRest { id: Id, note: String },
    /// "Ans Ende von Danach", "Zu Ideen": to the end of the given list.
    SendTo { id: Id, list: List },
    /// Start the coffee break.
    Pause,
    /// End the break and go on with the same task.
    Resume,
    /// "Zurück in die Queue", "Zurückstellen": a focus item or an idea goes to the end of its list; a
    /// focus item is no longer active.
    ToBack(Id),
    /// "In den Fokus nehmen" for an idea: it goes to the top of the ideas and stays an idea.
    ToFront(Id),
    /// Change the title.
    Rename { id: Id, title: String },
    /// Replace the note (autosave, see [`Session::edit`](crate::Session::edit)).
    SetNote { id: Id, note: String },
    /// Add a step to the checklist.
    AddCheck { id: Id, text: String },
    /// Tick or untick a step.
    ToggleCheck { id: Id, check: Id },
    /// Change the wording of a step.
    RenameCheck { id: Id, check: Id, text: String },
    /// Take a step off the checklist.
    RemoveCheck { id: Id, check: Id },
    /// Replace the whole list by the lines of a text (`docs/INHALT.md` 3.2): each line keeps the id of the step it
    /// stands for, so sync and ticks follow the steps. One action, one undo step.
    SetChecklist { id: Id, text: String },
    /// Move a step by `delta` places within the checklist.
    MoveCheck { id: Id, check: Id, delta: i32 },
    /// Note a date, or clear it. Only noted, never evaluated (D2).
    SetDate { id: Id, date: Option<NaiveDate> },
    /// Attach a link, file or mail; the kind is derived from the text.
    AddResource { id: Id, target: String },
    /// A brainstorm thought: a link, file or mail becomes a resource, anything else a point of the list.
    Brainstorm { id: Id, text: String },
    /// Take a resource off an item.
    RemoveResource { id: Id, resource: Id },
    /// Move a resource by `delta` places; the order is what is shown and what `Alt+n` follows.
    MoveResource { id: Id, resource: Id, delta: i32 },
    /// Throw an item away for good, from any list; undo brings it back.
    Delete(Id),
    /// Delete everything finished before this time ([`crate::cleanup::Age::cutoff`], D78); one undo step.
    ClearDone { before: DateTime<Utc> },
    /// A resource was opened (`used_at`).
    MarkUsed { id: Id, resource: Id },
}

/// Where the element at `from` of `len` lands when moved by `delta`; `Unchanged` if it stays.
fn moved_to(from: usize, delta: i32, len: usize) -> Result<usize, Error> {
    let to = (from as i64 + i64::from(delta)).clamp(0, len as i64 - 1) as usize;
    if to == from {
        return Err(Error::Unchanged);
    }
    Ok(to)
}

/// Destination of [`Action::SendTo`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum List {
    Focus,
    Idea,
}

impl From<List> for State {
    fn from(list: List) -> Self {
        match list {
            List::Focus => State::Focus,
            List::Idea => State::Idea,
        }
    }
}

/// Why an action was not carried out. The store is unchanged in every case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No item with this id.
    UnknownItem(Id),
    /// An item with this id exists already.
    DuplicateId(Id),
    /// The item is already where the action would put it.
    Unchanged,
    /// The action does not apply to the item in its current place (e.g. moving #1).
    NotApplicable,
    /// A break needs an active task.
    NoActiveItem,
    /// A title or a step needs a text.
    EmptyName,
    /// The undo history is empty.
    NothingToUndo,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownItem(id) => write!(f, "no item with id {id}"),
            Error::DuplicateId(id) => write!(f, "an item with id {id} exists already"),
            Error::Unchanged => f.write_str("nothing to change"),
            Error::NotApplicable => f.write_str("action does not apply to this item"),
            Error::NoActiveItem => f.write_str("there is no active task"),
            Error::EmptyName => f.write_str("a text is needed"),
            Error::NothingToUndo => f.write_str("nothing to undo"),
        }
    }
}

impl std::error::Error for Error {}

/// A broken invariant of `docs/KONZEPT.md` 2.3, found by [`Store::check_invariants`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvariantViolation(pub String);

impl fmt::Display for InvariantViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invariant violated: {}", self.0)
    }
}

impl std::error::Error for InvariantViolation {}

/// All items and the break flag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Store {
    on_break: bool,
    /// Shared with the undo history: a snapshot copies pointers, a change copies only the item it
    /// touches ([`Store::at`]). Done items of all years are in here, so this keeps undo cheap.
    items: Vec<Arc<Item>>,
}

impl Store {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// A store from loaded data, refused if it breaks an invariant.
    pub fn from_parts(on_break: bool, items: Vec<Item>) -> Result<Self, InvariantViolation> {
        let store = Self {
            on_break,
            items: items.into_iter().map(Arc::new).collect(),
        };
        store.check_invariants()?;
        Ok(store)
    }

    /// A store from data that may have been edited by hand: whatever breaks an invariant is
    /// repaired instead of refused. Duplicate ids keep their first item, the active item with the
    /// lowest `order` stays active, flags outside focus are cleared and the lists renumbered.
    /// Returns the store and whether anything had to be repaired.
    pub fn repaired(on_break: bool, items: Vec<Item>) -> (Self, bool) {
        let original = items.clone();
        let mut seen = HashSet::new();
        let mut items: Vec<Item> = items.into_iter().filter(|it| seen.insert(it.id)).collect();
        for it in &mut items {
            if it.state != State::Focus {
                it.active = false;
                it.last_active = false;
            }
            if !it.state.is_ordered() {
                it.order = 0;
            }
            if it.state != State::Focus {
                it.waiting_since = None;
            }
            if it.state != State::Idea {
                it.parked_at = None;
            } else {
                it.started_at = None;
            }
        }
        let active = items
            .iter()
            .filter(|it| it.active)
            .min_by_key(|it| it.order)
            .map(|it| it.id);
        let last_active = items
            .iter()
            .find(|it| it.last_active && Some(it.id) != active)
            .map(|it| it.id);
        for it in &mut items {
            it.active = Some(it.id) == active;
            it.last_active = Some(it.id) == last_active;
            if it.active {
                it.waiting_since = None;
            }
        }
        let changed_items = items != original;
        let mut store = Self {
            on_break: on_break && active.is_some(),
            items: items.into_iter().map(Arc::new).collect(),
        };
        let before_order: Vec<u32> = store.items.iter().map(|it| it.order).collect();
        let mut focus: Vec<&Item> = store.list(State::Focus);
        focus.sort_by_key(|it| (!it.active, it.order));
        let focus: Vec<Id> = focus.into_iter().map(|it| it.id).collect();
        store.set_order(&focus);
        store.renumber();
        let reordered = store.items.iter().map(|it| it.order).ne(before_order);
        let changed = store.on_break != on_break || changed_items || reordered;
        (store, changed)
    }

    /// Whether the coffee break is on.
    pub fn on_break(&self) -> bool {
        self.on_break
    }

    /// All items, in no particular order.
    pub fn items(&self) -> &[Arc<Item>] {
        &self.items
    }

    /// The items as plain references.
    fn iter(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().map(|it| &**it)
    }

    /// The item at `i` for a change: copied first if the undo history still shares it.
    fn at(&mut self, i: usize) -> &mut Item {
        Arc::make_mut(&mut self.items[i])
    }

    /// The item with this id.
    pub fn get(&self, id: Id) -> Option<&Item> {
        self.iter().find(|it| it.id == id)
    }

    /// Items of one state; focus and ideas sorted by `order`, done in no particular order. Ideas of
    /// the same `order` (data from before ideas had an order) stand newest first.
    pub fn list(&self, state: State) -> Vec<&Item> {
        let mut list: Vec<&Item> = self.iter().filter(|it| it.state == state).collect();
        if state == State::Idea {
            list.sort_by_key(|it| (it.order, std::cmp::Reverse(it.created_at)));
        } else if state.is_ordered() {
            list.sort_by_key(|it| it.order);
        }
        list
    }

    /// The active task, if any.
    pub fn active(&self) -> Option<&Item> {
        self.iter().find(|it| it.active)
    }

    /// Carry out an action. On `Err` nothing has changed.
    pub fn apply(&mut self, action: Action, now: DateTime<Utc>) -> Result<(), Error> {
        match action {
            Action::Add { item, target } => self.add(item, target, now),
            Action::Start(id) => self.start(id, now),
            Action::ToNext(id) => self.to_next(id, now),
            Action::MoveBy { id, delta } => self.move_by(id, delta),
            Action::Finish(id) => self.finish(id, now),
            Action::SplitRest { id, note } => self.split_rest(id, note, now),
            Action::SetWaiting { id, waiting } => self.set_waiting(id, waiting, now),
            Action::Unpark(id) => self.unpark(id, now),
            Action::SendTo { id, list } => self.send_to(id, list, now),
            Action::Pause => self.pause(),
            Action::Resume => self.resume(),
            Action::ToBack(id) => self.to_back(id, now),
            Action::ToFront(id) => self.to_front(id, now),
            Action::Rename { id, title } => self.rename(id, &title, now),
            Action::SetNote { id, note } => self.set_note(id, note, now),
            Action::AddCheck { id, text } => self.add_check(id, &text, now),
            Action::SetChecklist { id, text } => self.set_checklist(id, &text, now),
            Action::ToggleCheck { id, check } => self.toggle_check(id, check, now),
            Action::RenameCheck { id, check, text } => self.rename_check(id, check, &text, now),
            Action::RemoveCheck { id, check } => self.remove_check(id, check, now),
            Action::MoveCheck { id, check, delta } => self.move_check(id, check, delta, now),
            Action::MoveResource {
                id,
                resource,
                delta,
            } => self.move_resource(id, resource, delta, now),
            Action::SetDate { id, date } => self.set_date(id, date, now),
            Action::AddResource { id, target } => self.add_resource(id, &target, now),
            Action::Brainstorm { id, text } => self.brainstorm(id, &text, now),
            Action::RemoveResource { id, resource } => self.remove_resource(id, resource, now),
            Action::Delete(id) => self.delete(id),
            Action::ClearDone { before } => self.clear_done(before),
            Action::MarkUsed { id, resource } => self.mark_used(id, resource, now),
        }
    }

    /// "Zurück in die Queue", "Zurückstellen": to the end of its list, focus or ideas. Out of focus,
    /// the next one stands on #1 as "Bereit".
    pub fn to_back(&mut self, id: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let state = self.items[i].state;
        if !state.is_ordered() {
            return Err(Error::NotApplicable);
        }
        let mut ids = self.ordered_ids(state);
        if ids.last() == Some(&id) {
            return Err(Error::Unchanged);
        }
        ids.retain(|&x| x != id);
        ids.push(id);
        if self.items[i].active {
            self.on_break = false;
        }
        let it = self.at(i);
        it.active = false;
        it.last_active = false;
        it.updated_at = now;
        self.set_order(&ids);
        Ok(())
    }

    /// "In den Fokus nehmen" for an idea: to the top of the ideas (Tasqlet-Android A48). A task is
    /// taken into focus with [`Store::start`].
    pub fn to_front(&mut self, id: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].state != State::Idea {
            return Err(Error::NotApplicable);
        }
        let mut ids = self.ordered_ids(State::Idea);
        if ids.first() == Some(&id) {
            return Err(Error::Unchanged);
        }
        ids.retain(|&x| x != id);
        ids.insert(0, id);
        self.at(i).updated_at = now;
        self.set_order(&ids);
        Ok(())
    }

    /// Change the title. An item outside the ideas needs one, so a blank title is refused there.
    pub fn rename(&mut self, id: Id, title: &str, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let title = title.trim();
        if title.is_empty() && self.items[i].state != State::Idea {
            return Err(Error::EmptyName);
        }
        if self.items[i].title == title {
            return Err(Error::Unchanged);
        }
        self.at(i).title = title.to_string();
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Replace the note.
    pub fn set_note(&mut self, id: Id, note: String, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].note == note {
            return Err(Error::Unchanged);
        }
        self.at(i).note = note;
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Add a step at the end of the checklist; blank text is refused.
    pub fn add_check(&mut self, id: Id, text: &str, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let text = text.trim();
        if text.is_empty() {
            return Err(Error::EmptyName);
        }
        self.at(i).checklist.push(ChecklistItem {
            id: Id::generate(),
            text: text.to_string(),
            done: false,
            extra: serde_json::Map::new(),
        });
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Replace the list by the lines of `text`, keeping the ids of the steps they stand for
    /// ([`match_checklist`]); `Unchanged` if the list stays as it is.
    pub fn set_checklist(&mut self, id: Id, text: &str, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let list = match_checklist(&self.items[i].checklist, &parse_list(text));
        if list == self.items[i].checklist {
            return Err(Error::Unchanged);
        }
        self.at(i).checklist = list;
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Tick or untick a step.
    pub fn toggle_check(&mut self, id: Id, check: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let step = self
            .at(i)
            .checklist
            .iter_mut()
            .find(|c| c.id == check)
            .ok_or(Error::UnknownItem(check))?;
        step.done = !step.done;
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Change the wording of a step. Blank text is refused, the step stays.
    pub fn rename_check(
        &mut self,
        id: Id,
        check: Id,
        text: &str,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let i = self.index(id)?;
        let text = text.trim();
        if text.is_empty() {
            return Err(Error::EmptyName);
        }
        let step = self
            .at(i)
            .checklist
            .iter_mut()
            .find(|c| c.id == check)
            .ok_or(Error::UnknownItem(check))?;
        if step.text == text {
            return Err(Error::Unchanged);
        }
        step.text = text.to_string();
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Take a step off the checklist.
    pub fn remove_check(&mut self, id: Id, check: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let before = self.items[i].checklist.len();
        self.at(i).checklist.retain(|c| c.id != check);
        if self.items[i].checklist.len() == before {
            return Err(Error::UnknownItem(check));
        }
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Move a step within the checklist; past an end it stops there.
    pub fn move_check(
        &mut self,
        id: Id,
        check: Id,
        delta: i32,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let i = self.index(id)?;
        let from = self.items[i]
            .checklist
            .iter()
            .position(|c| c.id == check)
            .ok_or(Error::UnknownItem(check))?;
        let to = moved_to(from, delta, self.items[i].checklist.len())?;
        let it = self.at(i);
        let step = it.checklist.remove(from);
        it.checklist.insert(to, step);
        it.updated_at = now;
        Ok(())
    }

    /// Move a resource; past an end it stops there. The `Alt+n` digits follow the new order.
    pub fn move_resource(
        &mut self,
        id: Id,
        resource: Id,
        delta: i32,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let i = self.index(id)?;
        let from = self.items[i]
            .resources
            .iter()
            .position(|r| r.id == resource)
            .ok_or(Error::UnknownItem(resource))?;
        let to = moved_to(from, delta, self.items[i].resources.len())?;
        let it = self.at(i);
        let moved = it.resources.remove(from);
        it.resources.insert(to, moved);
        it.updated_at = now;
        Ok(())
    }

    /// Note a date or clear it. The date is only shown, never evaluated (D2).
    pub fn set_date(
        &mut self,
        id: Id,
        date: Option<NaiveDate>,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].date == date {
            return Err(Error::Unchanged);
        }
        self.at(i).date = date;
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Add a thought to an item (`docs/KONZEPT.md` 6.2): a link, file or mail becomes a resource,
    /// anything else a new bullet at the end of the note, so nothing gets lost while an idea grows.
    pub fn brainstorm(&mut self, id: Id, text: &str, now: DateTime<Utc>) -> Result<(), Error> {
        self.index(id)?;
        let text = text.trim();
        if text.is_empty() {
            return Err(Error::EmptyName);
        }
        if crate::resources::classify(text).is_some() {
            return self.add_resource(id, text, now);
        }
        self.add_check(id, text, now)
    }

    /// Take a resource off an item.
    pub fn remove_resource(
        &mut self,
        id: Id,
        resource: Id,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let i = self.index(id)?;
        let before = self.items[i].resources.len();
        self.at(i).resources.retain(|r| r.id != resource);
        if self.items[i].resources.len() == before {
            return Err(Error::UnknownItem(resource));
        }
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Remove an item for good (D44, D49). Deleting the active task ends the break; the lists
    /// close their gap.
    pub fn delete(&mut self, id: Id) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].active {
            self.on_break = false;
        }
        self.items.remove(i);
        self.renumber();
        Ok(())
    }

    /// Delete everything finished before `before` (D78). Done items stand in no list, so no order changes.
    pub fn clear_done(&mut self, before: DateTime<Utc>) -> Result<(), Error> {
        let len = self.items.len();
        self.items
            .retain(|it| !crate::cleanup::finished_before(it, before));
        if self.items.len() == len {
            return Err(Error::Unchanged);
        }
        Ok(())
    }

    /// Note that a resource was opened now (`used_at`).
    pub fn mark_used(&mut self, id: Id, resource: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let r = self
            .at(i)
            .resources
            .iter_mut()
            .find(|r| r.id == resource)
            .ok_or(Error::UnknownItem(resource))?;
        r.used_at = Some(now);
        Ok(())
    }

    /// Attach a resource; text that is no link, path or mail is refused. The same target twice
    /// is `Unchanged`.
    pub fn add_resource(&mut self, id: Id, target: &str, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let target = crate::resources::normalize(target);
        let target = target.as_str();
        let kind = crate::resources::classify(target).ok_or(Error::NotApplicable)?;
        if self.items[i].resources.iter().any(|r| r.target == target) {
            return Err(Error::Unchanged);
        }
        self.at(i).resources.push(Resource {
            id: Id::generate(),
            kind,
            target: target.to_string(),
            label: None,
            used_at: None,
            extra: serde_json::Map::new(),
        });
        self.at(i).updated_at = now;
        Ok(())
    }

    /// Add what was shared with an existing entry: `addition` goes below the description, the
    /// links become resources, those already there are skipped. A single link without one yet
    /// takes `label`. `Unchanged` if nothing is new.
    pub fn take_shared(
        &mut self,
        id: Id,
        addition: &str,
        links: &[String],
        label: &str,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let i = self.index(id)?;
        let mut changed = false;
        let addition = addition.trim_matches('\n');
        if !addition.trim().is_empty() {
            let note = self.items[i].note.trim_end();
            let note = if note.is_empty() {
                addition.to_string()
            } else {
                format!("{note}\n\n{addition}")
            };
            self.set_note(id, note, now)?;
            changed = true;
        }
        let label = label.trim();
        for target in links {
            match self.add_resource(id, target, now) {
                Ok(()) => {
                    changed = true;
                    if links.len() == 1
                        && !label.is_empty()
                        && let Some(added) = self.at(i).resources.last_mut()
                    {
                        added.label = Some(label.to_string());
                    }
                }
                Err(Error::Unchanged) => {}
                Err(e) => return Err(e),
            }
        }
        if changed {
            Ok(())
        } else {
            Err(Error::Unchanged)
        }
    }

    /// Capture a new item at the given target (`docs/KONZEPT.md` 3.1).
    pub fn add(&mut self, new: NewItem, target: Target, now: DateTime<Utc>) -> Result<(), Error> {
        if self.get(new.id).is_some() {
            return Err(Error::DuplicateId(new.id));
        }
        let id = new.id;
        let state = match target {
            Target::Now | Target::Focus => State::Focus,
            Target::Idea | Target::IdeaLast => State::Idea,
        };
        let mut title = new.title;
        if title.trim().is_empty() && state != State::Idea {
            title = title_from_content(&new.note, new.checklist.iter().map(String::as_str));
        }
        self.items.push(Arc::new(Item {
            id,
            title,
            state,
            active: false,
            last_active: false,
            order: if state.is_ordered() { u32::MAX } else { 0 },
            note: new.note,
            checklist: new
                .checklist
                .into_iter()
                .map(|text| ChecklistItem {
                    id: Id::generate(),
                    text,
                    done: false,
                    extra: serde_json::Map::new(),
                })
                .collect(),
            resources: new
                .resources
                .into_iter()
                .map(|r| Resource {
                    id: Id::generate(),
                    kind: r.kind,
                    target: r.target,
                    label: r.label,
                    used_at: None,
                    extra: serde_json::Map::new(),
                })
                .collect(),
            date: new.date,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
            done_at: None,
            waiting_since: None,
            parked_at: None,
            started_at: None,
            extra: Default::default(),
        }));
        if target == Target::Idea {
            let mut ideas = self.ordered_ids(State::Idea);
            ideas.retain(|&x| x != id);
            ideas.insert(0, id);
            self.set_order(&ideas);
        }
        self.renumber();
        if target == Target::Now {
            self.start(id, now)?;
        }
        Ok(())
    }

    /// "In den Fokus nehmen": the item becomes active on #1, the previous #1 moves to #2. If that one was
    /// active, it is marked `last_active`. Ideas become focus items. Starting
    /// any task ends the break; starting the active task during a break resumes it.
    pub fn start(&mut self, id: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].active {
            return if self.on_break {
                self.on_break = false;
                Ok(())
            } else {
                Err(Error::Unchanged)
            };
        }
        self.on_break = false;
        let queue: Vec<Id> = self
            .ordered_ids(State::Focus)
            .into_iter()
            .filter(|&x| x != id)
            .collect();
        let left = queue.first().copied().filter(|&top| self.item(top).active);
        if let Some(left) = left {
            for it in &mut self.items {
                let marked = it.id == left;
                if it.last_active != marked || it.active {
                    let it = Arc::make_mut(it);
                    it.last_active = marked;
                    it.active = false;
                    it.updated_at = now;
                }
            }
        }
        self.change_state(i, State::Focus, now);
        let it = self.at(i);
        it.active = true;
        it.last_active = false;
        it.waiting_since = None;
        it.started_at.get_or_insert(now);
        it.updated_at = now;
        let order: Vec<Id> = std::iter::once(id).chain(queue).collect();
        self.set_order(&order);
        self.renumber();
        Ok(())
    }

    /// "Als Nächstes": the item goes to #2 (to #1 as "Bereit" if the focus list is empty); the
    /// current work stays. Items from other states become focus items.
    pub fn to_next(&mut self, id: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let it = &self.items[i];
        if it.state == State::Focus {
            match it.order {
                0 => return Err(Error::NotApplicable),
                1 => return Err(Error::Unchanged),
                _ => {}
            }
        }
        let mut queue: Vec<Id> = self
            .ordered_ids(State::Focus)
            .into_iter()
            .filter(|&x| x != id)
            .collect();
        self.change_state(i, State::Focus, now);
        queue.insert(queue.len().min(1), id);
        self.set_order(&queue);
        self.renumber();
        Ok(())
    }

    /// "Verschieben": move a focus item or an idea by `delta` places, only within #2 … n of its list.
    pub fn move_by(&mut self, id: Id, delta: i32) -> Result<(), Error> {
        let i = self.index(id)?;
        let it = &self.items[i];
        if !it.state.is_ordered() {
            return Err(Error::NotApplicable);
        }
        if delta == 0 {
            return Err(Error::Unchanged);
        }
        let mut queue = self.ordered_ids(it.state);
        let from = it.order as i64;
        let to = from + i64::from(delta);
        if from < 1 || to < 1 || to >= queue.len() as i64 {
            return Err(Error::NotApplicable);
        }
        let moved = queue.remove(from as usize);
        queue.insert(to as usize, moved);
        self.set_order(&queue);
        Ok(())
    }

    /// "Erledigt": `done` with `done_at`. If it was #1, the next one moves up as "Bereit" (not
    /// active, no auto-start).
    pub fn finish(&mut self, id: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].state == State::Done {
            return Err(Error::Unchanged);
        }
        self.change_state(i, State::Done, now);
        self.at(i).done_at = Some(now);
        self.renumber();
        Ok(())
    }

    /// "Wartet" (D58): a mark on a focus task, not a state. Marking sends the task to the end of the
    /// list, no longer active (like "Zurück in die Queue"), and the next one stands as "Bereit".
    /// Lifting only removes the mark; the task stays where it is.
    pub fn set_waiting(&mut self, id: Id, waiting: bool, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].state != State::Focus {
            return Err(Error::NotApplicable);
        }
        if self.items[i].waiting_since.is_some() == waiting {
            return Err(Error::Unchanged);
        }
        if !waiting {
            let it = self.at(i);
            it.waiting_since = None;
            it.updated_at = now;
            return Ok(());
        }
        let mut ids = self.ordered_ids(State::Focus);
        ids.retain(|&x| x != id);
        ids.push(id);
        if self.items[i].active {
            self.on_break = false;
        }
        let it = self.at(i);
        it.active = false;
        it.last_active = false;
        it.waiting_since = Some(now);
        it.updated_at = now;
        self.set_order(&ids);
        Ok(())
    }

    /// "Ist noch eine Idee": takes the "set aside" mark off an idea.
    pub fn unpark(&mut self, id: Id, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        if self.items[i].state != State::Idea {
            return Err(Error::NotApplicable);
        }
        if self.items[i].parked_at.is_none() {
            return Err(Error::Unchanged);
        }
        let it = self.at(i);
        it.parked_at = None;
        it.updated_at = now;
        Ok(())
    }

    /// The open steps of a finished item as one new task at the end of "Danach": "‹title› (Rest)",
    /// the open steps in their order, a copy of every resource, and a note line that points back.
    /// The finished item stays as it was, with its open steps (the archive tells the truth), so
    /// steps are copied, never moved. A finished item without open steps stays untouched.
    pub fn split_rest(&mut self, id: Id, note: String, now: DateTime<Utc>) -> Result<(), Error> {
        let it = self.get(id).ok_or(Error::UnknownItem(id))?;
        if it.state != State::Done {
            return Err(Error::NotApplicable);
        }
        let open: Vec<String> = it
            .checklist
            .iter()
            .filter(|c| !c.done)
            .map(|c| c.text.clone())
            .collect();
        if open.is_empty() {
            return Err(Error::Unchanged);
        }
        let mut rest = NewItem::new(format!("{} (Rest)", it.title.trim()));
        rest.note = note;
        rest.checklist = open;
        rest.resources = it
            .resources
            .iter()
            .map(|r| NewResource {
                kind: r.kind,
                target: r.target.clone(),
                label: r.label.clone(),
            })
            .collect();
        self.add(rest, Target::Focus, now)
    }

    /// "Ans Ende von Danach", "Zu Ideen": to the end of the given list.
    pub fn send_to(&mut self, id: Id, list: List, now: DateTime<Utc>) -> Result<(), Error> {
        let i = self.index(id)?;
        let state = State::from(list);
        if self.items[i].state == state {
            return Err(Error::Unchanged);
        }
        self.change_state(i, state, now);
        self.renumber();
        Ok(())
    }

    /// Start the coffee break; needs an active task.
    pub fn pause(&mut self) -> Result<(), Error> {
        if self.on_break {
            return Err(Error::Unchanged);
        }
        if self.active().is_none() {
            return Err(Error::NoActiveItem);
        }
        self.on_break = true;
        Ok(())
    }

    /// End the coffee break; the same task goes on.
    pub fn resume(&mut self) -> Result<(), Error> {
        if !self.on_break {
            return Err(Error::Unchanged);
        }
        self.on_break = false;
        Ok(())
    }

    /// Check the invariants of `docs/KONZEPT.md` 2.3, plus unique ids and `order` 0 outside the
    /// ordered lists.
    pub fn check_invariants(&self) -> Result<(), InvariantViolation> {
        let fail = |msg: String| Err(InvariantViolation(msg));
        let mut ids = HashSet::new();
        for it in &self.items {
            if !ids.insert(it.id) {
                return fail(format!("duplicate id {}", it.id));
            }
            if (it.active || it.last_active) && it.state != State::Focus {
                return fail(format!("{} is active or last active outside focus", it.id));
            }
            if it.waiting_since.is_some() && (it.state != State::Focus || it.active) {
                return fail(format!("{} waits outside focus or while active", it.id));
            }
            if it.parked_at.is_some() && it.state != State::Idea {
                return fail(format!("{} is set aside outside the ideas", it.id));
            }
            if it.started_at.is_some() && it.state == State::Idea {
                return fail(format!("idea {} has a start", it.id));
            }
            if it.active && it.order != 0 {
                return fail(format!("active item {} has order {}", it.id, it.order));
            }
            if !it.state.is_ordered() && it.order != 0 {
                return fail(format!("unordered item {} has order {}", it.id, it.order));
            }
        }
        let active = self.iter().filter(|it| it.active).count();
        if active > 1 {
            return fail(format!("{active} active items"));
        }
        let last_active = self.iter().filter(|it| it.last_active).count();
        if last_active > 1 {
            return fail(format!("{last_active} last active items"));
        }
        for state in [State::Focus, State::Idea] {
            let mut orders: Vec<u32> = self
                .iter()
                .filter(|it| it.state == state)
                .map(|it| it.order)
                .collect();
            orders.sort_unstable();
            if orders.iter().enumerate().any(|(i, &o)| o as usize != i) {
                return fail(format!(
                    "order of {state:?} is not gap-free from 0: {orders:?}"
                ));
            }
        }
        if self.on_break && active == 0 {
            return fail("on break without an active item".into());
        }
        Ok(())
    }

    fn index(&self, id: Id) -> Result<usize, Error> {
        self.items
            .iter()
            .position(|it| it.id == id)
            .ok_or(Error::UnknownItem(id))
    }

    fn item(&self, id: Id) -> &Item {
        self.get(id).expect("id taken from the store")
    }

    fn ordered_ids(&self, state: State) -> Vec<Id> {
        self.list(state).into_iter().map(|it| it.id).collect()
    }

    /// Give the items `order` 0, 1, … in the order of `ids`.
    fn set_order(&mut self, ids: &[Id]) {
        for it in &mut self.items {
            if let Some(pos) = ids.iter().position(|&id| id == it.id)
                && it.order != pos as u32
            {
                Arc::make_mut(it).order = pos as u32;
            }
        }
    }

    /// Close the gaps in focus and in the ideas, keeping the order.
    fn renumber(&mut self) {
        for state in [State::Focus, State::Idea] {
            let ids = self.ordered_ids(state);
            self.set_order(&ids);
        }
    }

    /// Move an item into another state and clean up what belonged to the old one. A new place in
    /// an ordered list is at the end until the caller renumbers or sets the order.
    fn change_state(&mut self, i: usize, state: State, now: DateTime<Utc>) {
        let it = self.at(i);
        if it.state == state {
            return;
        }
        let was_active = it.active;
        if it.title.trim().is_empty() && state != State::Idea {
            it.title = title_from_content(&it.note, it.checklist.iter().map(|c| c.text.as_str()));
        }
        match it.state {
            State::Focus => {
                it.active = false;
                it.last_active = false;
                it.waiting_since = None;
            }
            State::Done => it.done_at = None,
            State::Idea => it.parked_at = None,
        }
        // Set aside from focus: remembered with its age (D58). Into the ideas, nothing has begun.
        if state == State::Idea {
            it.parked_at = (it.state == State::Focus).then_some(now);
            it.started_at = None;
        }
        it.state = state;
        it.order = if state.is_ordered() { u32::MAX } else { 0 };
        it.updated_at = now;
        if was_active {
            self.on_break = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn t(minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 24, 9, minute, 0).unwrap()
    }

    fn add(store: &mut Store, title: &str, target: Target) -> Id {
        let new = NewItem::new(title);
        let id = new.id;
        store.add(new, target, t(0)).unwrap();
        id
    }

    /// Titles of the focus list in order, with `*` for active and `↩` for last active.
    fn focus(store: &Store) -> Vec<String> {
        store
            .list(State::Focus)
            .iter()
            .map(|it| {
                let mark = if it.active {
                    "*"
                } else if it.last_active {
                    "↩"
                } else {
                    ""
                };
                format!("{}{mark}", it.title)
            })
            .collect()
    }

    /// A store with focus `a* b c`, ideas `z` and `i`.
    fn sample() -> (Store, [Id; 5]) {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Now);
        let b = add(&mut s, "b", Target::Focus);
        let c = add(&mut s, "c", Target::Focus);
        let z = add(&mut s, "z", Target::Idea);
        let i = add(&mut s, "i", Target::Idea);
        assert_eq!(focus(&s), ["a*", "b", "c"]);
        (s, [a, b, c, z, i])
    }

    fn ok(store: &Store) {
        store.check_invariants().unwrap();
    }

    // --- Capture (KONZEPT 3.1) ---

    #[test]
    fn add_now_takes_over_and_marks_the_left_task() {
        let (mut s, _) = sample();
        add(&mut s, "n", Target::Now);
        assert_eq!(focus(&s), ["n*", "a↩", "b", "c"]);
        ok(&s);
    }

    #[test]
    fn add_refuses_a_duplicate_id() {
        let (mut s, [a, ..]) = sample();
        let before = s.clone();
        let mut dup = NewItem::new("x");
        dup.id = a;
        assert_eq!(s.add(dup, Target::Idea, t(1)), Err(Error::DuplicateId(a)));
        assert_eq!(s, before);
    }

    // --- In den Fokus nehmen ---

    #[test]
    fn start_from_queue_moves_old_top_to_second_with_last_active() {
        let (mut s, [_, _, c, ..]) = sample();
        s.start(c, t(1)).unwrap();
        assert_eq!(focus(&s), ["c*", "a↩", "b"]);
        ok(&s);
    }

    #[test]
    fn start_last_active_again_clears_the_mark_and_marks_the_other() {
        let (mut s, [a, _, c, ..]) = sample();
        s.start(c, t(1)).unwrap();
        s.start(a, t(2)).unwrap();
        assert_eq!(focus(&s), ["a*", "c↩", "b"]);
        ok(&s);
    }

    #[test]
    fn start_from_the_ideas_makes_focus() {
        let (mut s, [_, _, _, z, i]) = sample();
        s.start(z, t(1)).unwrap();
        assert_eq!(focus(&s), ["z*", "a↩", "b", "c"]);
        s.start(i, t(2)).unwrap();
        assert_eq!(focus(&s), ["i*", "z↩", "a", "b", "c"]);
        ok(&s);
    }

    #[test]
    fn start_when_ready_moves_old_top_down_without_mark() {
        let (mut s, [a, b, c, ..]) = sample();
        s.start(c, t(1)).unwrap(); // c* a↩ b
        s.finish(c, t(2)).unwrap(); // a↩ (ready) b
        assert!(s.active().is_none());
        s.start(b, t(3)).unwrap();
        // a was not active, so it gets no new mark; it keeps the one it had.
        assert_eq!(focus(&s), ["b*", "a↩"]);
        s.finish(b, t(4)).unwrap();
        s.start(a, t(5)).unwrap();
        assert_eq!(focus(&s), ["a*"]);
        ok(&s);
    }

    #[test]
    fn start_the_active_task_is_unchanged_or_resumes_the_break() {
        let (mut s, [a, ..]) = sample();
        assert_eq!(s.start(a, t(1)), Err(Error::Unchanged));
        s.pause().unwrap();
        s.start(a, t(2)).unwrap();
        assert!(!s.on_break());
        assert_eq!(focus(&s), ["a*", "b", "c"]);
    }

    #[test]
    fn start_another_task_ends_the_break() {
        let (mut s, [_, b, ..]) = sample();
        s.pause().unwrap();
        s.start(b, t(1)).unwrap();
        assert!(!s.on_break());
        assert_eq!(focus(&s), ["b*", "a↩", "c"]);
        ok(&s);
    }

    #[test]
    fn start_unknown_item() {
        let (mut s, _) = sample();
        let id = Id::generate();
        assert_eq!(s.start(id, t(1)), Err(Error::UnknownItem(id)));
    }

    // --- Als Nächstes ---

    #[test]
    fn to_next_puts_item_on_second_and_keeps_current_work() {
        let (mut s, [_, _, c, z, i]) = sample();
        s.to_next(c, t(1)).unwrap();
        assert_eq!(focus(&s), ["a*", "c", "b"]);
        s.to_next(z, t(2)).unwrap();
        assert_eq!(focus(&s), ["a*", "z", "c", "b"]);
        s.to_next(i, t(3)).unwrap();
        assert_eq!(focus(&s), ["a*", "i", "z", "c", "b"]);
        ok(&s);
    }

    #[test]
    fn to_next_on_first_or_second_does_not_apply() {
        let (mut s, [a, b, ..]) = sample();
        assert_eq!(s.to_next(a, t(1)), Err(Error::NotApplicable));
        assert_eq!(s.to_next(b, t(1)), Err(Error::Unchanged));
    }

    #[test]
    fn to_next_into_empty_focus_is_ready_on_first() {
        let mut s = Store::new();
        let i = add(&mut s, "i", Target::Idea);
        s.to_next(i, t(1)).unwrap();
        assert_eq!(focus(&s), ["i"]);
        ok(&s);
    }

    // --- Verschieben ---

    #[test]
    fn move_by_only_within_second_to_last() {
        let (mut s, [a, b, c, z, _]) = sample();
        s.move_by(b, 1).unwrap();
        assert_eq!(focus(&s), ["a*", "c", "b"]);
        assert_eq!(s.move_by(c, -1), Err(Error::NotApplicable));
        assert_eq!(s.move_by(b, 1), Err(Error::NotApplicable));
        assert_eq!(s.move_by(a, 1), Err(Error::NotApplicable));
        assert_eq!(s.move_by(z, 1), Err(Error::NotApplicable));
        assert_eq!(s.move_by(b, 0), Err(Error::Unchanged));
        ok(&s);
    }

    // --- Erledigt ---

    #[test]
    fn finish_first_makes_second_ready_without_auto_start() {
        let (mut s, [a, ..]) = sample();
        s.finish(a, t(5)).unwrap();
        assert_eq!(focus(&s), ["b", "c"]);
        assert!(s.active().is_none());
        let done = s.item(a);
        assert_eq!(done.state, State::Done);
        assert_eq!(done.done_at, Some(t(5)));
        assert!(!done.active && !done.last_active);
        ok(&s);
    }

    #[test]
    fn finish_active_during_break_ends_the_break() {
        let (mut s, [a, ..]) = sample();
        s.pause().unwrap();
        s.finish(a, t(1)).unwrap();
        assert!(!s.on_break());
        ok(&s);
    }

    #[test]
    fn finish_from_queue_idea_and_twice() {
        let (mut s, [_, b, _, z, i]) = sample();
        s.finish(b, t(1)).unwrap();
        s.finish(z, t(1)).unwrap();
        s.finish(i, t(1)).unwrap();
        assert_eq!(focus(&s), ["a*", "c"]);
        assert_eq!(s.finish(b, t(2)), Err(Error::Unchanged));
        ok(&s);
    }

    // --- Reste beim Abschluss ---

    #[test]
    fn split_rest_copies_open_steps_and_resources_to_the_end_of_danach() {
        let (mut s, [a, ..]) = sample();
        s.add_check(a, "done step", t(1)).unwrap();
        s.add_check(a, "open one", t(1)).unwrap();
        s.add_check(a, "open two", t(1)).unwrap();
        let first = s.item(a).checklist[0].id;
        s.toggle_check(a, first, t(2)).unwrap();
        s.add_resource(a, "https://example.org/x", t(2)).unwrap();
        s.finish(a, t(3)).unwrap();
        s.split_rest(a, "Rest of a".into(), t(4)).unwrap();
        assert_eq!(focus(&s), ["b", "c", "a (Rest)"]);
        let rest = s.list(State::Focus).pop().unwrap().clone();
        assert_eq!(rest.note, "Rest of a");
        assert!(!rest.active && rest.state == State::Focus);
        let texts: Vec<_> = rest.checklist.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, ["open one", "open two"]);
        assert!(rest.checklist.iter().all(|c| !c.done));
        assert_eq!(rest.resources.len(), 1);
        assert_eq!(rest.resources[0].target, "https://example.org/x");
        // The finished item stays as it was: copied, not moved.
        let old = s.item(a);
        assert_eq!(old.state, State::Done);
        assert_eq!(old.checklist.len(), 3);
        assert_eq!(old.resources.len(), 1);
        assert_ne!(old.resources[0].id, rest.resources[0].id);
        ok(&s);
    }

    #[test]
    fn split_rest_does_nothing_without_open_steps_or_before_done() {
        let (mut s, [a, b, ..]) = sample();
        assert_eq!(
            s.split_rest(a, String::new(), t(1)),
            Err(Error::NotApplicable)
        );
        s.add_check(a, "x", t(1)).unwrap();
        let x = s.item(a).checklist[0].id;
        s.toggle_check(a, x, t(1)).unwrap();
        s.finish(a, t(2)).unwrap();
        assert_eq!(s.split_rest(a, String::new(), t(3)), Err(Error::Unchanged));
        s.finish(b, t(2)).unwrap();
        assert_eq!(s.split_rest(b, String::new(), t(3)), Err(Error::Unchanged));
        assert_eq!(focus(&s), ["c"]);
        ok(&s);
    }

    // --- Wartet, Zurückgestellt, Angefangen (D58) ---

    #[test]
    fn waiting_is_a_mark_that_sends_the_task_to_the_end_and_goes_with_start() {
        let (mut s, [a, b, _, z, _]) = sample();
        s.set_waiting(a, true, t(1)).unwrap();
        assert_eq!(focus(&s), ["b", "c", "a"]);
        assert_eq!(s.item(a).waiting_since, Some(t(1)));
        assert!(s.active().is_none(), "the next one stands as Bereit");
        assert_eq!(s.set_waiting(a, true, t(2)), Err(Error::Unchanged));
        assert_eq!(s.set_waiting(z, true, t(2)), Err(Error::NotApplicable));
        // A task in the queue goes to the end as well; lifting keeps its place.
        s.set_waiting(b, true, t(3)).unwrap();
        assert_eq!(focus(&s), ["c", "a", "b"]);
        s.set_waiting(a, false, t(4)).unwrap();
        assert_eq!(focus(&s), ["c", "a", "b"]);
        assert_eq!(s.item(a).waiting_since, None);
        assert_eq!(s.set_waiting(a, false, t(5)), Err(Error::Unchanged));
        // Taking it into focus lifts the mark.
        s.start(b, t(6)).unwrap();
        assert_eq!(s.item(b).waiting_since, None);
        ok(&s);
    }

    #[test]
    fn the_only_active_task_can_wait_and_leaving_focus_lifts_the_mark() {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Now);
        s.set_waiting(a, true, t(1)).unwrap();
        assert!(!s.item(a).active && s.item(a).waiting_since.is_some());
        ok(&s);
        s.finish(a, t(2)).unwrap();
        assert_eq!(s.item(a).waiting_since, None);
        let b = add(&mut s, "b", Target::Focus);
        s.set_waiting(b, true, t(3)).unwrap();
        s.send_to(b, List::Idea, t(4)).unwrap();
        assert_eq!(s.item(b).waiting_since, None);
        ok(&s);
    }

    #[test]
    fn set_aside_tasks_are_remembered_and_fresh_ideas_are_not() {
        let (mut s, [a, b, _, z, _]) = sample();
        s.send_to(b, List::Idea, t(1)).unwrap();
        assert_eq!(s.item(b).parked_at, Some(t(1)));
        assert_eq!(s.item(z).parked_at, None, "captured as an idea");
        // The active task too; the break ends.
        s.send_to(a, List::Idea, t(2)).unwrap();
        assert_eq!(s.item(a).parked_at, Some(t(2)));
        // Leaving the ideas clears it, so does "Ist noch eine Idee".
        s.to_next(b, t(3)).unwrap();
        assert_eq!(s.item(b).parked_at, None);
        assert_eq!(s.unpark(a, t(4)), Ok(()));
        assert_eq!(s.item(a).parked_at, None);
        assert_eq!(s.unpark(a, t(5)), Err(Error::Unchanged));
        assert_eq!(s.unpark(b, t(5)), Err(Error::NotApplicable));
        // A finished item that is sent to the ideas was not set aside.
        s.finish(b, t(6)).unwrap();
        s.send_to(b, List::Idea, t(7)).unwrap();
        assert_eq!(s.item(b).parked_at, None);
        ok(&s);
    }

    #[test]
    fn started_is_set_once_and_cleared_by_the_ideas() {
        let (mut s, [a, b, ..]) = sample();
        assert_eq!(s.item(a).started_at, Some(t(0)));
        assert_eq!(s.item(b).started_at, None);
        s.start(b, t(5)).unwrap();
        s.start(a, t(9)).unwrap();
        assert_eq!(s.item(a).started_at, Some(t(0)), "the first time counts");
        assert_eq!(s.item(b).started_at, Some(t(5)));
        s.send_to(b, List::Idea, t(10)).unwrap();
        assert_eq!(s.item(b).started_at, None);
        ok(&s);
    }

    #[test]
    fn repair_clears_marks_that_contradict_the_state() {
        let (s, [a, b, _, z, _]) = sample();
        let mut items: Vec<Item> = s.items().iter().map(|it| (**it).clone()).collect();
        for it in &mut items {
            if it.id == a {
                it.waiting_since = Some(t(1)); // active
            } else if it.id == b {
                it.parked_at = Some(t(1)); // in focus
            } else if it.id == z {
                it.waiting_since = Some(t(1));
                it.started_at = Some(t(1));
            }
        }
        let (fixed, changed) = Store::repaired(false, items);
        assert!(changed);
        fixed.check_invariants().unwrap();
        assert_eq!(fixed.item(a).waiting_since, None);
        assert_eq!(fixed.item(b).parked_at, None);
        assert_eq!(fixed.item(z).waiting_since, None);
        assert_eq!(fixed.item(z).started_at, None);
    }

    #[test]
    fn unknown_fields_of_a_newer_version_survive_a_round_trip() {
        let (s, [a, ..]) = sample();
        let mut json =
            serde_json::to_value(&**s.items().iter().find(|it| it.id == a).unwrap()).unwrap();
        json["from_the_future"] = serde_json::json!({ "x": [1, 2] });
        let it: Item = serde_json::from_value(json).unwrap();
        assert_eq!(it.extra["from_the_future"]["x"][1], 2);
        let back = serde_json::to_value(&it).unwrap();
        assert_eq!(back["from_the_future"]["x"][0], 1);
        assert!(back.get("waiting_since").is_none(), "left out when empty");
    }

    // --- Ans Ende von Danach, Zu Ideen ---

    #[test]
    fn promote_idea_to_the_end_of_focus() {
        let (mut s, [.., i]) = sample();
        s.send_to(i, List::Focus, t(1)).unwrap();
        assert_eq!(focus(&s), ["a*", "b", "c", "i"]);
        assert_eq!(s.send_to(i, List::Focus, t(2)), Err(Error::Unchanged));
        ok(&s);
    }

    #[test]
    fn promote_without_title_takes_the_first_note_line() {
        let mut s = Store::new();
        let mut new = NewItem::new("");
        new.note = "\n- Farben aus dem System-Theme\n- Kontrast".into();
        let id = new.id;
        s.add(new, Target::Idea, t(0)).unwrap();
        assert_eq!(s.item(id).title, "");
        s.send_to(id, List::Focus, t(1)).unwrap();
        assert_eq!(s.item(id).title, "Farben aus dem System-Theme");
    }

    #[test]
    fn sending_the_active_task_away_clears_flags_and_break() {
        let (mut s, [a, b, ..]) = sample();
        s.start(b, t(1)).unwrap(); // b* a↩ c
        s.pause().unwrap();
        s.send_to(b, List::Idea, t(2)).unwrap();
        assert!(!s.on_break());
        assert_eq!(focus(&s), ["a↩", "c"]);
        s.send_to(a, List::Idea, t(3)).unwrap();
        assert_eq!(focus(&s), ["c"]);
        assert!(!s.item(a).last_active);
        ok(&s);
    }

    #[test]
    fn reopening_a_done_item_clears_done_at() {
        let (mut s, [_, b, ..]) = sample();
        s.finish(b, t(1)).unwrap();
        s.send_to(b, List::Focus, t(2)).unwrap();
        assert_eq!(s.item(b).done_at, None);
        assert_eq!(focus(&s), ["a*", "c", "b"]);
        ok(&s);
    }

    // --- Pause / Weiter ---

    #[test]
    fn pause_needs_an_active_task_and_resume_continues() {
        let (mut s, [a, ..]) = sample();
        s.pause().unwrap();
        assert!(s.on_break());
        assert_eq!(s.pause(), Err(Error::Unchanged));
        s.resume().unwrap();
        assert!(!s.on_break());
        assert_eq!(s.resume(), Err(Error::Unchanged));
        assert_eq!(s.active().map(|it| it.id), Some(a));
        s.finish(a, t(1)).unwrap();
        assert_eq!(s.pause(), Err(Error::NoActiveItem));
    }

    // --- Invariants ---

    #[test]
    fn from_parts_refuses_broken_data() {
        let (s, [_, b, ..]) = sample();
        let mut items = s
            .items()
            .iter()
            .map(|it| (**it).clone())
            .collect::<Vec<_>>();
        items.iter_mut().find(|it| it.id == b).unwrap().active = true;
        assert!(Store::from_parts(false, items).is_err());
        let (s, [a, ..]) = sample();
        let mut items = s
            .items()
            .iter()
            .map(|it| (**it).clone())
            .collect::<Vec<_>>();
        items.retain(|it| it.id != a);
        assert!(
            Store::from_parts(false, items.clone()).is_err(),
            "gap at order 0"
        );
        assert!(
            Store::from_parts(true, Vec::new()).is_err(),
            "break without active"
        );
    }

    #[test]
    fn to_back_puts_the_next_one_on_ready() {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Now);
        add(&mut s, "b", Target::Focus);
        s.pause().unwrap();
        s.to_back(a, t(2)).unwrap();
        assert_eq!(focus(&s), ["b", "a"]);
        assert!(s.active().is_none() && !s.on_break());
        assert_eq!(s.to_back(a, t(3)), Err(Error::Unchanged));
        let z = add(&mut s, "z", Target::Idea);
        assert_eq!(s.to_back(z, t(3)), Err(Error::Unchanged));
        s.check_invariants().unwrap();
    }

    #[test]
    fn ideas_have_an_order_of_their_own() {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Idea);
        let b = add(&mut s, "b", Target::Idea);
        add(&mut s, "c", Target::IdeaLast);
        let ideas = |s: &Store| {
            s.list(State::Idea)
                .iter()
                .map(|it| it.title.clone())
                .collect::<Vec<_>>()
        };
        // New ideas stand on top as before; "Eingereiht" puts one at the end.
        assert_eq!(ideas(&s), ["b", "a", "c"]);
        s.to_front(a, t(2)).unwrap();
        assert_eq!(ideas(&s), ["a", "b", "c"]);
        assert_eq!(s.to_front(a, t(3)), Err(Error::Unchanged));
        s.to_back(a, t(3)).unwrap();
        assert_eq!(ideas(&s), ["b", "c", "a"]);
        // Converted into a task and back, it arrives at the end of the other list.
        let f = add(&mut s, "f", Target::Focus);
        s.send_to(b, List::Focus, t(4)).unwrap();
        assert_eq!(focus(&s), ["f", "b"]);
        s.send_to(f, List::Idea, t(5)).unwrap();
        assert_eq!(ideas(&s), ["c", "a", "f"]);
        assert_eq!(s.to_front(b, t(6)), Err(Error::NotApplicable));
        // Sorting by hand works within #2 … n of the ideas, as in focus.
        s.move_by(f, -1).unwrap();
        assert_eq!(ideas(&s), ["c", "f", "a"]);
        let c = s.list(State::Idea)[0].id;
        assert_eq!(s.move_by(c, 1), Err(Error::NotApplicable));
        s.check_invariants().unwrap();
    }

    #[test]
    fn ideas_from_before_their_order_stand_newest_first() {
        let mut s = Store::new();
        add(&mut s, "old", Target::Idea);
        add(&mut s, "new", Target::Idea);
        let mut items: Vec<Item> = s.items().iter().map(|it| (**it).clone()).collect();
        for (n, it) in items.iter_mut().enumerate() {
            it.order = 0;
            it.created_at = t(n as u32);
        }
        let (s, changed) = Store::repaired(false, items);
        assert!(changed);
        let ideas: Vec<_> = s
            .list(State::Idea)
            .iter()
            .map(|it| (it.title.clone(), it.order))
            .collect();
        assert_eq!(ideas, [("new".to_string(), 0), ("old".to_string(), 1)]);
    }

    #[test]
    fn card_edits_change_one_item() {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Now);
        s.rename(a, "  new title ", t(1)).unwrap();
        assert_eq!(s.get(a).unwrap().title, "new title");
        assert_eq!(s.rename(a, "new title", t(2)), Err(Error::Unchanged));
        assert_eq!(s.rename(a, "  ", t(2)), Err(Error::EmptyName));
        s.set_note(a, "line".into(), t(3)).unwrap();
        s.add_check(a, "step", t(4)).unwrap();
        assert_eq!(s.add_check(a, " ", t(4)), Err(Error::EmptyName));
        let step = s.get(a).unwrap().checklist[0].id;
        s.toggle_check(a, step, t(5)).unwrap();
        assert!(s.get(a).unwrap().checklist[0].done);
        s.toggle_check(a, step, t(6)).unwrap();
        assert!(!s.get(a).unwrap().checklist[0].done);
        assert!(matches!(
            s.toggle_check(a, Id::generate(), t(6)),
            Err(Error::UnknownItem(_))
        ));
        s.check_invariants().unwrap();
    }

    #[test]
    fn brainstorm_thoughts_grow_the_list_and_links_become_resources() {
        let mut s = Store::new();
        let a = add(&mut s, "Idee", Target::Idea);
        s.brainstorm(a, "  erster Gedanke ", t(1)).unwrap();
        s.brainstorm(a, "zweiter", t(2)).unwrap();
        let texts = |s: &Store| -> Vec<String> {
            s.get(a)
                .unwrap()
                .checklist
                .iter()
                .map(|c| c.text.clone())
                .collect()
        };
        assert_eq!(texts(&s), ["erster Gedanke", "zweiter"]);
        assert!(s.get(a).unwrap().note.is_empty());
        s.brainstorm(a, "https://example.com/x", t(3)).unwrap();
        assert_eq!(s.get(a).unwrap().resources.len(), 1);
        assert_eq!(texts(&s), ["erster Gedanke", "zweiter"]);
        assert_eq!(s.brainstorm(a, "  ", t(4)), Err(Error::EmptyName));
        // An idea without a title takes its first bullet as title when it goes to focus.
        let mut new = NewItem::new("");
        new.note = String::new();
        let blank = new.id;
        s.add(new, Target::Idea, t(5)).unwrap();
        s.brainstorm(blank, "Stichwort", t(6)).unwrap();
        s.send_to(blank, List::Focus, t(7)).unwrap();
        assert_eq!(s.get(blank).unwrap().title, "Stichwort");
        s.check_invariants().unwrap();
    }

    #[test]
    fn set_checklist_keeps_ids_and_is_one_step() {
        let mut s = Store::new();
        let a = add(&mut s, "Aufgabe", Target::Focus);
        s.add_check(a, "Milch", t(1)).unwrap();
        s.add_check(a, "Brot", t(2)).unwrap();
        let before = s.get(a).unwrap().checklist.clone();
        let set = |s: &mut Store, text: &str| {
            s.apply(
                Action::SetChecklist {
                    id: a,
                    text: text.into(),
                },
                t(3),
            )
        };
        assert_eq!(set(&mut s, "[] Milch\n[] Brot"), Err(Error::Unchanged));
        set(&mut s, "[x] Brot\n[] Milch (Hafer)\n- Käse").unwrap();
        let now = &s.get(a).unwrap().checklist;
        assert_eq!(now.len(), 3);
        assert_eq!((now[0].id, now[0].done), (before[1].id, true));
        assert_eq!(
            (now[1].id, now[1].text.as_str()),
            (before[0].id, "Milch (Hafer)")
        );
        assert!(before.iter().all(|b| b.id != now[2].id));
        set(&mut s, "").unwrap();
        assert!(s.get(a).unwrap().checklist.is_empty());
        s.check_invariants().unwrap();
    }

    #[test]
    fn tasks_and_ideas_can_be_deleted() {
        let mut s = Store::default();
        let now = add(&mut s, "now", Target::Now);
        let next = add(&mut s, "next", Target::Focus);
        let idea = add(&mut s, "idea", Target::Idea);
        s.pause().unwrap();
        s.delete(now).unwrap();
        assert!(!s.on_break());
        assert_eq!(s.list(State::Focus)[0].id, next);
        s.delete(idea).unwrap();
        assert!(s.get(idea).is_none());
        s.check_invariants().unwrap();
    }

    #[test]
    fn resources_move_by_hand_not_by_use_and_can_be_removed() {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Now);
        s.add_resource(a, "https://example.com/1", t(1)).unwrap();
        s.add_resource(a, "https://example.com/2", t(1)).unwrap();
        let second = s.get(a).unwrap().resources[1].id;
        s.mark_used(a, second, t(5)).unwrap();
        // Opening does not reorder.
        assert_eq!(s.get(a).unwrap().resources[1].id, second);
        s.move_resource(a, second, -5, t(5)).unwrap();
        assert_eq!(s.get(a).unwrap().resources[0].id, second);
        assert_eq!(s.move_resource(a, second, -1, t(5)), Err(Error::Unchanged));
        s.remove_resource(a, second, t(6)).unwrap();
        assert_eq!(s.get(a).unwrap().resources.len(), 1);
        assert!(matches!(
            s.remove_resource(a, second, t(7)),
            Err(Error::UnknownItem(_))
        ));
        assert!(matches!(
            s.mark_used(a, second, t(7)),
            Err(Error::UnknownItem(_))
        ));
    }

    #[test]
    fn adding_a_resource_needs_a_link_path_or_mail() {
        let mut s = Store::new();
        let a = add(&mut s, "a", Target::Now);
        s.add_resource(a, " https://example.com/x ", t(1)).unwrap();
        assert_eq!(
            s.get(a).unwrap().resources[0].target,
            "https://example.com/x"
        );
        assert_eq!(
            s.add_resource(a, "https://example.com/x", t(2)),
            Err(Error::Unchanged)
        );
        assert_eq!(
            s.add_resource(a, "just words", t(2)),
            Err(Error::NotApplicable)
        );
    }

    // --- Ausarbeitung: Datum und Schritte bearbeiten ---

    #[test]
    fn date_is_noted_and_cleared_without_other_effect() {
        let (mut s, [a, b, ..]) = sample();
        let day = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap();
        s.set_date(b, Some(day), t(3)).unwrap();
        assert_eq!(s.item(b).date, Some(day));
        assert_eq!(s.item(b).state, State::Focus);
        assert_eq!(s.set_date(b, Some(day), t(4)), Err(Error::Unchanged));
        s.set_date(b, None, t(5)).unwrap();
        assert_eq!(s.item(b).date, None);
        assert_eq!(s.set_date(a, None, t(6)), Err(Error::Unchanged));
        ok(&s);
    }

    #[test]
    fn steps_can_be_reworded_and_removed() {
        let (mut s, [a, ..]) = sample();
        s.add_check(a, "eins", t(1)).unwrap();
        s.add_check(a, "zwei", t(2)).unwrap();
        let first = s.item(a).checklist[0].id;
        let second = s.item(a).checklist[1].id;
        s.rename_check(a, first, "  erstens ", t(3)).unwrap();
        assert_eq!(s.item(a).checklist[0].text, "erstens");
        assert_eq!(
            s.rename_check(a, first, "erstens", t(4)),
            Err(Error::Unchanged)
        );
        assert_eq!(s.rename_check(a, first, "  ", t(4)), Err(Error::EmptyName));
        s.remove_check(a, first, t(5)).unwrap();
        assert_eq!(s.item(a).checklist.len(), 1);
        assert_eq!(s.item(a).checklist[0].id, second);
        assert_eq!(
            s.remove_check(a, first, t(6)),
            Err(Error::UnknownItem(first))
        );
        ok(&s);
    }
}
