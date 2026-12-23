//! What an AI assistant may do with Tasqlet (`docs/KONZEPT.md` 3.3, D50, D72, plan 2.7): read all
//! entries ([`crate::ai_read`]), see the task in focus (#1) and, when the user asks, change its checklist, add to its note, attach resources, or
//! add a new task at the end of the focus list. The protocol (MCP) is the shell's; here are the
//! tools as data ([`tools`]), what they do ([`run`]) and the prompt ([`review_prompt`]).
//!
//! Every writing tool names the task it means (`task_id` from `current_task`). If another task is
//! #1 by now, it is refused, so the assistant never writes into a task the user has left. Each call
//! is one undo step and reports a [`Change`] the interface shows with "AI" and "Undo".

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::{Id, Item, NewItem, NewResource, ResourceType, State, Target};
use crate::resources::{classify, normalize, ranked};
use crate::{Action, Error, Session, Store, ai_read};

/// A call of one tool, as `{"tool": name, …arguments}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum Tool {
    CurrentTask,
    ListTasks(ai_read::Filter),
    ReadTasks {
        ids: Vec<Id>,
    },
    AddChecklistItems {
        task_id: Id,
        items: Vec<String>,
        /// 1-based place of the first new item; at the end without one.
        #[serde(default)]
        position: Option<usize>,
    },
    RemoveChecklistItems {
        task_id: Id,
        item_ids: Vec<Id>,
    },
    MoveChecklistItem {
        task_id: Id,
        item_id: Id,
        /// 1-based place the item moves to.
        position: usize,
    },
    ReorderChecklist {
        task_id: Id,
        item_ids: Vec<Id>,
    },
    CheckItem {
        task_id: Id,
        item_id: Id,
        #[serde(default = "yes")]
        done: bool,
    },
    AppendNote {
        task_id: Id,
        text: String,
    },
    AddResource {
        task_id: Id,
        target: String,
    },
    RenameChecklistItem {
        task_id: Id,
        item_id: Id,
        text: String,
    },
    RenameTask {
        task_id: Id,
        title: String,
    },
    AddTask {
        title: String,
        #[serde(default)]
        place: Place,
        #[serde(default)]
        note: String,
        #[serde(default)]
        checklist: Vec<String>,
        #[serde(default)]
        links: Vec<String>,
    },
    /// Steps for any open entry. Only for Spex ([`Tool::only_spex`]).
    AddSteps {
        entry_id: Id,
        steps: Vec<String>,
    },
    /// Delete an entry. Only for Spex ([`Tool::only_spex`]).
    DeleteEntry {
        entry_id: Id,
    },
}

fn yes() -> bool {
    true
}

/// Where `add_task` puts a new entry: never on #1 (D4, D50).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// End of the focus list.
    #[default]
    Focus,
    /// Into the ideas.
    Idea,
}

impl Tool {
    /// The call of tool `name` with these arguments (a JSON object, or nothing).
    pub fn from_call(name: &str, arguments: Option<Value>) -> Result<Tool, String> {
        let mut call = match arguments {
            Some(Value::Object(map)) => map,
            None | Some(Value::Null) => serde_json::Map::new(),
            Some(_) => return Err("the arguments must be an object".into()),
        };
        call.insert("tool".into(), name.into());
        serde_json::from_value(Value::Object(call)).map_err(|e| e.to_string())
    }

    /// Changes any entry (D73): Spex calls it when the user has clicked, an assistant never does.
    pub fn only_spex(&self) -> bool {
        matches!(self, Tool::AddSteps { .. } | Tool::DeleteEntry { .. })
    }
}

/// What a writing tool changed, for the interface's feedback ("AI" and "Undo").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    ChecklistAdded { count: usize },
    ChecklistRemoved { count: usize },
    ChecklistMoved,
    ChecklistReordered,
    ItemChecked,
    ItemUnchecked,
    NoteAppended,
    ResourceAdded { label: String },
    ItemRenamed,
    TaskRenamed { title: String },
    TaskAdded { title: String, place: Place },
    StepsAdded { title: String, count: usize },
    TaskDeleted { title: String },
}

/// The answer to a call: the result for the assistant, what changed (if anything), and links whose
/// Jira projects are to be learned.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub result: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<Change>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub learn: Vec<String>,
}

const NOTHING_IN_FOCUS: &str = "Nothing is in focus. Ask the user to take a task into focus in \
    Tasqlet; only that task can be changed.";

/// The task in focus (#1), if it is still the one the assistant means.
fn in_focus(store: &Store, task_id: Id) -> Result<&Item, String> {
    let current = store
        .list(State::Focus)
        .first()
        .copied()
        .ok_or(NOTHING_IN_FOCUS)?;
    if current.id != task_id {
        return Err(format!(
            "Task {task_id} is no longer in focus: the user has taken another task into focus. \
             Call current_task again and ask the user before changing anything."
        ));
    }
    Ok(current)
}

/// The task as the assistant sees it: no times or dates (D1, D2), steps and resources with ids.
pub fn task_json(store: &Store, it: &Item) -> Value {
    let status = match (it.active, store.on_break()) {
        (true, true) => "on break",
        (true, false) => "in progress",
        (false, _) => "ready, not started",
    };
    json!({
        "id": it.id,
        "title": it.effective_title(),
        "status": status,
        "note": it.note,
        "checklist": it.checklist.iter().enumerate().map(|(n, c)| json!({
            "id": c.id,
            "position": n + 1,
            "text": c.text,
            "done": c.done,
        })).collect::<Vec<_>>(),
        "resources": ranked(&it.resources).into_iter().map(|r| json!({
            "id": r.resource.id,
            "label": r.resource.shown_label(),
            "kind": r.resource.kind,
            "target": r.resource.target,
        })).collect::<Vec<_>>(),
    })
}

fn checklist_message(e: Error) -> String {
    match e {
        Error::UnknownItem(id) => format!("no checklist item with id {id}; call current_task"),
        Error::EmptyName => "a checklist item needs text".into(),
        e => e.to_string(),
    }
}

/// Carry out a call. Changes go through the session, one undo step each.
pub fn run(session: &mut Session, tool: &Tool, now: DateTime<Utc>) -> Result<Answer, String> {
    let current = |session: &Session, id: Id| -> Result<Value, String> {
        let store = session.store();
        Ok(task_json(store, in_focus(store, id)?))
    };
    let done = |session: &Session, id: Id, change: Change| -> Result<Answer, String> {
        Ok(Answer {
            result: current(session, id)?,
            change: Some(change),
            learn: Vec::new(),
        })
    };
    match tool {
        Tool::CurrentTask => {
            let store = session.store();
            let result = match store.list(State::Focus).first() {
                Some(it) => task_json(store, it),
                None => json!({ "task": null, "message": NOTHING_IN_FOCUS }),
            };
            Ok(Answer {
                result,
                ..Answer::default()
            })
        }
        Tool::ListTasks(filter) => Ok(Answer {
            result: ai_read::list(session.store(), filter),
            ..Answer::default()
        }),
        Tool::ReadTasks { ids } => Ok(Answer {
            result: ai_read::read(session.store(), ids),
            ..Answer::default()
        }),
        Tool::AddChecklistItems {
            task_id,
            items,
            position,
        } => {
            let id = *task_id;
            let len = in_focus(session.store(), id)?.checklist.len();
            let texts: Vec<&str> = items
                .iter()
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .collect();
            if texts.is_empty() {
                return Err("no checklist items to add".into());
            }
            if position == &Some(0) {
                return Err("positions start at 1".into());
            }
            let first = position.map_or(len, |p| (p - 1).min(len));
            session
                .apply_with(|store| {
                    for (k, text) in texts.iter().enumerate() {
                        store.apply(
                            Action::AddCheck {
                                id,
                                text: (*text).to_string(),
                            },
                            now,
                        )?;
                        let step = store.get(id).and_then(|it| it.checklist.last());
                        let check = step.map(|c| c.id).ok_or(Error::UnknownItem(id))?;
                        let delta = (first + k) as i32 - (len + k) as i32;
                        if delta != 0 {
                            store.apply(Action::MoveCheck { id, check, delta }, now)?;
                        }
                    }
                    Ok(())
                })
                .map_err(checklist_message)?;
            done(session, id, Change::ChecklistAdded { count: texts.len() })
        }
        Tool::RemoveChecklistItems { task_id, item_ids } => {
            let id = *task_id;
            in_focus(session.store(), id)?;
            if item_ids.is_empty() {
                return Err("no checklist items to remove".into());
            }
            session
                .apply_with(|store| {
                    for check in item_ids {
                        store.apply(Action::RemoveCheck { id, check: *check }, now)?;
                    }
                    Ok(())
                })
                .map_err(checklist_message)?;
            done(
                session,
                id,
                Change::ChecklistRemoved {
                    count: item_ids.len(),
                },
            )
        }
        Tool::MoveChecklistItem {
            task_id,
            item_id,
            position,
        } => {
            let id = *task_id;
            let it = in_focus(session.store(), id)?;
            let from = it
                .checklist
                .iter()
                .position(|c| c.id == *item_id)
                .ok_or_else(|| checklist_message(Error::UnknownItem(*item_id)))?;
            if *position == 0 || *position > it.checklist.len() {
                return Err(format!(
                    "position must be between 1 and {}",
                    it.checklist.len()
                ));
            }
            if from + 1 == *position {
                return Ok(Answer {
                    result: current(session, id)?,
                    ..Answer::default()
                });
            }
            let delta = *position as i32 - 1 - from as i32;
            session
                .apply(
                    Action::MoveCheck {
                        id,
                        check: *item_id,
                        delta,
                    },
                    now,
                )
                .map_err(checklist_message)?;
            done(session, id, Change::ChecklistMoved)
        }
        Tool::ReorderChecklist { task_id, item_ids } => {
            let id = *task_id;
            let it = in_focus(session.store(), id)?;
            let mut have: Vec<Id> = it.checklist.iter().map(|c| c.id).collect();
            let mut want = item_ids.clone();
            if have.len() != want.len() || {
                have.sort();
                want.sort();
                have != want
            } {
                return Err(
                    "item_ids must name every checklist item exactly once; call current_task"
                        .into(),
                );
            }
            if it
                .checklist
                .iter()
                .map(|c| c.id)
                .eq(item_ids.iter().copied())
            {
                return Ok(Answer {
                    result: current(session, id)?,
                    ..Answer::default()
                });
            }
            session
                .apply_with(|store| {
                    for (to, check) in item_ids.iter().enumerate() {
                        let from = store
                            .get(id)
                            .and_then(|it| it.checklist.iter().position(|c| c.id == *check))
                            .ok_or(Error::UnknownItem(*check))?;
                        if from != to {
                            let delta = to as i32 - from as i32;
                            store.apply(
                                Action::MoveCheck {
                                    id,
                                    check: *check,
                                    delta,
                                },
                                now,
                            )?;
                        }
                    }
                    Ok(())
                })
                .map_err(checklist_message)?;
            done(session, id, Change::ChecklistReordered)
        }
        Tool::CheckItem {
            task_id,
            item_id,
            done: tick,
        } => {
            let id = *task_id;
            let step = in_focus(session.store(), id)?
                .checklist
                .iter()
                .find(|c| c.id == *item_id)
                .ok_or_else(|| checklist_message(Error::UnknownItem(*item_id)))?;
            if step.done == *tick {
                return Ok(Answer {
                    result: current(session, id)?,
                    ..Answer::default()
                });
            }
            session
                .apply(
                    Action::ToggleCheck {
                        id,
                        check: *item_id,
                    },
                    now,
                )
                .map_err(checklist_message)?;
            let change = if *tick {
                Change::ItemChecked
            } else {
                Change::ItemUnchecked
            };
            done(session, id, change)
        }
        Tool::AppendNote { task_id, text } => {
            let id = *task_id;
            let note = in_focus(session.store(), id)?.note.trim_end().to_string();
            let text = text.trim();
            if text.is_empty() {
                return Err("nothing to add to the note".into());
            }
            let note = if note.is_empty() {
                text.to_string()
            } else {
                format!("{note}\n\n{text}")
            };
            session
                .apply(Action::SetNote { id, note }, now)
                .map_err(|e| e.to_string())?;
            done(session, id, Change::NoteAppended)
        }
        Tool::AddResource { task_id, target } => {
            let id = *task_id;
            let it = in_focus(session.store(), id)?;
            let normal = normalize(target.trim());
            let kind = classify(&normal)
                .ok_or(format!("not a link, file path or mail address: {target}"))?;
            if it.resources.iter().any(|r| r.target == normal) {
                return Err("this resource is attached already".into());
            }
            session
                .apply(
                    Action::AddResource {
                        id,
                        target: normal.clone(),
                    },
                    now,
                )
                .map_err(|e| e.to_string())?;
            let label = session
                .store()
                .get(id)
                .and_then(|it| it.resources.iter().find(|r| r.target == normal))
                .map(|r| r.shown_label())
                .unwrap_or_default();
            let mut answer = done(session, id, Change::ResourceAdded { label })?;
            if kind == ResourceType::Url {
                answer.learn.push(normal);
            }
            Ok(answer)
        }
        Tool::RenameChecklistItem {
            task_id,
            item_id,
            text,
        } => {
            let id = *task_id;
            in_focus(session.store(), id)?;
            let renamed = session.apply(
                Action::RenameCheck {
                    id,
                    check: *item_id,
                    text: text.clone(),
                },
                now,
            );
            match renamed {
                Ok(()) => done(session, id, Change::ItemRenamed),
                Err(Error::Unchanged) => Ok(Answer {
                    result: current(session, id)?,
                    ..Answer::default()
                }),
                Err(e) => Err(checklist_message(e)),
            }
        }
        Tool::RenameTask { task_id, title } => {
            let id = *task_id;
            in_focus(session.store(), id)?;
            let title = title.trim();
            if title.is_empty() {
                return Err("a task needs a title".into());
            }
            match session.apply(
                Action::Rename {
                    id,
                    title: title.to_string(),
                },
                now,
            ) {
                Ok(()) => done(
                    session,
                    id,
                    Change::TaskRenamed {
                        title: title.to_string(),
                    },
                ),
                Err(Error::Unchanged) => Ok(Answer {
                    result: current(session, id)?,
                    ..Answer::default()
                }),
                Err(e) => Err(e.to_string()),
            }
        }
        Tool::AddTask {
            title,
            place,
            note,
            checklist,
            links,
        } => {
            let title = title.trim();
            if title.is_empty() {
                return Err("an entry needs a title".into());
            }
            let mut item = NewItem::new(title);
            item.note = note.trim().to_string();
            let steps = checklist
                .iter()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty());
            item.checklist = steps.collect();
            let mut learn = Vec::new();
            for link in links {
                let target = normalize(link.trim());
                let kind = classify(&target).ok_or(format!("not a link or path: {link}"))?;
                if item.resources.iter().any(|r| r.target == target) {
                    continue;
                }
                if kind == ResourceType::Url {
                    learn.push(target.clone());
                }
                item.resources.push(NewResource {
                    kind,
                    target,
                    label: None,
                });
            }
            let new = item.id;
            // Never on #1: what comes next is the user's choice (D4, D50).
            let target = match place {
                Place::Focus => Target::Focus,
                Place::Idea => Target::Idea,
            };
            session
                .apply(Action::Add { item, target }, now)
                .map_err(|e| e.to_string())?;
            let mut result = json!({ "id": new, "title": title, "place": place });
            if *place == Place::Focus {
                let focus = session.store().list(State::Focus);
                let position = focus
                    .iter()
                    .position(|it| it.id == new)
                    .map_or(0, |n| n + 1);
                result["focus_position"] = position.into();
            }
            Ok(Answer {
                result,
                change: Some(Change::TaskAdded {
                    title: title.to_string(),
                    place: *place,
                }),
                learn,
            })
        }
        Tool::AddSteps { entry_id, steps } => {
            let id = *entry_id;
            let title = open_entry(session.store(), id)?.effective_title();
            let steps: Vec<&str> = steps
                .iter()
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .collect();
            if steps.is_empty() {
                return Err("no steps to add".into());
            }
            session
                .apply_with(|store| {
                    for step in &steps {
                        let text = (*step).to_string();
                        store.apply(Action::AddCheck { id, text }, now)?;
                    }
                    Ok(())
                })
                .map_err(|e| e.to_string())?;
            let count = steps.len();
            Ok(Answer {
                result: json!({ "id": id, "title": title, "added": count }),
                change: Some(Change::StepsAdded { title, count }),
                ..Answer::default()
            })
        }
        Tool::DeleteEntry { entry_id } => {
            let id = *entry_id;
            let title = open_entry(session.store(), id)?.effective_title();
            session
                .apply(Action::Delete(id), now)
                .map_err(|e| e.to_string())?;
            Ok(Answer {
                result: json!({ "id": id, "title": title, "deleted": true }),
                change: Some(Change::TaskDeleted { title }),
                ..Answer::default()
            })
        }
    }
}

/// An entry that is not finished: what is done stays as it is.
fn open_entry(store: &Store, id: Id) -> Result<&Item, String> {
    let it = store.get(id).ok_or(format!("there is no entry {id}"))?;
    if it.state == State::Done {
        return Err("this entry is finished".into());
    }
    Ok(it)
}

/// What `tasqlet mcp --spex` offers besides [`tools`] (D73).
pub fn spex_tools() -> Vec<Value> {
    let entry_id = json!({ "type": "string", "description": "An id from list_tasks." });
    vec![
        json!({
            "name": "add_steps",
            "description": "Add steps at the end of any open task or idea, once the user has confirmed.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "entry_id": entry_id,
                    "steps": { "type": "array", "items": { "type": "string" }, "minItems": 1 },
                },
                "required": ["entry_id", "steps"],
                "additionalProperties": false,
            },
        }),
        json!({
            "name": "delete_entry",
            "description": "Delete an open task or idea, once the user has confirmed exactly this.",
            "annotations": { "destructiveHint": true },
            "inputSchema": {
                "type": "object",
                "properties": { "entry_id": entry_id },
                "required": ["entry_id"],
                "additionalProperties": false,
            },
        }),
    ]
}

/// Said by every writing tool: only on the user's request.
const ON_REQUEST: &str = "Only when the user asks for it.";

const TASK_ID: &str = "The id of the task in focus, from current_task. Refused if the user has \
    taken another task into focus meanwhile.";

/// The tools with their description and input schema (JSON Schema), as MCP lists them.
pub fn tools() -> Vec<Value> {
    let task_id = json!({ "type": "string", "description": TASK_ID });
    let item_id =
        json!({ "type": "string", "description": "A checklist item id from current_task." });
    let tool = |name: &str, description: String, properties: Value, required: &[&str]| {
        json!({
            "name": name,
            "description": description,
            "inputSchema": {
                "type": "object",
                "properties": properties,
                "required": required,
                "additionalProperties": false,
            },
        })
    };
    let mut tools = vec![
        tool(
            "current_task",
            "The task the user has in focus in Tasqlet (#1): title, status, note, checklist and \
             resources (links, files, mails), each with its id. Only this task can be changed; \
             if the user means another one, ask them to take it into focus first. Read it \
             before changing anything."
                .into(),
            json!({}),
            &[],
        ),
        tool(
            "add_checklist_items",
            format!(
                "Add steps to the checklist of the task in focus, at the end or from a 1-based \
                 position on. {ON_REQUEST}"
            ),
            json!({
                "task_id": task_id,
                "items": { "type": "array", "items": { "type": "string" }, "minItems": 1,
                           "description": "The steps, short and in the user's language." },
                "position": { "type": "integer", "minimum": 1,
                              "description": "Where the first new step goes; at the end if left out." },
            }),
            &["task_id", "items"],
        ),
        tool(
            "remove_checklist_items",
            format!("Delete steps from the checklist of the task in focus. {ON_REQUEST}"),
            json!({
                "task_id": task_id,
                "item_ids": { "type": "array", "items": { "type": "string" }, "minItems": 1 },
            }),
            &["task_id", "item_ids"],
        ),
        tool(
            "move_checklist_item",
            format!(
                "Move one step of the checklist of the task in focus to a 1-based position. \
                 {ON_REQUEST}"
            ),
            json!({
                "task_id": task_id,
                "item_id": item_id,
                "position": { "type": "integer", "minimum": 1 },
            }),
            &["task_id", "item_id", "position"],
        ),
        tool(
            "reorder_checklist",
            format!(
                "Put the whole checklist of the task in focus into a new order: every item id \
                 exactly once. {ON_REQUEST}"
            ),
            json!({
                "task_id": task_id,
                "item_ids": { "type": "array", "items": { "type": "string" } },
            }),
            &["task_id", "item_ids"],
        ),
        tool(
            "check_item",
            format!(
                "Tick a step of the checklist of the task in focus, or untick it with \
                 done=false. {ON_REQUEST}"
            ),
            json!({
                "task_id": task_id,
                "item_id": item_id,
                "done": { "type": "boolean", "default": true },
            }),
            &["task_id", "item_id"],
        ),
        tool(
            "rename_checklist_item",
            format!(
                "Reword a step of the checklist of the task in focus; its place and tick stay. \
                 {ON_REQUEST}"
            ),
            json!({
                "task_id": task_id,
                "item_id": item_id,
                "text": { "type": "string" },
            }),
            &["task_id", "item_id", "text"],
        ),
        tool(
            "rename_task",
            format!(
                "Give the task in focus a clearer title, short and in the user's language. \
                 {ON_REQUEST}"
            ),
            json!({ "task_id": task_id, "title": { "type": "string" } }),
            &["task_id", "title"],
        ),
        tool(
            "append_note",
            format!(
                "Add a paragraph at the end of the note of the task in focus, e.g. a finding. \
                 Plain text; the note is never replaced. {ON_REQUEST}"
            ),
            json!({ "task_id": task_id, "text": { "type": "string" } }),
            &["task_id", "text"],
        ),
        tool(
            "add_resource",
            format!(
                "Attach a link (URL), file path or mail address to the task in focus. {ON_REQUEST}"
            ),
            json!({ "task_id": task_id, "target": { "type": "string" } }),
            &["task_id", "target"],
        ),
        tool(
            "add_task",
            format!(
                "Capture a new entry: a task at the end of the user's focus list (default) or an \
                 idea. It is not started and does not replace the task in focus. For an idea the checklist becomes its bullet points. {ON_REQUEST}"
            ),
            json!({
                "title": { "type": "string" },
                "place": { "type": "string", "enum": ["focus", "idea"],
                           "default": "focus" },
                "note": { "type": "string" },
                "checklist": { "type": "array", "items": { "type": "string" } },
                "links": { "type": "array", "items": { "type": "string" },
                           "description": "URLs, file paths or mail addresses to attach." },
            }),
            &["title"],
        ),
    ];
    // Says to the assistant that reading needs no asking.
    tools[0]["annotations"] = json!({ "readOnlyHint": true });
    tools.extend(ai_read::tools());
    tools
}

/// Name and description of the prompt `review_task`.
pub const REVIEW_PROMPT: (&str, &str) = (
    "review_task",
    "Review the task in focus: is it clear, are steps or resources missing?",
);

/// The text of the prompt `review_task`.
pub fn review_prompt() -> String {
    "Read the task I have in focus in Tasqlet with current_task. Review it: Is the goal clear? \
     Are steps missing from the checklist, or is their order off? Are resources missing that I \
     will need? Suggest improvements, in my language, and change the task only after I agree."
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 10, 0, 0).unwrap()
    }

    fn call(s: &mut Session, name: &str, args: Value) -> Result<Answer, String> {
        run(s, &Tool::from_call(name, Some(args))?, now())
    }

    /// A session with a started task on #1 holding steps `a`, `b`, `c`, and a second task.
    fn session() -> (Session, Id) {
        let mut s = Session::new(Store::new());
        let mut first = NewItem::new("Release");
        first.checklist = vec!["a".into(), "b".into(), "c".into()];
        let id = first.id;
        s.apply(
            Action::Add {
                item: first,
                target: Target::Now,
            },
            now(),
        )
        .unwrap();
        s.apply(
            Action::Add {
                item: NewItem::new("Other"),
                target: Target::Focus,
            },
            now(),
        )
        .unwrap();
        (s, id)
    }

    fn steps(s: &Session, id: Id) -> Vec<String> {
        s.store()
            .get(id)
            .unwrap()
            .checklist
            .iter()
            .map(|c| c.text.clone())
            .collect()
    }

    fn step(s: &Session, id: Id, n: usize) -> String {
        s.store().get(id).unwrap().checklist[n].id.to_string()
    }

    #[test]
    fn current_task_shows_only_the_task_in_focus_without_times() {
        let (mut s, id) = session();
        let r = call(&mut s, "current_task", json!({})).unwrap();
        assert_eq!(r.result["id"], id.to_string());
        assert_eq!(r.result["title"], "Release");
        assert_eq!(r.result["status"], "in progress");
        assert_eq!(r.result["checklist"][1]["position"], 2);
        assert!(r.result.get("created_at").is_none());
        assert!(r.change.is_none());
        let r = run(&mut Session::new(Store::new()), &Tool::CurrentTask, now()).unwrap();
        assert_eq!(r.result["task"], Value::Null);
        // Arguments are optional for it.
        assert_eq!(
            Tool::from_call("current_task", None).unwrap(),
            Tool::CurrentTask
        );
    }

    #[test]
    fn adding_steps_at_the_end_or_at_a_place_is_one_undo_step() {
        let (mut s, id) = session();
        let r = call(
            &mut s,
            "add_checklist_items",
            json!({ "task_id": id, "items": ["x", " ", "y"], "position": 2 }),
        )
        .unwrap();
        assert_eq!(r.change, Some(Change::ChecklistAdded { count: 2 }));
        assert_eq!(steps(&s, id), ["a", "x", "y", "b", "c"]);
        assert_eq!(r.result["checklist"][1]["text"], "x");
        call(
            &mut s,
            "add_checklist_items",
            json!({ "task_id": id, "items": ["z"], "position": 99 }),
        )
        .unwrap();
        assert_eq!(steps(&s, id).last().unwrap(), "z");
        s.undo().unwrap();
        s.undo().unwrap();
        assert_eq!(steps(&s, id), ["a", "b", "c"]);
        assert!(
            call(
                &mut s,
                "add_checklist_items",
                json!({ "task_id": id, "items": ["  "] })
            )
            .is_err()
        );
    }

    #[test]
    fn removing_moving_reordering_and_ticking_steps() {
        let (mut s, id) = session();
        let (a, b, c) = (step(&s, id, 0), step(&s, id, 1), step(&s, id, 2));
        call(
            &mut s,
            "move_checklist_item",
            json!({ "task_id": id, "item_id": a, "position": 3 }),
        )
        .unwrap();
        assert_eq!(steps(&s, id), ["b", "c", "a"]);
        call(
            &mut s,
            "reorder_checklist",
            json!({ "task_id": id, "item_ids": [c, a, b] }),
        )
        .unwrap();
        assert_eq!(steps(&s, id), ["c", "a", "b"]);
        assert!(
            call(
                &mut s,
                "reorder_checklist",
                json!({ "task_id": id, "item_ids": [c, a] })
            )
            .is_err(),
            "every item exactly once"
        );
        let r = call(&mut s, "check_item", json!({ "task_id": id, "item_id": a })).unwrap();
        assert_eq!(r.change, Some(Change::ItemChecked));
        assert!(s.store().get(id).unwrap().checklist[1].done);
        let again = call(&mut s, "check_item", json!({ "task_id": id, "item_id": a })).unwrap();
        assert!(
            again.change.is_none(),
            "ticking a ticked step changes nothing"
        );
        call(
            &mut s,
            "remove_checklist_items",
            json!({ "task_id": id, "item_ids": [a, b] }),
        )
        .unwrap();
        assert_eq!(steps(&s, id), ["c"]);
        s.undo().unwrap();
        assert_eq!(steps(&s, id), ["c", "a", "b"]);
        // An unknown step removes nothing, not even the known one before it.
        let unknown = Id::generate();
        assert!(
            call(
                &mut s,
                "remove_checklist_items",
                json!({ "task_id": id, "item_ids": [c, unknown] })
            )
            .is_err()
        );
        assert_eq!(steps(&s, id).len(), 3);
    }

    #[test]
    fn writing_is_refused_once_another_task_is_in_focus() {
        let (mut s, id) = session();
        let other = s.store().list(State::Focus)[1].id;
        s.apply(Action::Start(other), now()).unwrap();
        let err = call(
            &mut s,
            "append_note",
            json!({ "task_id": id, "text": "finding" }),
        )
        .unwrap_err();
        assert!(err.contains("no longer in focus"), "{err}");
        assert!(s.store().get(id).unwrap().note.is_empty());
        // Nor can it reach a task that is not in focus by its id.
        assert!(
            call(
                &mut s,
                "add_checklist_items",
                json!({ "task_id": id, "items": ["x"] })
            )
            .is_err()
        );
    }

    #[test]
    fn note_resources_and_new_tasks() {
        let (mut s, id) = session();
        call(
            &mut s,
            "append_note",
            json!({ "task_id": id, "text": "first" }),
        )
        .unwrap();
        call(
            &mut s,
            "append_note",
            json!({ "task_id": id, "text": "second" }),
        )
        .unwrap();
        assert_eq!(s.store().get(id).unwrap().note, "first\n\nsecond");

        let r = call(
            &mut s,
            "add_resource",
            json!({ "task_id": id, "target": "https://github.com/o/repo/pull/7" }),
        )
        .unwrap();
        assert_eq!(
            r.change,
            Some(Change::ResourceAdded {
                label: "PR #7".into()
            })
        );
        assert_eq!(r.learn, ["https://github.com/o/repo/pull/7"]);
        assert!(
            call(
                &mut s,
                "add_resource",
                json!({ "task_id": id, "target": "https://github.com/o/repo/pull/7" })
            )
            .is_err()
        );
        assert!(
            call(
                &mut s,
                "add_resource",
                json!({ "task_id": id, "target": "no link" })
            )
            .is_err()
        );

        let r = call(
            &mut s,
            "add_task",
            json!({ "title": "Ask @Anna", "checklist": ["one"] }),
        )
        .unwrap();
        assert_eq!(r.result["focus_position"], 3);
        let focus = s.store().list(State::Focus);
        assert_eq!(focus[0].id, id, "the task in focus stays #1");
        assert_eq!(focus[2].title, "Ask @Anna", "a name is just text");
        assert!(!focus[2].active);
    }

    #[test]
    fn rewording_a_step_and_the_title() {
        let (mut s, id) = session();
        let b = step(&s, id, 1);
        call(&mut s, "check_item", json!({ "task_id": id, "item_id": b })).unwrap();
        let r = call(
            &mut s,
            "rename_checklist_item",
            json!({ "task_id": id, "item_id": b, "text": " B, clearer " }),
        )
        .unwrap();
        assert_eq!(r.change, Some(Change::ItemRenamed));
        let it = s.store().get(id).unwrap();
        assert_eq!(it.checklist[1].text, "B, clearer");
        assert!(it.checklist[1].done, "place and tick stay");
        let same = call(
            &mut s,
            "rename_checklist_item",
            json!({ "task_id": id, "item_id": b, "text": "B, clearer" }),
        )
        .unwrap();
        assert!(same.change.is_none());
        assert!(
            call(
                &mut s,
                "rename_checklist_item",
                json!({ "task_id": id, "item_id": b, "text": " " })
            )
            .is_err()
        );

        let r = call(
            &mut s,
            "rename_task",
            json!({ "task_id": id, "title": "Release 0.5 vorbereiten" }),
        )
        .unwrap();
        assert_eq!(r.result["title"], "Release 0.5 vorbereiten");
        assert!(call(&mut s, "rename_task", json!({ "task_id": id, "title": "" })).is_err());
        s.undo().unwrap();
        assert_eq!(s.store().get(id).unwrap().title, "Release");
        // Only the task in focus.
        let other = s.store().list(State::Focus)[1].id;
        assert!(
            call(
                &mut s,
                "rename_task",
                json!({ "task_id": other, "title": "x" })
            )
            .is_err()
        );
    }

    #[test]
    fn new_entries_as_task_or_idea() {
        let (mut s, id) = session();
        let r = call(
            &mut s,
            "add_task",
            json!({ "title": "Rename folder", "place": "focus", "checklist": ["one"] }),
        )
        .unwrap();
        assert_eq!(
            r.change,
            Some(Change::TaskAdded {
                title: "Rename folder".into(),
                place: Place::Focus
            })
        );
        assert_eq!(r.result["focus_position"], 3);
        let focus = s.store().list(State::Focus);
        assert_eq!(focus[2].checklist[0].text, "one");
        call(
            &mut s,
            "add_task",
            json!({ "title": "Dark mode", "place": "idea", "note": "Why", "checklist": ["a", "b"] }),
        )
        .unwrap();
        let idea = s.store().list(State::Idea)[0].clone();
        assert_eq!(idea.note, "Why");
        assert_eq!(idea.checklist.len(), 2);
        assert_eq!(s.store().list(State::Focus)[0].id, id);
        for refused in ["now", "intermezzo", "delegated"] {
            assert!(
                call(
                    &mut s,
                    "add_task",
                    json!({ "title": "x", "place": refused })
                )
                .is_err(),
                "{refused}"
            );
        }
    }

    #[test]
    fn unknown_tools_and_arguments_are_refused() {
        assert!(Tool::from_call("finish_task", None).is_err());
        let id = Id::generate();
        let extra = json!({ "task_id": id, "text": "x", "replace": true });
        assert!(Tool::from_call("append_note", Some(extra)).is_err());
        assert!(Tool::from_call("append_note", Some(json!({ "text": "x" }))).is_err());
    }

    #[test]
    fn every_listed_tool_can_be_called() {
        for tool in tools() {
            let name = tool["name"].as_str().unwrap();
            let err = Tool::from_call(name, Some(json!({})))
                .err()
                .unwrap_or_default();
            assert!(!err.contains("unknown variant"), "{name}: {err}");
        }
    }

    #[test]
    fn spex_changes_any_open_entry_in_one_undo_step() {
        let (mut s, first) = session();
        let other = s.store().list(State::Focus)[1].id;
        let args = json!({ "entry_id": other, "steps": ["one", " ", "two"] });
        let answer = call(&mut s, "add_steps", args).unwrap();
        assert_eq!(steps(&s, other), ["one", "two"]);
        let title = "Other".to_string();
        assert_eq!(answer.change, Some(Change::StepsAdded { title, count: 2 }));
        s.undo().unwrap();
        assert!(steps(&s, other).is_empty());
        call(&mut s, "delete_entry", json!({ "entry_id": first })).unwrap();
        assert!(s.store().get(first).is_none());
        assert!(call(&mut s, "delete_entry", json!({ "entry_id": first })).is_err());
        s.undo().unwrap();
        assert_eq!(steps(&s, first), ["a", "b", "c"]);
        s.apply(Action::Finish(first), now()).unwrap();
        assert!(call(&mut s, "delete_entry", json!({ "entry_id": first })).is_err());
    }

    #[test]
    fn what_only_spex_may_is_not_offered_to_assistants() {
        let names = |tools: Vec<Value>| -> Vec<String> {
            let name = |t: &Value| t["name"].as_str().unwrap().to_string();
            tools.iter().map(name).collect()
        };
        let open = names(tools());
        for name in names(spex_tools()) {
            assert!(!open.contains(&name), "{name}");
            let args = json!({ "entry_id": NewItem::new("x").id, "steps": ["x"] });
            let args = if name == "delete_entry" {
                json!({ "entry_id": args["entry_id"] })
            } else {
                args
            };
            assert!(
                Tool::from_call(&name, Some(args)).unwrap().only_spex(),
                "{name}"
            );
        }
    }
}
