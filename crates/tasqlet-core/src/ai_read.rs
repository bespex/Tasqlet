//! What an AI assistant may read of all entries, finished ones included (plan 2.9, D72): a list
//! with one flat row per entry, for finding, counting and grouping, and entries in full. Nothing
//! here changes anything; writing stays with the task in focus ([`crate::ai`], D50).
//!
//! Days, no times, and nothing on when a task was started: Tasqlet does not measure (D1).

use chrono::{DateTime, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Store;
use crate::ai::task_json;
use crate::model::{Id, Item, State};
use crate::search::{Scope, recently_done, search};

/// Rows a list holds unless the assistant asks for fewer, and the most it can ask for.
const ROWS: usize = 200;
const MOST_ROWS: usize = 1000;
/// Entries read in full at once.
const MOST_READ: usize = 20;

/// Which entries a list shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Which {
    /// Tasks and ideas that are not finished.
    #[default]
    Open,
    Tasks,
    Ideas,
    Done,
    All,
}

impl Which {
    fn admits(self, state: State) -> bool {
        match self {
            Which::Open => state != State::Done,
            Which::Tasks => state == State::Focus,
            Which::Ideas => state == State::Idea,
            Which::Done => state == State::Done,
            Which::All => true,
        }
    }
}

/// The arguments of `list_tasks`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    #[serde(default)]
    pub which: Which,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub done_from: Option<NaiveDate>,
    #[serde(default)]
    pub done_until: Option<NaiveDate>,
    #[serde(default)]
    pub limit: Option<usize>,
}

fn day(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

/// `idea`, `task` or `done`.
fn kind(it: &Item) -> &'static str {
    match it.state {
        State::Idea => "idea",
        State::Focus => "task",
        State::Done => "done",
    }
}

fn row(store: &Store, it: &Item) -> Value {
    let mut row = json!({
        "id": it.id,
        "title": it.effective_title(),
        "kind": kind(it),
        "created": day(it.created_at),
        "steps": it.checklist.len(),
        "steps_done": it.checklist.iter().filter(|c| c.done).count(),
        "note": !it.note.trim().is_empty(),
    });
    if it.state == State::Focus {
        row["position"] = (it.order + 1).into();
        row["waiting"] = it.waiting_since.is_some().into();
        if it.active {
            row["status"] = if store.on_break() {
                "on break"
            } else {
                "in progress"
            }
            .into();
        }
    }
    if let Some(at) = it.done_at {
        row["done"] = day(at).to_string().into();
    }
    if let Some(date) = it.date {
        row["date"] = date.to_string().into();
    }
    if !it.tags.is_empty() {
        row["tags"] = it.tags.join(", ").into();
    }
    row
}

/// The entries that fit, one row each: tasks in their order, then ideas, then finished ones, latest
/// first; with a query the best hits first. `total` counts all that fit, also those beyond `limit`.
pub fn list(store: &Store, filter: &Filter) -> Value {
    let query = filter.query.trim();
    let found: Vec<&Item> = if query.is_empty() {
        let mut open = store.list(State::Focus);
        open.extend(store.list(State::Idea));
        open.extend(recently_done(store, usize::MAX));
        open
    } else {
        search(store, query, Scope::All, usize::MAX)
    };
    let by_day = filter.done_from.is_some() || filter.done_until.is_some();
    let fits = |it: &&Item| {
        let finished = it.done_at.map(day);
        // Asking for a time of finishing asks for finished entries, whatever `which` says.
        (filter.which.admits(it.state) || by_day)
            && (!by_day || finished.is_some())
            && filter.done_from.is_none_or(|d| finished >= Some(d))
            && filter.done_until.is_none_or(|d| finished <= Some(d))
    };
    let found: Vec<&Item> = found.into_iter().filter(fits).collect();
    let limit = filter.limit.unwrap_or(ROWS).min(MOST_ROWS);
    json!({
        "total": found.len(),
        "items": found.iter().take(limit).map(|it| row(store, it)).collect::<Vec<_>>(),
    })
}

/// Entries in full, with note, steps and resources; one that is gone is left out.
pub fn read(store: &Store, ids: &[Id]) -> Value {
    let items = ids.iter().take(MOST_READ).filter_map(|id| store.get(*id));
    let full = items.map(|it| {
        let mut entry = task_json(store, it);
        if let (Some(entry), Value::Object(row)) = (entry.as_object_mut(), row(store, it)) {
            entry.remove("status");
            let known = ["note", "steps", "steps_done"];
            entry.extend(
                row.into_iter()
                    .filter(|(k, _)| !known.contains(&k.as_str())),
            );
        }
        entry
    });
    json!({ "items": full.collect::<Vec<_>>() })
}

/// The two reading tools as MCP lists them.
pub fn tools() -> Vec<Value> {
    let date = |what: &str| json!({ "type": "string", "format": "date", "description": what });
    vec![
        json!({
            "name": "list_tasks",
            "description": "All entries of Tasqlet as rows: open tasks in the user's order, ideas, \
                and finished ones. Each row has id, title, kind (task, idea, done), created, done \
                (days), date (a day the user noted), tags, waiting, and how many steps there are \
                and are done. For statistics on finished work give done_from and done_until. \
                `total` counts all that fit.",
            "annotations": { "readOnlyHint": true },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "which": { "type": "string", "enum": ["open", "tasks", "ideas", "done", "all"],
                               "default": "open", "description": "open: tasks and ideas" },
                    "query": { "type": "string", "description": "Words that all have to occur \
                               somewhere in the entry; best hits first." },
                    "done_from": date("Finished on this day or later, YYYY-MM-DD."),
                    "done_until": date("Finished on this day or earlier, YYYY-MM-DD."),
                    "limit": { "type": "integer", "minimum": 1, "maximum": MOST_ROWS,
                               "default": ROWS },
                },
                "additionalProperties": false,
            },
        }),
        json!({
            "name": "read_tasks",
            "description": "Entries in full by their ids from list_tasks: note, checklist and \
                resources. At most 20 at once.",
            "annotations": { "readOnlyHint": true },
            "inputSchema": {
                "type": "object",
                "properties": { "ids": { "type": "array", "items": { "type": "string" },
                                         "minItems": 1, "maxItems": MOST_READ } },
                "required": ["ids"],
                "additionalProperties": false,
            },
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{NewItem, Target};
    use crate::{Action, Session};

    fn at(day: u32) -> DateTime<Utc> {
        // Noon, so that the day is the same in every time zone near ours.
        DateTime::parse_from_rfc3339(&format!("2026-12-{day:02}T12:00:00Z"))
            .unwrap()
            .to_utc()
    }

    fn session() -> (Session, Vec<Id>) {
        let mut s = Session::new(Store::new());
        let mut ids = vec![];
        for (n, (title, target)) in [
            ("Report", Target::Focus),
            ("Call Mira", Target::Focus),
            ("Garden shed", Target::Idea),
            ("Tax return", Target::Focus),
        ]
        .into_iter()
        .enumerate()
        {
            let mut item = NewItem::new(title);
            item.note = if n == 0 { "numbers from Mira" } else { "" }.into();
            item.checklist = vec!["one".into(), "two".into()];
            ids.push(item.id);
            s.apply(Action::Add { item, target }, at(1)).unwrap();
        }
        s.apply(Action::Finish(ids[3]), at(10)).unwrap();
        (s, ids)
    }

    fn titles(list: &Value) -> Vec<&str> {
        let items = list["items"].as_array().unwrap();
        items.iter().map(|i| i["title"].as_str().unwrap()).collect()
    }

    #[test]
    fn lists_what_is_open_and_what_was_finished() {
        let (s, _) = session();
        let list = |f: Filter| super::list(s.store(), &f);
        let open = list(Filter::default());
        assert_eq!(titles(&open), ["Report", "Call Mira", "Garden shed"]);
        assert_eq!(open["items"][0]["position"], 1);
        assert_eq!(open["items"][2]["kind"], "idea");
        let which = |which| Filter {
            which,
            ..Filter::default()
        };
        assert_eq!(titles(&list(which(Which::Ideas))), ["Garden shed"]);
        assert_eq!(list(which(Which::All))["total"], 4);
        let done = |from: u32, until: u32| Filter {
            done_from: at(from).date_naive().into(),
            done_until: at(until).date_naive().into(),
            ..Filter::default()
        };
        let finished = list(done(10, 10));
        assert_eq!(titles(&finished), ["Tax return"]);
        assert_eq!(finished["items"][0]["done"], "2026-12-10");
        assert_eq!(list(done(1, 9))["total"], 0);
        assert_eq!(list(done(11, 20))["total"], 0);
    }

    #[test]
    fn finds_by_words_and_says_how_many_there_are() {
        let (s, _) = session();
        let filter = Filter {
            query: "mira".into(),
            limit: Some(1),
            ..Filter::default()
        };
        let found = list(s.store(), &filter);
        assert_eq!(titles(&found), ["Call Mira"], "the title counts more");
        assert_eq!(found["total"], 2);
    }

    #[test]
    fn reads_any_entry_in_full_without_times() {
        let (s, ids) = session();
        let read = read(s.store(), &[ids[0], Id::generate(), ids[3]]);
        assert_eq!(titles(&read), ["Report", "Tax return"]);
        let report = &read["items"][0];
        assert_eq!(report["note"], "numbers from Mira");
        assert_eq!(report["checklist"][1]["text"], "two");
        assert!(report.get("started").is_none() && report.get("status").is_none());
        assert_eq!(read["items"][1]["kind"], "done");
    }
}
