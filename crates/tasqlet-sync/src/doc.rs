//! The synced data as a flat map from field paths to JSON values (A4). The sync core does not know
//! what the records are; the app turns its data into a [`Doc`] and back.
//!
//! Paths: `<record>/<field>` for a plain field, `<record>/<collection>/<element>/<field>` for a
//! field of an element of a collection kept by ID (checklist, resources). Every record and element
//! has an existence field `@` (`true`), and every element a position `#`; a deletion is the change
//! of `@` to `false` (tombstone), never a missing path. Path segments must not contain `/`.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

/// Existence field of a record or element.
pub const EXISTS: &str = "@";
/// Position of an element within its collection.
pub const POSITION: &str = "#";

pub type Doc = BTreeMap<String, Value>;

/// Add a record to `doc`. `fields` are its top-level fields; those named in `collections` must be
/// arrays of objects with a string `id` and are split into elements. `id` fields are left out.
pub fn add_record(doc: &mut Doc, record: &str, fields: &Map<String, Value>, collections: &[&str]) {
    doc.insert(format!("{record}/{EXISTS}"), Value::Bool(true));
    for (name, value) in fields {
        if name == "id" {
            continue;
        }
        match (collections.contains(&name.as_str()), value) {
            (true, Value::Array(elements)) => {
                for (pos, element) in elements.iter().enumerate() {
                    let Some(obj) = element.as_object() else {
                        continue;
                    };
                    let Some(id) = obj.get("id").and_then(Value::as_str) else {
                        continue;
                    };
                    let base = format!("{record}/{name}/{id}");
                    doc.insert(format!("{base}/{EXISTS}"), Value::Bool(true));
                    doc.insert(format!("{base}/{POSITION}"), Value::from(pos));
                    for (field, v) in obj {
                        if field != "id" {
                            doc.insert(format!("{base}/{field}"), v.clone());
                        }
                    }
                }
            }
            _ => {
                doc.insert(format!("{record}/{name}"), value.clone());
            }
        }
    }
}

/// Canonical text of a value: object keys sorted at every level, so equal values give equal text
/// on every device and with every serde_json feature set.
pub fn canonical(value: &Value) -> String {
    fn write(v: &Value, out: &mut String) {
        match v {
            Value::Object(map) => {
                let mut keys: Vec<_> = map.keys().collect();
                keys.sort();
                out.push('{');
                for (i, k) in keys.into_iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&Value::String(k.clone()).to_string());
                    out.push(':');
                    write(&map[k], out);
                }
                out.push('}');
            }
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(item, out);
                }
                out.push(']');
            }
            other => out.push_str(&other.to_string()),
        }
    }
    let mut out = String::new();
    write(value, &mut out);
    out
}

/// 64-bit FNV-1a of the canonical text, as 16 hex digits. Only used to notice that a value changed.
pub fn fingerprint(value: &Value) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in canonical(value).bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn splits_collections_into_elements_with_position() {
        let mut doc = Doc::new();
        let fields = json!({
            "id": "R1", "title": "T", "tags": ["a"],
            "checklist": [{"id": "C2", "text": "b", "done": false}, {"id": "C1", "text": "a", "done": true}]
        });
        add_record(&mut doc, "R1", fields.as_object().unwrap(), &["checklist"]);
        assert_eq!(doc["R1/@"], json!(true));
        assert_eq!(doc["R1/title"], json!("T"));
        assert_eq!(doc["R1/tags"], json!(["a"]));
        assert_eq!(doc["R1/checklist/C2/#"], json!(0));
        assert_eq!(doc["R1/checklist/C1/#"], json!(1));
        assert_eq!(doc["R1/checklist/C1/done"], json!(true));
        assert!(!doc.contains_key("R1/id") && !doc.contains_key("R1/checklist/C1/id"));
    }

    #[test]
    fn fingerprint_ignores_key_order() {
        let a: Value =
            serde_json::from_str(r#"{"b":1,"a":{"y":2,"x":[1,{"q":0,"p":1}]}}"#).unwrap();
        let b: Value =
            serde_json::from_str(r#"{"a":{"x":[1,{"p":1,"q":0}],"y":2},"b":1}"#).unwrap();
        assert_eq!(fingerprint(&a), fingerprint(&b));
        assert_ne!(fingerprint(&a), fingerprint(&json!({"b": 2})));
    }
}
