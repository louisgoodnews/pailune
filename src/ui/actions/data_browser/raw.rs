//! Raw byte changes in a mod: a replace intent for format 3, or a patch for format 2.

use super::document::{entry_value, intents_of};
use crate::error::{PailuneError, Result};
use serde_json::{Value, json};

/// Records a raw byte change in the mod's document, in the format the document already uses.
pub(super) fn raw_change(
    doc: &mut Value,
    game_file: &str,
    record_key: u64,
    record_name: &str,
    rel_offset: usize,
    original_hex: &str,
    new_value: &str,
) -> Result<()> {
    let clean_hex: String = new_value.chars().filter(|c| !c.is_whitespace()).collect();
    if crate::tables::format3::is_format3(doc) {
        return format3_replace(
            doc,
            game_file,
            record_key,
            record_name,
            original_hex,
            clean_hex,
        );
    }
    format2_patch(
        doc,
        game_file,
        record_name,
        rel_offset,
        original_hex,
        clean_hex,
    )
}

/// Adds a replace intent for a raw change to a format-3 mod.
fn format3_replace(
    doc: &mut Value,
    game_file: &str,
    record_key: u64,
    record_name: &str,
    original_hex: &str,
    clean_hex: String,
) -> Result<()> {
    let intents = intents_of(doc, game_file)?;
    intents.push(json!({
        "entry": entry_value(record_name),
        "key": record_key,
        "op": "replace",
        "old": original_hex,
        "new": clean_hex
    }));
    Ok(())
}

/// Adds a patch change for a raw change to a format-2 mod.
fn format2_patch(
    doc: &mut Value,
    game_file: &str,
    record_name: &str,
    rel_offset: usize,
    original_hex: &str,
    clean_hex: String,
) -> Result<()> {
    if doc.get("patches").is_none() {
        doc["patches"] = json!([]);
    }
    let patches = doc["patches"]
        .as_array_mut()
        .ok_or_else(|| PailuneError::Invalid("patches is not an array".into()))?;
    let patch_idx = match patches.iter().position(|p| {
        p.get("game_file")
            .or_else(|| p.get("file"))
            .and_then(|f| f.as_str())
            == Some(game_file)
    }) {
        Some(idx) => idx,
        None => {
            patches.push(json!({ "game_file": game_file, "changes": [] }));
            patches.len() - 1
        }
    };
    let changes = patches[patch_idx]["changes"]
        .as_array_mut()
        .ok_or_else(|| PailuneError::Invalid("changes is not an array".into()))?;
    let orig_val = match original_hex.is_empty() {
        true => Value::Null,
        false => json!(original_hex),
    };
    changes.push(json!({
        "entry": record_name,
        "rel_offset": rel_offset,
        "original": orig_val,
        "patched": clean_hex
    }));
    Ok(())
}
