//! Items of Tasqlet up to 0.6: the states `intermezzo` ("Zwischendurch") and `delegated`
//! ("Delegiert") are gone (D53). Such items become focus items at the end of the list.
//!
//! This works on the raw JSON, before it is read into the current types, and stays for good: not
//! only old files hold these states, devices with an older version keep sending them. An item whose
//! state cannot be read would be dropped when merging and then reported as deleted to all devices.

use serde_json::{Map, Value};

/// `order` of former intermezzo items starts here, that of delegated ones twice as high: behind
/// every focus item until the list is renumbered.
const BEHIND: u32 = 1 << 30;

/// Turn an item of an older version into one of today. Returns whether it was one.
pub(crate) fn convert(item: &mut Map<String, Value>) -> bool {
    let was_one = convert_state(item);
    // Fields only the earlier versions had. Unknown fields are kept (D58), these must not be.
    item.remove("delegated_to");
    item.remove("delegated_at");
    was_one
}

fn convert_state(item: &mut Map<String, Value>) -> bool {
    let order = item.get("order").and_then(Value::as_u64).unwrap_or(0);
    let order = u32::try_from(order).unwrap_or(u32::MAX).min(BEHIND - 1);
    let order = match item.get("state").and_then(Value::as_str) {
        Some("intermezzo") => BEHIND + order,
        Some("delegated") => {
            keep_name(item);
            2 * BEHIND + order
        }
        _ => return false,
    };
    item.insert("state".into(), "focus".into());
    item.insert("active".into(), false.into());
    item.insert("last_active".into(), false.into());
    item.insert("order".into(), order.into());
    true
}

/// The person an item was delegated to stays as a line at the end of the note.
fn keep_name(item: &mut Map<String, Value>) {
    let name = item.get("delegated_to").and_then(Value::as_str);
    let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) else {
        return;
    };
    let line = format!("Delegiert an {name}");
    let note = item.get("note").and_then(Value::as_str).unwrap_or_default();
    if note.lines().any(|l| l.trim() == line) {
        return;
    }
    let note = match note.trim_end() {
        "" => line,
        text => format!("{text}\n\n{line}"),
    };
    item.insert("note".into(), note.into());
}

/// Convert the items of a data file. Returns whether there were any.
pub(crate) fn convert_file(file: &mut Value) -> bool {
    let Some(items) = file.get_mut("items").and_then(Value::as_array_mut) else {
        return false;
    };
    let mut any = false;
    for item in items.iter_mut().filter_map(Value::as_object_mut) {
        any |= convert(item);
    }
    any
}

/// Whether this version can read an item in this state.
pub(crate) fn is_known_state(state: &str) -> bool {
    matches!(
        state,
        "idea" | "focus" | "done" | "intermezzo" | "delegated"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::State;
    use serde_json::json;

    fn converted(mut v: Value) -> Value {
        convert(v.as_object_mut().unwrap());
        v
    }

    #[test]
    fn intermezzo_items_go_behind_focus_and_delegated_ones_behind_them() {
        let z = converted(json!({ "state": "intermezzo", "order": 3 }));
        let d = converted(json!({ "state": "delegated", "order": 0 }));
        assert_eq!(z["state"], "focus");
        assert_eq!(d["state"], "focus");
        assert!(z["order"].as_u64() > Some(1_000_000));
        assert!(d["order"].as_u64() > z["order"].as_u64());
    }

    #[test]
    fn the_name_stays_in_the_note_once() {
        let d = json!({ "state": "delegated", "note": "Zahlen prüfen\n", "delegated_to": "Jonas" });
        let mut once = converted(d);
        assert_eq!(once["note"], "Zahlen prüfen\n\nDelegiert an Jonas");
        once["state"] = "delegated".into();
        assert_eq!(converted(once.clone())["note"], once["note"]);
        let bare = converted(json!({ "state": "delegated", "delegated_to": "Jonas" }));
        assert_eq!(bare["note"], "Delegiert an Jonas");
    }

    #[test]
    fn items_of_today_stay_as_they_are_without_the_fields_of_earlier_versions() {
        for state in ["focus", "idea", "done"] {
            let item = json!({ "state": state, "order": 2, "delegated_to": "Jonas" });
            assert_eq!(
                converted(item),
                json!({ "state": state, "order": 2 }),
                "unknown fields are kept (D58), these are not unknown"
            );
        }
    }

    #[test]
    fn every_state_is_known() {
        for state in [State::Idea, State::Focus, State::Done] {
            let name = serde_json::to_value(state).unwrap();
            assert!(is_known_state(name.as_str().unwrap()));
        }
        assert!(!is_known_state("someday"));
    }
}
