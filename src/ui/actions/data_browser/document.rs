//! The JSON document of a staged mod, and the target lists inside it.

use crate::error::{PailuneError, Result};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Finds the mod's JSON file, or names a new one, and returns the path with its document.
pub(super) fn load_mod_document(mod_dir: &Path, clean: &str) -> Result<(PathBuf, Value)> {
    let file_path =
        first_json(mod_dir).unwrap_or_else(|| mod_dir.join(format!("{clean}.field.json")));
    let doc = match file_path.exists() {
        true => read_document(&file_path)?,
        false => json!({
            "format": 3,
            "modinfo": {
                "title": clean,
                "version": "1.0",
                "description": ""
            },
            "targets": []
        }),
    };
    Ok((file_path, doc))
}

/// The first JSON file in a mod folder, if there is one.
fn first_json(mod_dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(mod_dir).ok()?;
    entries
        .flatten()
        .map(|entry| entry.path())
        .find(|p| p.extension().is_some_and(|ext| ext == "json"))
}

/// Reads and parses an existing mod file.
fn read_document(file_path: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(file_path)
        .map_err(|e| PailuneError::Invalid(format!("Could not read mod file: {e}")))?;
    serde_json::from_str(&text)
        .map_err(|e| PailuneError::Invalid(format!("Invalid JSON in mod file: {e}")))
}

/// The `intents` list of the format-3 target for `game_file`, added when it is missing.
pub(super) fn intents_of<'a>(doc: &'a mut Value, game_file: &str) -> Result<&'a mut Vec<Value>> {
    if doc.get("targets").is_none() {
        doc["targets"] = json!([]);
    }
    let targets = doc["targets"]
        .as_array_mut()
        .ok_or_else(|| PailuneError::Invalid("targets is not an array".into()))?;
    let target_idx = match targets.iter().position(|t| {
        t.get("file")
            .or_else(|| t.get("target"))
            .and_then(|f| f.as_str())
            == Some(game_file)
    }) {
        Some(idx) => idx,
        None => {
            targets.push(json!({ "file": game_file, "intents": [] }));
            targets.len() - 1
        }
    };
    targets[target_idx]["intents"]
        .as_array_mut()
        .ok_or_else(|| PailuneError::Invalid("intents is not an array".into()))
}

/// The `entry` value of a change: the record's name, or null when the record has none.
pub(super) fn entry_value(record_name: &str) -> Value {
    match record_name.is_empty() {
        true => Value::Null,
        false => json!(record_name),
    }
}
