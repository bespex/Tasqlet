//! Search for the interface (docs/KONZEPT.md 6.4, plan 1.10): the matching is the core's, this
//! only hands the hits over in the shape of the snapshot.

use serde_json::{Value, json};
use tasqlet_core::search::{self, Scope};
use tauri::{AppHandle, Manager};

use crate::data::{Data, item_json};

/// Most hits shown; a longer list is no use in a popover.
const LIMIT: usize = 50;
/// How many finished items the search shows without a query.
const RECENT: usize = 10;

/// The items in `scope` matching `query`, best first. Without a query the recently finished ones
/// (`recent`), or nothing when only open items are asked for.
#[tauri::command]
pub fn search(app: AppHandle, query: String, scope: Option<Scope>) -> Value {
    let store = app.state::<Data>().store();
    let scope = scope.unwrap_or_default();
    let blank = search::terms(&query).is_empty();
    let recent = blank && scope != Scope::Open;
    let hits = if recent {
        search::recently_done(&store, RECENT)
    } else if blank {
        Vec::new()
    } else {
        search::search(&store, &query, scope, LIMIT)
    };
    json!({
        "recent": recent,
        "items": hits.into_iter().map(item_json).collect::<Vec<_>>(),
    })
}
