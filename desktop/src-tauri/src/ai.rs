//! Tasqlet's tools (plan 2.7, D50): AI assistants call them with `tasqlet mcp`, the siblings directly
//! over the socket, with those that Spex calls after a click of the user (D73). A call goes to the running app over its socket, so it lands in the same session
//! (undo) and shows in the popover with "AI" and "Undo"; without a running app it is carried out on
//! the files, holding the single-instance lock meanwhile, like the command line.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use bespex_spexlet::tools::{self, For};
use bespex_spexlet::{Failure, mcp};
use chrono::Utc;
use serde_json::{Value, json};
use tasqlet_core::Session;
use tasqlet_core::ai::{self, Tool};
use tasqlet_core::jira::{self, JIRA_FILE, JiraProjects};
use tasqlet_core::storage::Storage;
use tauri::{AppHandle, Emitter, Manager};

use crate::data::{self, Data};
use crate::instance::{Claim, Places, Request};

/// Event to the webview after a change by the assistant, with its [`ai::Change`].
pub const CHANGED: &str = "ai-changed";

/// Every tool with its audience. Built once and kept, like the names in it.
pub static TOOLS: LazyLock<Vec<tools::Tool>> = LazyLock::new(|| {
    let tool = |mut v: Value, audience| tools::Tool {
        name: v["name"].as_str().unwrap_or_default().to_string().leak(),
        description: v["description"].as_str().unwrap_or_default().into(),
        input: v["inputSchema"].take(),
        reads: v["annotations"]["readOnlyHint"] == true,
        audience,
    };
    let open = ai::tools().into_iter().map(|v| tool(v, For::Everyone));
    let family = ai::spex_tools().into_iter().map(|v| tool(v, For::Family));
    open.chain(family).collect()
});

/// In the running app: answer a call.
pub fn answer(app: &AppHandle, name: &str, args: Value) -> Result<Value, Failure> {
    let tool = Tool::from_call(name, Some(args)).map_err(Failure::bad_request)?;
    run_in_app(app, &tool).map_err(|e| Failure::new("refused", e))
}

/// Through the session of the app; tray and popover follow.
fn run_in_app(app: &AppHandle, tool: &Tool) -> Result<Value, String> {
    let data = app.state::<Data>();
    let answer = data.change(|session| ai::run(session, tool, Utc::now()))?;
    data.learn_jira(answer.learn.iter().map(String::as_str));
    if let Some(change) = &answer.change {
        data::changed(app);
        let _ = app.emit(CHANGED, change);
    }
    Ok(answer.result)
}

/// Without a running app: load, carry out, save. A file Tasqlet cannot read is left alone.
fn run_direct(data_dir: &Path, tool: &Tool) -> Result<Value, String> {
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
    Ok(answer.result)
}

/// One call at a time from this process: parallel calls would race for the lock.
static CALLS: Mutex<()> = Mutex::new(());

/// One call: to the running app if there is one, else on the files.
fn call(
    places: &Places,
    data_dir: &Path,
    name: &str,
    args: Option<Value>,
) -> Result<Value, String> {
    let tool = Tool::from_call(name, args.clone())?;
    let _one = CALLS.lock().unwrap_or_else(|e| e.into_inner());
    let mut tries = 0;
    loop {
        // Taken for this call only, so the app can still start while the assistant is connected.
        match places.claim() {
            Ok(Claim::Running) if places.listens() => {
                return places.ask(&Request::Call {
                    name: name.into(),
                    arguments: args.unwrap_or_default(),
                });
            }
            // Held without a socket: the command line or a starting app; it is over soon.
            Ok(Claim::Running) if tries < 30 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            Ok(Claim::Running) => return Err("Tasqlet is busy; try again".into()),
            Ok(Claim::OldRunning) => {
                // Its words for a call; the answer is an `ai::Answer` as text.
                let out = places.ask_old(&json!({ "cmd": "ai", "tool": tool }))?;
                let answer: ai::Answer = serde_json::from_str(out.as_str().unwrap_or_default())
                    .map_err(|e| e.to_string())?;
                return Ok(answer.result);
            }
            Ok(Claim::First(_held)) => return run_direct(data_dir, &tool),
            Err(_) => return run_direct(data_dir, &tool),
        }
    }
}

const INSTRUCTIONS: &str = "Tasqlet is the user's focus and notes tool. You can read \
    everything: list_tasks finds and lists tasks, ideas and finished entries, read_tasks gives \
    them in full. You can change only the task the user has in focus (#1); call current_task to \
    read it. When the user refers to \"my task\", \"the task\" or \"the checklist\", they mean \
    this one. Change it only when the user asks you to; every change shows in Tasqlet and can be \
    undone there. You cannot start, finish, reorder or delete tasks: what comes next and what is \
    done is the user's decision.";

/// Serve the tools on stdin and stdout until the assistant disconnects. `spex`: also those for the
/// family, for a Spex that does not ask over the socket yet.
pub fn serve(places: Places, data_dir: PathBuf, spex: bool) -> Result<(), String> {
    let mut tools = TOOLS.clone();
    if spex {
        tools.iter_mut().for_each(|t| t.audience = For::Everyone);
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
        call: Arc::new(move |name, args| call(&places, &data_dir, name, args)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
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

        let places = Places::in_folder(runtime.path());
        let call = |name: &str, args: Value| call(&places, dir.path(), name, Some(args));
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
    }

    #[test]
    fn assistants_do_not_get_what_spex_calls_after_a_click() {
        let open = tools::for_everyone(&TOOLS);
        assert_eq!(open.len() + 2, TOOLS.len());
        let family = |name: &str| !open.iter().any(|t| t.name == name);
        assert!(family("add_steps") && family("delete_entry"));
        assert!(!family("current_task") && !family("add_checklist_items"));
        let reads: Vec<_> = TOOLS.iter().filter(|t| t.reads).map(|t| t.name).collect();
        assert_eq!(reads, ["current_task", "list_tasks", "read_tasks"]);
    }
}
