//! Field changes in a format-3 mod: the typed value, and the intent that sets it.

use super::document::{entry_value, intents_of};
use crate::error::Result;
use serde_json::{Value, json};

/// Sets a field of a record through a format-3 intent, replacing an earlier intent for the same record.
pub(super) fn set_field_intent(
    doc: &mut Value,
    game_file: &str,
    record_key: u64,
    record_name: &str,
    field: &str,
    new_value: &str,
) -> Result<()> {
    let parsed_val = parse_field_value(new_value);
    let intents = intents_of(doc, game_file)?;
    let existing_idx = intents.iter().position(|i| {
        i.get("field").and_then(|f| f.as_str()) == Some(field)
            && (i.get("key").and_then(|k| k.as_u64()) == Some(record_key)
                || (!record_name.is_empty()
                    && i.get("entry").and_then(|e| e.as_str()) == Some(record_name)))
    });
    match existing_idx {
        Some(idx) => {
            intents[idx]["new"] = parsed_val;
        }
        None => {
            intents.push(json!({
                "entry": entry_value(record_name),
                "key": record_key,
                "field": field,
                "op": "set",
                "new": parsed_val
            }));
        }
    }
    Ok(())
}

/// Reads a typed value as the JSON type it looks like: a number, a boolean, JSON, or text.
fn parse_field_value(new_value: &str) -> Value {
    if let Ok(n) = new_value.trim().parse::<i64>() {
        json!(n)
    } else if let Ok(f) = new_value.trim().parse::<f64>() {
        json!(f)
    } else if new_value.trim() == "true" {
        json!(true)
    } else if new_value.trim() == "false" {
        json!(false)
    } else if let Ok(val) = serde_json::from_str::<Value>(new_value) {
        val
    } else {
        json!(new_value.trim())
    }
}
