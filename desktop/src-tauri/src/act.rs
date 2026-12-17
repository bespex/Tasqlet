//! Changes to one item from the interface (work card, plan 1.7): a thin bridge from the webview's
//! requests to the core's [`Action`]s. Every rule lives in the core.

use chrono::NaiveDate;
use serde::Deserialize;
use tasqlet_core::{Action, Error, Id, List};

use crate::data;

/// The lists an item can be sent to.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dest {
    Focus,
    Idea,
}

/// What the interface asks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Act {
    Start {
        id: Id,
    },
    Finish {
        id: Id,
    },
    /// The open steps of a finished item as a new task (D56).
    SplitRest {
        id: Id,
        /// The line that points back to the finished task, in the language of the interface.
        note: String,
    },
    /// Mark a task as waiting, or lift the mark (D58).
    SetWaiting {
        id: Id,
        waiting: bool,
    },
    /// "Ist noch eine Idee": a set-aside task becomes an ordinary idea (D58).
    Unpark {
        id: Id,
    },
    Pause,
    Resume,
    SendTo {
        id: Id,
        to: Dest,
    },
    ToBack {
        id: Id,
    },
    /// An idea to the top of the ideas ("In den Fokus nehmen", A48).
    ToFront {
        id: Id,
    },
    ToNext {
        id: Id,
    },
    MoveBy {
        id: Id,
        delta: i32,
    },
    Rename {
        id: Id,
        title: String,
    },
    SetNote {
        id: Id,
        note: String,
    },
    AddCheck {
        id: Id,
        text: String,
    },
    ToggleCheck {
        id: Id,
        check: Id,
    },
    RenameCheck {
        id: Id,
        check: Id,
        text: String,
    },
    RemoveCheck {
        id: Id,
        check: Id,
    },
    /// The whole list from its Markdown text; the core keeps the ids of the steps (docs/INHALT.md 3.2).
    SetChecklist {
        id: Id,
        text: String,
    },
    MoveCheck {
        id: Id,
        check: Id,
        delta: i32,
    },
    MoveResource {
        id: Id,
        resource: Id,
        delta: i32,
    },
    Delete {
        id: Id,
    },
    /// `date` as `YYYY-MM-DD`, or null to clear it.
    SetDate {
        id: Id,
        date: Option<NaiveDate>,
    },
    AddResource {
        id: Id,
        target: String,
    },
    Brainstorm {
        id: Id,
        text: String,
    },
    RemoveResource {
        id: Id,
        resource: Id,
    },
}

impl Act {
    pub fn into_action(self) -> Action {
        let list = |d: Dest| match d {
            Dest::Focus => List::Focus,
            Dest::Idea => List::Idea,
        };
        match self {
            Act::Start { id } => Action::Start(id),
            Act::Finish { id } => Action::Finish(id),
            Act::SplitRest { id, note } => Action::SplitRest { id, note },
            Act::SetWaiting { id, waiting } => Action::SetWaiting { id, waiting },
            Act::Unpark { id } => Action::Unpark(id),
            Act::Pause => Action::Pause,
            Act::Resume => Action::Resume,
            Act::SendTo { id, to } => Action::SendTo { id, list: list(to) },
            Act::ToBack { id } => Action::ToBack(id),
            Act::ToFront { id } => Action::ToFront(id),
            Act::ToNext { id } => Action::ToNext(id),
            Act::MoveBy { id, delta } => Action::MoveBy { id, delta },
            Act::Rename { id, title } => Action::Rename { id, title },
            Act::SetNote { id, note } => Action::SetNote { id, note },
            Act::AddCheck { id, text } => Action::AddCheck { id, text },
            Act::ToggleCheck { id, check } => Action::ToggleCheck { id, check },
            Act::RenameCheck { id, check, text } => Action::RenameCheck { id, check, text },
            Act::RemoveCheck { id, check } => Action::RemoveCheck { id, check },
            Act::SetChecklist { id, text } => Action::SetChecklist { id, text },
            Act::MoveCheck { id, check, delta } => Action::MoveCheck { id, check, delta },
            Act::MoveResource {
                id,
                resource,
                delta,
            } => Action::MoveResource {
                id,
                resource,
                delta,
            },
            Act::Delete { id } => Action::Delete(id),
            Act::SetDate { id, date } => Action::SetDate { id, date },
            Act::AddResource { id, target } => Action::AddResource { id, target },
            Act::Brainstorm { id, text } => Action::Brainstorm { id, text },
            Act::RemoveResource { id, resource } => Action::RemoveResource { id, resource },
        }
    }

    /// Typing, not a step of its own: no undo step, no refresh of what the webview already shows.
    fn is_edit(&self) -> bool {
        matches!(self, Act::SetNote { .. })
    }
}

/// Carry out a change. `Unchanged` counts as success: the item is where the user wanted it.
#[tauri::command]
pub fn act(app: tauri::AppHandle, act: Act) -> Result<(), String> {
    let edit = act.is_edit();
    let finishes = matches!(act, Act::Finish { .. });
    let result = if edit {
        data::edit(&app, act.into_action())
    } else {
        data::apply(&app, act.into_action())
    };
    match result {
        Ok(()) => {
            if finishes {
                crate::tray::celebrate(&app);
            }
            Ok(())
        }
        Err(Error::Unchanged) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_webview_sends_tagged_json() {
        let id = Id::generate();
        let json = format!(r#"{{"kind":"send_to","id":"{id}","to":"idea"}}"#);
        let act: Act = serde_json::from_str(&json).unwrap();
        assert_eq!(
            act.into_action(),
            Action::SendTo {
                id,
                list: List::Idea
            }
        );
        let json = format!(r#"{{"kind":"set_date","id":"{id}","date":"2026-11-27"}}"#);
        let act: Act = serde_json::from_str(&json).unwrap();
        assert_eq!(
            act.into_action(),
            Action::SetDate {
                id,
                date: NaiveDate::from_ymd_opt(2026, 11, 27)
            }
        );
        let json = format!(r#"{{"kind":"set_date","id":"{id}","date":null}}"#);
        assert!(matches!(
            serde_json::from_str::<Act>(&json).unwrap(),
            Act::SetDate { date: None, .. }
        ));
        assert!(matches!(
            serde_json::from_str::<Act>(r#"{"kind":"pause"}"#).unwrap(),
            Act::Pause
        ));
    }
}
