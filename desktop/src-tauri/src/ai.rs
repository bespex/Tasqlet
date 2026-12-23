//! Tasqlet's tools for an AI assistant (plan 2.7, D50): `tasqlet mcp` serves them with
//! [`crate::mcp`]. A call goes to the running app over its socket, so it lands in the same session
//! (undo) and shows in the popover with "AI" and "Undo"; without a running app it is carried out on
//! the files, holding the single-instance lock meanwhile, like the command line.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use serde_json::Value;
use tasqlet_core::Session;
use tasqlet_core::ai::{self, Answer, Tool};
use tasqlet_core::jira::{self, JIRA_FILE, JiraProjects};
use tasqlet_core::storage::Storage;
use tauri::{AppHandle, Emitter, Manager};

use crate::data::{self, Data};
use crate::instance::{self, Request, Start};
use crate::mcp;

/// Event to the webview after a change by the assistant, with its [`ai::Change`].
pub const CHANGED: &str = "ai-changed";

/// In the running app: through its session; tray and popover follow.
pub fn run_in_app(app: &AppHandle, tool: &Tool) -> Result<String, String> {
    let data = app.state::<Data>();
    let answer = data.change(|session| ai::run(session, tool, Utc::now()))?;
    data.learn_jira(answer.learn.iter().map(String::as_str));
    if let Some(change) = &answer.change {
        data::changed(app);
        let _ = app.emit(CHANGED, change);
    }
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

/// Without a running app: load, carry out, save. A file Tasqlet cannot read is left alone.
pub fn run_direct(data_dir: &Path, tool: &Tool) -> Result<String, String> {
    let storage = Storage::open(data_dir).map_err(|e| e.to_string())?;
    let loaded = storage
        .load()
        .map_err(|e| format!("{e}; nothing changed"))?;
    let mut session = Session::new(loaded.store);
    let answer = ai::run(&mut session, tool, Utc::now())?;
    if answer.change.is_some() {
        storage.save(session.store()).map_err(|e| e.to_string())?;
    }
    if !answer.learn.is_empty()
        && let Some(path) = jira::config_dir().map(|dir| dir.join(JIRA_FILE))
        && let Ok(mut jira) = JiraProjects::load(&path)
        && answer
            .learn
            .iter()
            .filter(|u| jira.learn(u).is_some())
            .count()
            > 0
    {
        let _ = jira.save(&path);
    }
    serde_json::to_string(&answer).map_err(|e| e.to_string())
}

/// One call at a time from this process: parallel calls would race for the lock.
static CALLS: Mutex<()> = Mutex::new(());

/// One call: to the running app if there is one, else on the files.
fn call(
    runtime: &Path,
    key: &str,
    data_dir: &Path,
    spex: bool,
    name: &str,
    args: Option<Value>,
) -> Result<Value, String> {
    let tool = Tool::from_call(name, args)?;
    if tool.only_spex() && !spex {
        return Err("only Spex may do this, once the user has confirmed".into());
    }
    let _one = CALLS.lock().unwrap_or_else(|e| e.into_inner());
    let mut tries = 0;
    let answer = loop {
        // Taken for this call only, so the app can still start while the assistant is connected.
        match instance::claim(runtime, key) {
            Ok(Start::Running) if instance::socket(runtime, key).exists() => {
                break instance::send(runtime, key, &Request::Ai { tool })
                    .map_err(|e| format!("the running Tasqlet does not answer: {e}"))??;
            }
            // Held without a socket: the command line or a starting app; it is over soon.
            Ok(Start::Running) if tries < 30 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            Ok(Start::Running) => return Err("Tasqlet is busy; try again".into()),
            Ok(Start::First(_held)) => break run_direct(data_dir, &tool)?,
            Err(_) => break run_direct(data_dir, &tool)?,
        }
    };
    let answer: Answer = serde_json::from_str(&answer).map_err(|e| e.to_string())?;
    Ok(answer.result)
}

const INSTRUCTIONS: &str = "Tasqlet is the user's focus and notes tool. You can read \
    everything: list_tasks finds and lists tasks, ideas and finished entries, read_tasks gives \
    them in full. You can change only the task the user has in focus (#1); call current_task to \
    read it. When the user refers to \"my task\", \"the task\" or \"the checklist\", they mean \
    this one. Change it only when the user asks you to; every change shows in Tasqlet and can be \
    undone there. You cannot start, finish, reorder or delete tasks: what comes next and what is \
    done is the user's decision.";

/// Serve the tools on stdin and stdout until the assistant disconnects. `spex`: also those that
/// change any entry, which Spex calls after a click of the user (D73).
pub fn serve(runtime: PathBuf, key: String, data_dir: PathBuf, spex: bool) -> Result<(), String> {
    let mut tools = ai::tools();
    if spex {
        tools.extend(ai::spex_tools());
    }
    let (name, description) = ai::REVIEW_PROMPT;
    mcp::serve(mcp::Server {
        name: "tasqlet",
        version: env!("CARGO_PKG_VERSION"),
        instructions: INSTRUCTIONS.into(),
        tools,
        prompts: vec![mcp::Prompt {
            name,
            description,
            text: ai::review_prompt(),
        }],
        call: Arc::new(move |name, args| call(&runtime, &key, &data_dir, spex, name, args)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tasqlet_core::{Action, NewItem, State, Target};

    #[test]
    fn without_the_app_calls_work_on_the_files() {
        let dir = tempfile::tempdir().unwrap();
        let runtime = tempfile::tempdir().unwrap();
        let storage = Storage::open(dir.path()).unwrap();
        let mut session = Session::new(storage.load().unwrap().store);
        let item = NewItem::new("Ship it");
        let id = item.id;
        session
            .apply(
                Action::Add {
                    item,
                    target: Target::Now,
                },
                Utc::now(),
            )
            .unwrap();
        storage.save(session.store()).unwrap();

        let key = instance::key(dir.path());
        let call = |name: &str, args: Value| {
            call(runtime.path(), &key, dir.path(), false, name, Some(args))
        };
        let task = call("current_task", json!({})).unwrap();
        assert_eq!(task["title"], "Ship it");
        let task = call(
            "add_checklist_items",
            json!({ "task_id": id, "items": ["build", "tag"] }),
        )
        .unwrap();
        assert_eq!(task["checklist"][1]["text"], "tag");
        let store = storage.load().unwrap().store;
        assert_eq!(store.list(State::Focus)[0].checklist.len(), 2);
        let err = call("finish_task", json!({ "task_id": id })).unwrap_err();
        assert!(err.contains("unknown variant"), "{err}");
        let err = call("delete_entry", json!({ "entry_id": id })).unwrap_err();
        assert!(err.contains("only Spex"), "{err}");
    }
}
