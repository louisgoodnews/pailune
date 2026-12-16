//! Sets a value in the document and rebases its offsets.

use super::PATCHED_KEYS;
use super::Slot;
use super::pretty;
use serde_json::Value;

/// `text` with the value at `slot` replaced by `value`, pretty-printed.
pub fn set(text: &str, slot: Slot, value: Value) -> Result<String, String> {
    let mut root: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|err| err.to_string())?;
    let missing = || "the change is no longer in the file".to_string();
    match slot {
        Slot::Patched { patch, change } => {
            let change = root
                .get_mut("patches")
                .and_then(|p| p.get_mut(patch))
                .and_then(|p| p.get_mut("changes"))
                .and_then(|c| c.get_mut(change))
                .and_then(Value::as_object_mut)
                .ok_or_else(missing)?;
            let key = PATCHED_KEYS
                .iter()
                .find(|k| change.get(**k).is_some_and(|v| !v.is_null()))
                .unwrap_or(&PATCHED_KEYS[0]);
            change.insert((*key).to_string(), value);
        }
        Slot::Intent { target, intent } => {
            let intents = match root.get("targets").is_some() {
                true => root
                    .get_mut("targets")
                    .and_then(|t| t.get_mut(target))
                    .and_then(|t| t.get_mut("intents")),
                false => root.get_mut("intents"),
            };
            intents
                .and_then(|i| i.get_mut(intent))
                .and_then(Value::as_object_mut)
                .ok_or_else(missing)?
                .insert("new".into(), value);
        }
    }
    Ok(pretty(&root))
}

/// Updates the relative offset of a format-2 change in a JSON patch document.
pub fn rebase_offset(
    text: &str,
    patch: usize,
    change: usize,
    new_offset: u64,
) -> Result<String, String> {
    let mut root: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|err| err.to_string())?;
    let change_obj = root
        .get_mut("patches")
        .and_then(|p| p.get_mut(patch))
        .and_then(|p| p.get_mut("changes"))
        .and_then(|c| c.get_mut(change))
        .and_then(Value::as_object_mut)
        .ok_or_else(|| "the change is no longer in the file".to_string())?;
    if change_obj.contains_key("relative_offset") {
        change_obj.insert("relative_offset".into(), Value::Number(new_offset.into()));
    } else {
        change_obj.insert("rel_offset".into(), Value::Number(new_offset.into()));
    }
    Ok(pretty(&root))
}
