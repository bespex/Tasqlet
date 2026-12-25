//! The bridge from the Tasqlet core to the Android app (UniFFI). It only translates: the rules,
//! the data model, undo and the storage are in `tasqlet-core` (Tasqlet-Android `CLAUDE.md`, A1).
//!
//! The lists hold open entries only; done ones are reached through the search (A57), as on the desktop.

uniffi::setup_scaffolding!();

pub mod sync;

use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{Local, NaiveDate, Utc};
use tasqlet_core::cleanup;
use tasqlet_core::markdown::preview_lines;
use tasqlet_core::quick;
use tasqlet_core::resources::{classify, smart_label};
use tasqlet_core::search::{self, Scope};
use tasqlet_core::storage::Storage;
use tasqlet_core::sync::has_conflict_copy;
use tasqlet_core::{
    Action, Error as CoreError, Id, Item, List, NewItem, NewResource, Session, State, Target,
    title_icon,
};

/// The lists the phone shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ListKind {
    Focus,
    Idea,
}

/// Which entries the search looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SearchScope {
    All,
    Open,
    Done,
}

/// What the search shows (core `search::find`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Found {
    /// There were no words: these are the entries finished last.
    pub recent: bool,
    pub entries: Vec<Entry>,
}

/// How long ago an entry has to be finished to be cleared (D78).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Age {
    Year,
    SixMonths,
    ThreeMonths,
    Month,
    Week,
}

impl From<cleanup::Age> for Age {
    fn from(age: cleanup::Age) -> Self {
        match age {
            cleanup::Age::Year => Self::Year,
            cleanup::Age::SixMonths => Self::SixMonths,
            cleanup::Age::ThreeMonths => Self::ThreeMonths,
            cleanup::Age::Month => Self::Month,
            cleanup::Age::Week => Self::Week,
        }
    }
}

impl From<Age> for cleanup::Age {
    fn from(age: Age) -> Self {
        match age {
            Age::Year => Self::Year,
            Age::SixMonths => Self::SixMonths,
            Age::ThreeMonths => Self::ThreeMonths,
            Age::Month => Self::Month,
            Age::Week => Self::Week,
        }
    }
}

/// How many finished entries are older than `age`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct OldDone {
    pub age: Age,
    pub count: u32,
}

/// A step of an entry's checklist.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Step {
    pub id: String,
    pub text: String,
    pub done: bool,
}

/// A line of preview under the title in the lists (INHALT 4.11): open points of the list first, then the
/// description without Markdown.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PreviewLine {
    pub text: String,
    /// Shown with a point: a point of the list, or a bullet of the description.
    pub point: bool,
}

/// A link, file or mail attached to an entry, with the label the desktop shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Link {
    pub id: String,
    pub label: String,
    pub target: String,
}

/// An entry as the lists and the search show it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Entry {
    pub id: String,
    /// The title as typed.
    pub title: String,
    /// The emoji the title starts with, shown in place of the number (A33).
    pub icon: Option<String>,
    /// The title to show, without that emoji and without Markdown; an entry without a title gets
    /// one from its description or its first point (INHALT 4.9).
    pub label: String,
    /// The list it stands in; of no meaning once it is done.
    pub list: ListKind,
    /// When it was finished (milliseconds since 1970); `None` for an open entry.
    pub done_ms: Option<i64>,
    /// The task being worked on.
    pub active: bool,
    /// The task that was active before the current one.
    pub last_active: bool,
    pub note: String,
    pub steps: Vec<Step>,
    pub links: Vec<Link>,
    /// The day noted with it (`2026-12-26`); only shown, never evaluated (D2).
    pub date: Option<String>,
    /// When the entry was captured (milliseconds since 1970), shown on the opened entry.
    pub created_ms: i64,
    /// When the entry was last changed (milliseconds since 1970), shown on the opened entry.
    pub updated_ms: i64,
    /// Marked as waiting since then (A45): a mark on a focus task, never on the active one.
    pub waiting_ms: Option<i64>,
    /// Set aside from focus since then (A45): an idea that was a task; shown above the ideas.
    pub parked_ms: Option<i64>,
    /// Taken into focus before (A45): the badge is half filled.
    pub started: bool,
    /// Up to two lines of preview; the density of the list decides how many it shows.
    pub preview: Vec<PreviewLine>,
    /// The description holds a conflict copy not merged yet (INHALT 4.8).
    pub conflict: bool,
}

/// What the lists show: focus and ideas, each in its order (A48).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Overview {
    pub entries: Vec<Entry>,
    pub on_break: bool,
    pub can_undo: bool,
    /// Focus tasks that do not wait: the number the head shows (it informs, it is no goal).
    pub focus_count: u32,
    /// Tasks finished today, local day: a confirmation, no goal (A45).
    pub done_today: u32,
}

/// A captured entry: its id and the lists with it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Captured {
    pub id: String,
    pub overview: Overview,
}

/// What Enter does in the description after the text left of the cursor (core `list_enter`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum ListEnter {
    /// Not in a list: a plain new line.
    Plain,
    /// The new line starts with `prefix`.
    Continue { prefix: String },
    /// An empty point: its line becomes `line` and no new line follows.
    End { line: String },
}

/// Enter in the description: go on with a list, or end it (INHALT 3.4).
#[uniffi::export]
pub fn list_enter(left: String) -> ListEnter {
    match tasqlet_core::markdown::list_enter(&left) {
        tasqlet_core::markdown::ListEnter::Plain => ListEnter::Plain,
        tasqlet_core::markdown::ListEnter::Continue(prefix) => ListEnter::Continue { prefix },
        tasqlet_core::markdown::ListEnter::End(line) => ListEnter::End { line },
    }
}

/// What the quick-entry parser reads in the text of "Neu", to show before saving.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Typed {
    /// The title without what was recognised.
    pub title: String,
    /// The day noted with `!morgen` and the like (`2026-12-26`).
    pub date: Option<String>,
    /// The labels of the links, files and mails.
    pub links: Vec<String>,
    /// Nothing that could be saved.
    pub empty: bool,
}

#[uniffi::export]
pub fn read_typed(text: String) -> Typed {
    let entry = quick::parse(&text, Local::now().date_naive());
    Typed {
        empty: entry.is_empty(),
        title: entry.title,
        date: entry.date.map(|d| d.to_string()),
        links: entry
            .resources
            .iter()
            .map(|r| smart_label(&r.target))
            .collect(),
    }
}

/// Text shared by another app, taken apart by the core (`quick::shared`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Shared {
    pub title: String,
    pub note: String,
    pub addition: String,
    pub links: Vec<String>,
}

#[uniffi::export]
pub fn read_shared(text: String, subject: String) -> Shared {
    let s = quick::shared(&text, &subject);
    Shared {
        title: s.title,
        note: s.note,
        addition: s.addition,
        links: s.links,
    }
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    /// The data folder cannot be used or its files cannot be read or written.
    #[error("{detail}")]
    Storage { detail: String },
    /// The core refused the action (an unknown entry, nothing to undo, …); nothing changed.
    #[error("{detail}")]
    Refused { detail: String },
}

pub(crate) fn storage_error(e: impl std::fmt::Display) -> FfiError {
    FfiError::Storage {
        detail: e.to_string(),
    }
}

pub(crate) fn refused(e: impl std::fmt::Display) -> FfiError {
    FfiError::Refused {
        detail: e.to_string(),
    }
}

/// "Fokus" and "Eingereiht" of "Neu" (A48): on top or at the end of the tasks or the ideas.
fn target(task: bool, front: bool) -> Target {
    match (task, front) {
        (true, true) => Target::Now,
        (true, false) => Target::Focus,
        (false, true) => Target::Idea,
        (false, false) => Target::IdeaLast,
    }
}

fn id(text: &str) -> Result<Id, FfiError> {
    text.parse().map_err(refused)
}

/// The entries of the data folder with their undo history. Every change is saved right away;
/// a change that cannot be saved is taken back.
#[derive(uniffi::Object)]
pub struct Tasks {
    storage: Storage,
    session: Mutex<Session>,
    /// Held during a sync round: one at a time.
    round: Mutex<()>,
}

#[uniffi::export]
impl Tasks {
    /// Open the data folder `dir`; an empty folder has no entries.
    #[uniffi::constructor]
    pub fn open(dir: String) -> Result<Arc<Self>, FfiError> {
        let storage = Storage::open(&dir).map_err(storage_error)?;
        let store = storage.load().map_err(storage_error)?.store;
        Ok(Arc::new(Self {
            storage,
            session: Mutex::new(Session::new(store)),
            round: Mutex::new(()),
        }))
    }

    /// What the lists show now.
    pub fn overview(&self) -> Overview {
        overview(&self.lock())
    }

    /// The entries in `scope` that match `query`, best first, found by the desktop's search (every
    /// word has to occur); without words those finished last.
    pub fn search(&self, query: String, scope: SearchScope) -> Found {
        let scope = match scope {
            SearchScope::All => Scope::All,
            SearchScope::Open => Scope::Open,
            SearchScope::Done => Scope::Done,
        };
        let session = self.lock();
        let found = search::find(session.store(), &query, scope);
        Found {
            recent: found.recent,
            entries: found.items.into_iter().map(entry).collect(),
        }
    }

    /// "Wieder öffnen" (A57): a finished entry becomes a task at the end of "Danach".
    pub fn reopen(&self, id_: String) -> Result<Overview, FfiError> {
        self.send_to(id_, ListKind::Focus)
    }

    /// How many finished entries are older than each age, the longest first (D78).
    pub fn old_done(&self) -> Vec<OldDone> {
        cleanup::counts(self.lock().store(), Local::now())
            .into_iter()
            .map(|(age, count)| OldDone {
                age: age.into(),
                count: u32::try_from(count).unwrap_or(u32::MAX),
            })
            .collect()
    }

    /// Delete the finished entries older than `age` (D78), as one step for undo.
    pub fn clear_done(&self, age: Age) -> Result<Overview, FfiError> {
        let before = cleanup::Age::from(age).cutoff(Local::now());
        self.act(Action::ClearDone { before })
    }

    /// "Übernehmen": make the entry the active task on #1.
    pub fn start(&self, id_: String) -> Result<Overview, FfiError> {
        self.act(Action::Start(id(&id_)?))
    }

    /// "In den Fokus nehmen" (A48): a task becomes the active one on #1, an idea goes to the top
    /// of the ideas and stays an idea.
    pub fn take_into_focus(&self, id_: String) -> Result<Overview, FfiError> {
        let id = id(&id_)?;
        let idea = self.lock().store().get(id).map(|it| it.state) == Some(State::Idea);
        self.act(if idea {
            Action::ToFront(id)
        } else {
            Action::Start(id)
        })
    }

    /// "Zurückstellen" (A48): to the end of its own list, task or idea; the next one moves up.
    pub fn to_back(&self, id_: String) -> Result<Overview, FfiError> {
        self.act(Action::ToBack(id(&id_)?))
    }

    /// Shared text as a new entry (A55), taken as it is: a `!` in foreign text means nothing. As a task or as an idea, on top ("Fokus") or at the
    /// end ("Eingereiht"). A task on top is taken into focus. Returns the new entry's id.
    pub fn add_entry(
        &self,
        title: String,
        note: String,
        task: bool,
        front: bool,
        links: Vec<String>,
    ) -> Result<Captured, FfiError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(FfiError::Refused {
                detail: "a new entry needs a title".into(),
            });
        }
        let target = target(task, front);
        let mut item = NewItem::new(title);
        item.note = note.trim().to_owned();
        item.resources = links
            .into_iter()
            .filter_map(|target| {
                classify(&target).map(|kind| NewResource {
                    kind,
                    target,
                    label: None,
                })
            })
            .collect();
        let id = item.id.to_string();
        let overview = self.act(Action::Add { item, target })?;
        Ok(Captured { id, overview })
    }

    /// Add shared text and links to an existing entry, as one step for undo. `subject` names a
    /// single link. Nothing new changes nothing and is refused.
    pub fn add_shared(
        &self,
        id_: String,
        addition: String,
        links: Vec<String>,
        subject: String,
    ) -> Result<Overview, FfiError> {
        let id = id(&id_)?;
        let mut session = self.lock();
        let before = session.store().clone();
        session
            .apply_with(|store| store.take_shared(id, &addition, &links, &subject, Utc::now()))
            .map_err(refused)?;
        if let Err(e) = self.storage.save(session.store()) {
            session.replace(before);
            return Err(storage_error(e));
        }
        Ok(overview(&session))
    }

    /// "Erledigt".
    pub fn finish(&self, id_: String) -> Result<Overview, FfiError> {
        self.act(Action::Finish(id(&id_)?))
    }

    /// Tick or untick a step.
    pub fn toggle_step(&self, id_: String, step: String) -> Result<Overview, FfiError> {
        self.act(Action::ToggleCheck {
            id: id(&id_)?,
            check: id(&step)?,
        })
    }

    /// Add a step to the end of the checklist; blank text is ignored.
    pub fn add_step(&self, id_: String, text: String) -> Result<Overview, FfiError> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(self.overview());
        }
        self.act(Action::AddCheck {
            id: id(&id_)?,
            text: text.to_owned(),
        })
    }

    /// Capture what was typed into "Neu", read by the desktop's quick-entry parser ([`read_typed`]):
    /// the first line is the title, the other lines the description, links become links, `!morgen`
    /// notes a date. A task or an idea, on top of its list (`front`) or at its end.
    pub fn capture(&self, text: String, task: bool, front: bool) -> Result<Captured, FfiError> {
        let entry = quick::parse(&text, Local::now().date_naive());
        if entry.is_empty() {
            return Err(FfiError::Refused {
                detail: "nothing to capture".into(),
            });
        }
        let target = target(task, front);
        let item = entry.into_new_item(target);
        let id = item.id.to_string();
        let overview = self.act(Action::Add { item, target })?;
        Ok(Captured { id, overview })
    }

    /// Note a day (`2026-12-26`) or clear it. Only noted, never evaluated (D2).
    pub fn set_date(&self, id_: String, date: Option<String>) -> Result<Overview, FfiError> {
        let date = date
            .map(|d| d.parse::<NaiveDate>().map_err(refused))
            .transpose()?;
        self.act(Action::SetDate {
            id: id(&id_)?,
            date,
        })
    }

    /// Change the title while typing; not a step of its own for undo. A blank title (refused
    /// for tasks) and an unchanged one are ignored.
    pub fn rename(&self, id_: String, title: String) -> Result<Overview, FfiError> {
        self.edit(Action::Rename {
            id: id(&id_)?,
            title,
        })
    }

    /// Replace the note while typing; not a step of its own for undo.
    pub fn set_note(&self, id_: String, note: String) -> Result<Overview, FfiError> {
        self.edit(Action::SetNote {
            id: id(&id_)?,
            note,
        })
    }

    /// Change a step's wording while typing; blank text is ignored.
    pub fn rename_step(
        &self,
        id_: String,
        step: String,
        text: String,
    ) -> Result<Overview, FfiError> {
        self.edit(Action::RenameCheck {
            id: id(&id_)?,
            check: id(&step)?,
            text,
        })
    }

    /// Move a step up (negative) or down by `delta` places; one undo step.
    pub fn move_step(&self, id_: String, step: String, delta: i32) -> Result<Overview, FfiError> {
        self.act(Action::MoveCheck {
            id: id(&id_)?,
            check: id(&step)?,
            delta,
        })
    }

    /// Take a step off the checklist.
    pub fn remove_step(&self, id_: String, step: String) -> Result<Overview, FfiError> {
        self.act(Action::RemoveCheck {
            id: id(&id_)?,
            check: id(&step)?,
        })
    }

    /// Attach a link, file or mail; the core decides what it is and refuses anything else.
    pub fn add_link(&self, id_: String, target: String) -> Result<Overview, FfiError> {
        self.act(Action::AddResource {
            id: id(&id_)?,
            target,
        })
    }

    /// Take a link off the entry.
    pub fn remove_link(&self, id_: String, link: String) -> Result<Overview, FfiError> {
        self.act(Action::RemoveResource {
            id: id(&id_)?,
            resource: id(&link)?,
        })
    }

    /// Move the entry to the end of another list.
    pub fn send_to(&self, id_: String, list: ListKind) -> Result<Overview, FfiError> {
        let list = match list {
            ListKind::Focus => List::Focus,
            ListKind::Idea => List::Idea,
        };
        self.act(Action::SendTo {
            id: id(&id_)?,
            list,
        })
    }

    /// Throw the entry away; undo brings it back.
    pub fn delete(&self, id_: String) -> Result<Overview, FfiError> {
        self.act(Action::Delete(id(&id_)?))
    }

    /// Mark the task as waiting ("wartet") or lift the mark; marking sends it to the end of "Danach".
    pub fn set_waiting(&self, id_: String, waiting: bool) -> Result<Overview, FfiError> {
        self.act(Action::SetWaiting {
            id: id(&id_)?,
            waiting,
        })
    }

    /// "Ist noch eine Idee": a set-aside task becomes an ordinary idea.
    pub fn unpark(&self, id_: String) -> Result<Overview, FfiError> {
        self.act(Action::Unpark(id(&id_)?))
    }

    /// The open steps of a task that was just finished as a new task at the end of "Danach".
    pub fn split_rest(&self, id_: String, note: String) -> Result<Overview, FfiError> {
        self.act(Action::SplitRest {
            id: id(&id_)?,
            note,
        })
    }

    /// Take the last change back.
    pub fn undo(&self) -> Result<Overview, FfiError> {
        let mut session = self.lock();
        let before = session.store().clone();
        session.undo().map_err(refused)?;
        if let Err(e) = self.storage.save(session.store()) {
            // The undone step cannot be redone; keep what is on disk and drop the history.
            session.replace(before);
            return Err(storage_error(e));
        }
        Ok(overview(&session))
    }
}

impl Tasks {
    fn lock(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Carry out a continuous edit (typing) and save. What the core refuses as blank or
    /// unchanged changes nothing and is no error: the text field keeps what was typed.
    fn edit(&self, action: Action) -> Result<Overview, FfiError> {
        let mut session = self.lock();
        match session.edit(action, Utc::now()) {
            Ok(()) => self.storage.save(session.store()).map_err(storage_error)?,
            Err(CoreError::EmptyName | CoreError::Unchanged) => {}
            Err(e) => return Err(refused(e)),
        }
        Ok(overview(&session))
    }

    /// Carry out an action and save; an action that cannot be saved is taken back.
    fn act(&self, action: Action) -> Result<Overview, FfiError> {
        let mut session = self.lock();
        session.apply(action, Utc::now()).map_err(refused)?;
        if let Err(e) = self.storage.save(session.store()) {
            let _ = session.undo();
            return Err(storage_error(e));
        }
        Ok(overview(&session))
    }
}

fn overview(session: &Session) -> Overview {
    let store = session.store();
    let entries = [State::Focus, State::Idea]
        .into_iter()
        .flat_map(|state| store.list(state))
        .map(entry)
        .collect();
    Overview {
        entries,
        on_break: store.on_break(),
        can_undo: session.can_undo(),
        focus_count: u32::try_from(store.overview().focus_count).unwrap_or(u32::MAX),
        done_today: u32::try_from(store.done_today(Local::now())).unwrap_or(u32::MAX),
    }
}

fn entry(it: &Item) -> Entry {
    let shown = it.effective_title();
    let (icon, label) = match title_icon(&shown) {
        Some((icon, rest)) => (Some(icon.to_owned()), rest.to_owned()),
        None => (None, shown.clone()),
    };
    Entry {
        id: it.id.to_string(),
        title: it.title.clone(),
        icon,
        label,
        list: match it.state {
            State::Idea => ListKind::Idea,
            State::Focus | State::Done => ListKind::Focus,
        },
        done_ms: (it.state == State::Done)
            .then(|| it.done_at.unwrap_or(it.updated_at).timestamp_millis()),
        active: it.active,
        last_active: it.last_active,
        note: it.note.clone(),
        date: it.date.map(|d| d.to_string()),
        created_ms: it.created_at.timestamp_millis(),
        updated_ms: it.updated_at.timestamp_millis(),
        waiting_ms: it.waiting_since.map(|at| at.timestamp_millis()),
        parked_ms: it.parked_at.map(|at| at.timestamp_millis()),
        started: it.started_at.is_some(),
        preview: preview_lines(it, 2)
            .into_iter()
            .map(|l| PreviewLine {
                text: l.text,
                point: l.point,
            })
            .collect(),
        conflict: has_conflict_copy(&it.note),
        steps: it
            .checklist
            .iter()
            .map(|c| Step {
                id: c.id.to_string(),
                text: c.text.clone(),
                done: c.done,
            })
            .collect(),
        links: it
            .resources
            .iter()
            .map(|r| Link {
                id: r.id.to_string(),
                label: r.shown_label(),
                target: r.target.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tasqlet_core::{Store, Target};

    /// A folder with: report (active, two steps), call, plants, garden (idea) and a done
    /// entry.
    fn folder() -> (tempfile::TempDir, Arc<Tasks>) {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::new();
        let now = Utc::now();
        let mut report = NewItem::new("Write report");
        report.checklist = vec!["outline".into(), "draft".into()];
        store.add(report, Target::Now, now).unwrap();
        store
            .add(NewItem::new("Call Anna"), Target::Focus, now)
            .unwrap();
        store
            .add(NewItem::new("Water plants"), Target::Focus, now)
            .unwrap();
        store
            .add(NewItem::new("Garden idea"), Target::Idea, now)
            .unwrap();
        let done = NewItem::new("Book train");
        let done_id = done.id;
        store.add(done, Target::Focus, now).unwrap();
        store.apply(Action::Finish(done_id), now).unwrap();
        Storage::open(dir.path()).unwrap().save(&store).unwrap();
        let tasks = Tasks::open(dir.path().display().to_string()).unwrap();
        (dir, tasks)
    }

    fn titles(o: &Overview) -> Vec<(&str, ListKind)> {
        o.entries
            .iter()
            .map(|e| (e.title.as_str(), e.list))
            .collect()
    }

    fn by_title<'a>(o: &'a Overview, title: &str) -> &'a Entry {
        o.entries.iter().find(|e| e.title == title).unwrap()
    }

    /// What a fresh start reads from the folder.
    fn reread(dir: &tempfile::TempDir) -> Overview {
        Tasks::open(dir.path().display().to_string())
            .unwrap()
            .overview()
    }

    #[test]
    fn shows_open_entries_but_not_done_ones() {
        let (_dir, tasks) = folder();
        let o = tasks.overview();
        assert_eq!(
            titles(&o),
            [
                ("Write report", ListKind::Focus),
                ("Call Anna", ListKind::Focus),
                ("Water plants", ListKind::Focus),
                ("Garden idea", ListKind::Idea),
            ]
        );
        let report = &o.entries[0];
        assert!(report.active);
        assert_eq!(report.steps.len(), 2);
        assert!(!o.can_undo);
    }

    #[test]
    fn the_search_finds_done_entries_too_and_reopens_them() {
        let (dir, tasks) = folder();
        let found = |query: &str, scope| -> Vec<String> {
            tasks
                .search(query.into(), scope)
                .entries
                .into_iter()
                .map(|e| e.title)
                .collect()
        };
        assert_eq!(found("DRAFT", SearchScope::Open), ["Write report"]);
        assert_eq!(found("garden", SearchScope::All), ["Garden idea"]);
        assert!(found("garden", SearchScope::Done).is_empty());
        assert!(found("train", SearchScope::Open).is_empty());
        assert!(found("  ", SearchScope::Open).is_empty());
        // Without words: what was finished last.
        let recent = tasks.search("  ".into(), SearchScope::All);
        assert!(recent.recent);
        let train = &recent.entries[0];
        assert_eq!(train.title, "Book train");
        assert!(train.done_ms.is_some());
        assert_eq!(found("train", SearchScope::Done), ["Book train"]);

        let o = tasks.reopen(train.id.clone()).unwrap();
        assert_eq!(o.done_today, 0);
        assert_eq!(titles(&o)[3], ("Book train", ListKind::Focus));
        assert!(by_title(&reread(&dir), "Book train").done_ms.is_none());
        let o = tasks.undo().unwrap();
        assert!(o.entries.iter().all(|e| e.title != "Book train"));
    }

    #[test]
    fn old_done_entries_are_counted_cleared_and_brought_back() {
        let (dir, tasks) = folder();
        drop(tasks);
        let storage = Storage::open(dir.path()).unwrap();
        let mut store = storage.load().unwrap().store;
        let old = NewItem::new("Old report");
        let id = old.id;
        let then = Utc::now() - chrono::Duration::days(40);
        store.add(old, Target::Focus, then).unwrap();
        store.apply(Action::Finish(id), then).unwrap();
        storage.save(&store).unwrap();
        let tasks = Tasks::open(dir.path().display().to_string()).unwrap();

        let counts = |tasks: &Tasks| tasks.old_done().iter().map(|c| c.count).collect::<Vec<_>>();
        assert_eq!(tasks.old_done()[0].age, Age::Year);
        assert_eq!(counts(&tasks), [0, 0, 0, 1, 1]);
        assert!(matches!(
            tasks.clear_done(Age::Year),
            Err(FfiError::Refused { .. })
        ));
        let before = titles(&tasks.overview())
            .iter()
            .map(|t| t.0.to_owned())
            .collect::<Vec<_>>();
        let o = tasks.clear_done(Age::Week).unwrap();
        assert!(titles(&o).iter().map(|t| t.0).eq(before));
        assert_eq!(counts(&tasks), [0; 5]);
        // What was finished today stays.
        assert_eq!(o.done_today, 1);
        tasks.undo().unwrap();
        assert_eq!(counts(&tasks), [0, 0, 0, 1, 1]);
    }

    #[test]
    fn an_emoji_at_the_start_of_the_title_becomes_the_icon() {
        let (_dir, tasks) = folder();
        let call = by_title(&tasks.overview(), "Call Anna").id.clone();
        let (icon, label) = {
            let mut session = tasks.lock();
            let id = id(&call).unwrap();
            session
                .apply(
                    Action::Rename {
                        id,
                        title: "📞 Call Anna".into(),
                    },
                    Utc::now(),
                )
                .unwrap();
            let o = overview(&session);
            let e = o.entries.iter().find(|e| e.id == call).unwrap().clone();
            (e.icon, e.label)
        };
        assert_eq!((icon.as_deref(), label.as_str()), (Some("📞"), "Call Anna"));
        let plants = by_title(&tasks.overview(), "Water plants").clone();
        assert_eq!((plants.icon, plants.label.as_str()), (None, "Water plants"));
    }

    #[test]
    fn an_empty_folder_has_no_entries() {
        let dir = tempfile::tempdir().unwrap();
        assert!(reread(&dir).entries.is_empty());
    }

    #[test]
    fn starting_an_entry_saves_it_and_undo_takes_it_back() {
        let (dir, tasks) = folder();
        let call = by_title(&tasks.overview(), "Call Anna").id.clone();
        let o = tasks.start(call).unwrap();
        assert_eq!(o.entries[0].title, "Call Anna");
        assert!(o.entries[0].active);
        assert!(by_title(&o, "Write report").last_active);
        assert!(o.can_undo);
        assert_eq!(reread(&dir).entries[0].title, "Call Anna");

        let o = tasks.undo().unwrap();
        assert_eq!(o.entries[0].title, "Write report");
        assert_eq!(reread(&dir).entries[0].title, "Write report");
    }

    /// The former lists "Zwischendurch" and "Delegiert" are gone (A44): what an older version left
    /// in the folder stands at the end of "Danach", nothing is lost.
    #[test]
    fn entries_of_former_lists_stand_at_the_end_of_focus() {
        let (dir, tasks) = folder();
        drop(tasks);
        let file = dir.path().join("items.json");
        let old = std::fs::read_to_string(&file).unwrap();
        let mut json: serde_json::Value = serde_json::from_str(&old).unwrap();
        for it in json["items"].as_array_mut().unwrap() {
            match it["title"].as_str().unwrap() {
                "Call Anna" => {
                    it["state"] = "delegated".into();
                    it["delegated_to"] = "Anna".into();
                }
                "Water plants" => {
                    it["state"] = "intermezzo".into();
                    it["order"] = 0.into();
                }
                _ => {}
            }
        }
        std::fs::write(&file, json.to_string()).unwrap();
        let o = reread(&dir);
        assert_eq!(
            titles(&o),
            [
                ("Write report", ListKind::Focus),
                ("Water plants", ListKind::Focus),
                ("Call Anna", ListKind::Focus),
                ("Garden idea", ListKind::Idea),
            ]
        );
        assert!(by_title(&o, "Call Anna").note.contains("Anna"));
    }

    #[test]
    fn a_finished_entry_leaves_the_lists_but_stays_in_the_data() {
        let (dir, tasks) = folder();
        let plants = by_title(&tasks.overview(), "Water plants").id.clone();
        let o = tasks.finish(plants.clone()).unwrap();
        assert!(o.entries.iter().all(|e| e.id != plants));
        let store = Storage::open(dir.path()).unwrap().load().unwrap().store;
        let it = store.items().iter().find(|i| i.id.to_string() == plants);
        assert_eq!(it.unwrap().state, State::Done);
    }

    #[test]
    fn waiting_set_aside_and_started_marks_are_shown_and_counted() {
        let (_dir, tasks) = folder();
        let o = tasks.overview();
        let report = by_title(&o, "Write report").id.clone();
        let call = by_title(&o, "Call Anna").id.clone();
        assert!(by_title(&o, "Write report").started, "taken into focus");
        assert!(!by_title(&o, "Call Anna").started);
        assert_eq!(o.focus_count, 3);
        // Waiting: to the end, not counted, lifts again.
        let o = tasks.set_waiting(call.clone(), true).unwrap();
        assert!(by_title(&o, "Call Anna").waiting_ms.is_some());
        assert_eq!(o.focus_count, 2);
        assert_eq!(titles(&o)[2], ("Call Anna", ListKind::Focus));
        let o = tasks.set_waiting(call, false).unwrap();
        assert!(by_title(&o, "Call Anna").waiting_ms.is_none());
        assert_eq!(o.focus_count, 3);
        // Set aside from focus, not an idea captured as one; "Ist noch eine Idee" lifts it.
        let o = tasks.send_to(report.clone(), ListKind::Idea).unwrap();
        assert!(by_title(&o, "Write report").parked_ms.is_some());
        assert!(by_title(&o, "Garden idea").parked_ms.is_none());
        let o = tasks.unpark(report).unwrap();
        assert!(by_title(&o, "Write report").parked_ms.is_none());
    }

    #[test]
    fn done_today_counts_and_the_rest_becomes_a_new_task() {
        let (_dir, tasks) = folder();
        let o = tasks.overview();
        assert_eq!(o.done_today, 1, "the entry finished by the fixture");
        let report = by_title(&o, "Write report").id.clone();
        let o = tasks.finish(report.clone()).unwrap();
        assert_eq!(o.done_today, 2);
        let o = tasks.split_rest(report, "Rest of it".into()).unwrap();
        let focus: Vec<_> = o
            .entries
            .iter()
            .filter(|e| e.list == ListKind::Focus)
            .collect();
        assert_eq!(
            focus.last().map(|e| e.title.as_str()),
            Some("Write report (Rest)")
        );
        assert_eq!(by_title(&o, "Write report (Rest)").steps.len(), 2);
        assert_eq!(by_title(&o, "Write report (Rest)").note, "Rest of it");
        let o = tasks.undo().unwrap();
        assert!(o.entries.iter().all(|e| e.title != "Write report (Rest)"));
        assert_eq!(tasks.undo().unwrap().done_today, 1);
    }

    #[test]
    fn steps_are_ticked_and_added() {
        let (dir, tasks) = folder();
        let report = by_title(&tasks.overview(), "Write report").clone();
        let o = tasks
            .toggle_step(report.id.clone(), report.steps[0].id.clone())
            .unwrap();
        assert!(by_title(&o, "Write report").steps[0].done);
        let o = tasks.add_step(report.id.clone(), "  send ".into()).unwrap();
        let texts: Vec<_> = by_title(&o, "Write report")
            .steps
            .iter()
            .map(|s| s.text.as_str())
            .collect();
        assert_eq!(texts, ["outline", "draft", "send"]);
        tasks.add_step(report.id, "   ".into()).unwrap();
        assert_eq!(by_title(&reread(&dir), "Write report").steps.len(), 3);
    }

    #[test]
    fn editing_is_saved_but_is_no_undo_step() {
        let (dir, tasks) = folder();
        let report = by_title(&tasks.overview(), "Write report").clone();
        tasks
            .rename(report.id.clone(), "🧾 Write the report ".into())
            .unwrap();
        tasks
            .set_note(report.id.clone(), "for Anna".into())
            .unwrap();
        tasks
            .rename_step(report.id.clone(), report.steps[0].id.clone(), "plan".into())
            .unwrap();
        // Blank text is ignored while typing.
        tasks.rename(report.id.clone(), "  ".into()).unwrap();
        tasks
            .rename_step(report.id.clone(), report.steps[1].id.clone(), "".into())
            .unwrap();
        let o = reread(&dir);
        let e = o.entries.iter().find(|e| e.id == report.id).unwrap();
        assert_eq!(e.title, "🧾 Write the report");
        assert_eq!(e.note, "for Anna");
        let steps: Vec<_> = e.steps.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(steps, ["plan", "draft"]);
        assert!(!tasks.overview().can_undo);
    }

    #[test]
    fn steps_and_links_are_removed_and_links_added() {
        let (dir, tasks) = folder();
        let report = by_title(&tasks.overview(), "Write report").clone();
        tasks
            .remove_step(report.id.clone(), report.steps[0].id.clone())
            .unwrap();
        let o = tasks
            .add_link(report.id.clone(), "https://example.org/report".into())
            .unwrap();
        let link = by_title(&o, "Write report").links[0].clone();
        assert_eq!(link.target, "https://example.org/report");
        assert!(matches!(
            tasks.add_link(report.id.clone(), "no link at all".into()),
            Err(FfiError::Refused { .. })
        ));
        let o = tasks.remove_link(report.id.clone(), link.id).unwrap();
        let e = by_title(&o, "Write report");
        assert!(e.links.is_empty());
        assert_eq!(e.steps.len(), 1);
        assert_eq!(by_title(&reread(&dir), "Write report").steps.len(), 1);
    }

    #[test]
    fn an_entry_is_moved_to_another_list_and_deleted() {
        let (dir, tasks) = folder();
        let call = by_title(&tasks.overview(), "Call Anna").id.clone();
        let o = tasks.send_to(call.clone(), ListKind::Idea).unwrap();
        assert_eq!(by_title(&o, "Call Anna").list, ListKind::Idea);
        let o = tasks.delete(call.clone()).unwrap();
        assert!(o.entries.iter().all(|e| e.id != call));
        assert!(reread(&dir).entries.iter().all(|e| e.id != call));
        let o = tasks.undo().unwrap();
        assert_eq!(by_title(&o, "Call Anna").list, ListKind::Idea);
    }

    #[test]
    fn a_capture_is_parsed_like_on_the_desktop_and_lands_in_its_list() {
        let (dir, tasks) = folder();
        let c = tasks
            .capture(
                "Angebot @Ben prüfen https://example.org/offer\n- Preise\n- Rabatt\nbis Freitag"
                    .into(),
                true,
                true,
            )
            .unwrap();
        let e = &c.overview.entries[0];
        assert_eq!(e.id, c.id);
        assert_eq!((e.title.as_str(), e.active), ("Angebot @Ben prüfen", true));
        // Every further line is description, `- ` included: a capture makes no steps (INHALT 4.4).
        assert!(e.steps.is_empty());
        assert_eq!(e.note, "- Preise\n- Rabatt\nbis Freitag");
        assert_eq!(e.links[0].target, "https://example.org/offer");

        let idea = tasks
            .capture("Gartenhaus\n- Paletten".into(), false, true)
            .unwrap();
        let e = by_title(&idea.overview, "Gartenhaus");
        assert_eq!((e.list, e.note.as_str()), (ListKind::Idea, "- Paletten"));
        let o = tasks
            .capture("Fahrrad".into(), true, false)
            .unwrap()
            .overview;
        assert_eq!(by_title(&o, "Fahrrad").list, ListKind::Focus);
        assert_eq!(
            by_title(&reread(&dir), "Angebot @Ben prüfen").list,
            ListKind::Focus
        );

        assert!(matches!(
            tasks.capture("  \n ".into(), true, false),
            Err(FfiError::Refused { .. })
        ));
        let o = tasks.undo().unwrap();
        assert!(o.entries.iter().all(|e| e.title != "Fahrrad"));
    }

    #[test]
    fn focus_back_and_new_entries_work_in_both_lists() {
        let (dir, tasks) = folder();
        let o = tasks
            .add_entry(
                "Beet".into(),
                "  Sonne prüfen ".into(),
                false,
                false,
                vec![],
            )
            .unwrap();
        let beet = o.id.clone();
        let ideas = |o: &Overview| {
            o.entries
                .iter()
                .filter(|e| e.list == ListKind::Idea)
                .map(|e| e.label.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ideas(&o.overview).last().map(String::as_str), Some("Beet"));
        let o = tasks.take_into_focus(beet.clone()).unwrap();
        assert_eq!(ideas(&o)[0], "Beet");
        let e = o.entries.iter().find(|e| e.id == beet).unwrap();
        assert_eq!((e.list, e.note.as_str()), (ListKind::Idea, "Sonne prüfen"));
        assert!(e.updated_ms >= e.created_ms);
        let o = tasks.to_back(beet.clone()).unwrap();
        assert_eq!(ideas(&o).last().map(String::as_str), Some("Beet"));
        // A task on top is the active one.
        let o = tasks
            .add_entry(
                "Jetzt".into(),
                String::new(),
                true,
                true,
                vec!["https://example.org/a".into()],
            )
            .unwrap()
            .overview;
        assert!(o.entries[0].active && o.entries[0].label == "Jetzt");
        assert_eq!(o.entries[0].links[0].target, "https://example.org/a");
        assert!(
            tasks
                .add_entry("  ".into(), String::new(), true, false, vec![])
                .is_err()
        );
        assert_eq!(reread(&dir).entries, tasks.overview().entries);
    }

    #[test]
    fn a_refused_action_changes_nothing() {
        let (_dir, tasks) = folder();
        assert!(matches!(
            tasks.start("not-an-id".into()),
            Err(FfiError::Refused { .. })
        ));
        assert!(matches!(tasks.undo(), Err(FfiError::Refused { .. })));
        assert!(!tasks.overview().can_undo);
    }

    #[test]
    fn steps_move_and_undo_puts_them_back() {
        let (_dir, tasks) = folder();
        let report = by_title(&tasks.overview(), "Write report").clone();
        let texts = |o: &Overview| -> Vec<String> {
            by_title(o, "Write report")
                .steps
                .iter()
                .map(|s| s.text.clone())
                .collect()
        };
        let before = texts(&tasks.overview());
        let o = tasks
            .move_step(report.id.clone(), report.steps[0].id.clone(), 1)
            .unwrap();
        assert_eq!(texts(&o), [before[1].clone(), before[0].clone()]);
        assert_eq!(texts(&tasks.undo().unwrap()), before);
    }

    #[test]
    fn title_preview_and_conflict_come_from_the_core() {
        let (_dir, tasks) = folder();
        let c = tasks.capture("Idee".into(), false, true).unwrap();
        tasks.rename(c.id.clone(), String::new()).unwrap();
        tasks
            .set_note(c.id.clone(), "# **Plan**\nzweite Zeile".into())
            .unwrap();
        let o = tasks.add_step(c.id.clone(), "offen".into()).unwrap();
        let e = o.entries.iter().find(|e| e.id == c.id).unwrap();
        assert_eq!((e.title.as_str(), e.label.as_str()), ("", "Plan"));
        assert_eq!(
            e.preview,
            [
                PreviewLine {
                    text: "offen".into(),
                    point: true
                },
                PreviewLine {
                    text: "zweite Zeile".into(),
                    point: false
                },
            ]
        );
        assert!(!e.conflict);
        let o = tasks
            .set_note(
                c.id.clone(),
                "neu\n\n--- Konflikt vom 2026-12-17 09:00 UTC ---\nalt".into(),
            )
            .unwrap();
        assert!(o.entries.iter().find(|e| e.id == c.id).unwrap().conflict);
    }

    #[test]
    fn shared_content_is_added_to_an_entry_in_one_step() {
        let (dir, tasks) = folder();
        let call = by_title(&tasks.overview(), "Call Anna").id.clone();
        let links = vec!["https://example.org/a".to_string()];
        let add = |addition: &str| {
            tasks.add_shared(
                call.clone(),
                addition.into(),
                links.clone(),
                "A page".into(),
            )
        };
        add("number below").unwrap();
        let o = reread(&dir);
        let e = by_title(&o, "Call Anna");
        assert_eq!(e.note, "number below");
        assert_eq!(e.links[0].label, "A page");
        // The same link again adds nothing.
        assert!(add("").is_err());
        let o = tasks.undo().unwrap();
        let e = by_title(&o, "Call Anna");
        assert!(e.note.is_empty() && e.links.is_empty());
    }

    #[test]
    fn a_typed_day_is_noted_shown_and_changed() {
        let (dir, tasks) = folder();
        let text = "Angebot !morgen https://example.org/a\nmit Preisen";
        let tomorrow = (Local::now().date_naive() + chrono::Days::new(1)).to_string();
        let typed = read_typed(text.into());
        assert_eq!(typed.title, "Angebot");
        assert_eq!(typed.date.as_deref(), Some(tomorrow.as_str()));
        assert_eq!(typed.links.len(), 1);
        assert!(!typed.empty && read_typed("!morgen".into()).empty);

        let c = tasks.capture(text.into(), true, false).unwrap();
        let e = by_title(&c.overview, "Angebot");
        assert_eq!(e.date.as_deref(), Some(tomorrow.as_str()));
        assert_eq!((e.links.len(), e.note.as_str()), (1, "mit Preisen"));

        let o = tasks
            .set_date(c.id.clone(), Some("2027-01-31".into()))
            .unwrap();
        assert_eq!(by_title(&o, "Angebot").date.as_deref(), Some("2027-01-31"));
        assert!(tasks.set_date(c.id.clone(), Some("31.02.".into())).is_err());
        let o = tasks.set_date(c.id, None).unwrap();
        assert_eq!(by_title(&o, "Angebot").date, None);
        assert_eq!(by_title(&reread(&dir), "Angebot").date, None);
        let o = tasks.undo().unwrap();
        assert_eq!(by_title(&o, "Angebot").date.as_deref(), Some("2027-01-31"));
    }
}
