//! Clearing old finished items from the settings (D78); what is old and what goes is the core's.

use chrono::{Local, Utc};
use serde_json::{Value, json};
use tasqlet_core::cleanup::{self, Age};
use tasqlet_core::{Action, Error};
use tauri::{AppHandle, Manager};

use crate::data::{Data, changed};

/// How many finished items are older than each age, the longest first.
#[tauri::command]
pub fn old_done(app: AppHandle) -> Value {
    let counts = cleanup::counts(&app.state::<Data>().store(), Local::now());
    counts
        .into_iter()
        .map(|(age, count)| json!({"age": age, "count": count}))
        .collect()
}

/// Delete the finished items older than `age`. Returns how many went and the `version` for
/// [`undo_clear_done`].
#[tauri::command]
pub fn clear_done(app: AppHandle, age: Age) -> Result<Value, String> {
    let before = age.cutoff(Local::now());
    let result = app.state::<Data>().change(|session| {
        let count = cleanup::count(session.store(), before);
        match session.apply(Action::ClearDone { before }, Utc::now()) {
            Ok(()) | Err(Error::Unchanged) => {
                Ok(json!({"count": count, "version": session.version()}))
            }
            Err(e) => Err(e.to_string()),
        }
    });
    changed(&app);
    result
}

/// Bring them back, as long as nothing else was changed since.
#[tauri::command]
pub fn undo_clear_done(app: AppHandle, version: u64) -> Result<(), String> {
    let result = app
        .state::<Data>()
        .change(|session| session.undo_if(version));
    changed(&app);
    result.map_err(|e| e.to_string())
}
