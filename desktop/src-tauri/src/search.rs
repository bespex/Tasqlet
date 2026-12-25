//! Search for the interface (docs/KONZEPT.md 6.4, plan 1.10): matching and what shows without a query are
//! the core's, this only hands the hits over in the shape of the snapshot.

use serde_json::{Value, json};
use tasqlet_core::search::{self, Scope};
use tauri::{AppHandle, Manager};

use crate::data::{Data, item_json};

/// The items in `scope` matching `query`, best first; without a query the recently finished ones
/// (`recent`), see [`search::find`].
#[tauri::command]
pub fn search(app: AppHandle, query: String, scope: Option<Scope>) -> Value {
    let store = app.state::<Data>().store();
    let found = search::find(&store, &query, scope.unwrap_or_default());
    json!({
        "recent": found.recent,
        "items": found.items.into_iter().map(item_json).collect::<Vec<_>>(),
    })
}
