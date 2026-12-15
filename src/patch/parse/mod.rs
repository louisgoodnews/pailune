//! Reading byte-patch JSON, tolerating the dialects of the community tools.

mod change;
mod value;

use change::change;
use change::text;
pub use value::hex_bytes;
use value::invalid;
pub use value::offset;

#[cfg(test)]
use super::{Anchor, Edit};
use super::{FilePatch, JsonMod};
use crate::error::Result;
use serde_json::Value;

/// Parses a JSON mod file: byte patches (format 2), or field-name intents
/// (format 3), which are resolved against the table when applied.
pub fn parse(text_in: &str) -> Result<JsonMod> {
    let root: Value = serde_json::from_str(text_in.trim_start_matches('\u{feff}'))?;
    let format = root.get("format").and_then(Value::as_u64);
    let _ = format;
    if crate::tables::format3::is_format3(&root) {
        let info = root.get("modinfo").unwrap_or(&root);
        return Ok(JsonMod {
            title: text(info, &["title", "name"]).unwrap_or_default(),
            allow_partial: true,
            patches: crate::tables::format3::parse(&root)?
                .into_iter()
                .map(|t| FilePatch {
                    game_file: t.target,
                    signature: None,
                    changes: Vec::new(),
                    fields: t.intents,
                })
                .collect(),
        });
    }
    let info = root.get("modinfo").unwrap_or(&root);
    let title = text(info, &["title", "name"])
        .or_else(|| text(&root, &["name", "title"]))
        .unwrap_or_default();
    let allow_partial = info
        .get("allow_partial_apply")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let patches = root
        .get("patches")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("no \"patches\" list — not a byte-patch JSON mod".into()))?
        .iter()
        .map(|p| {
            Ok(FilePatch {
                game_file: text(p, &["game_file", "file"])
                    .ok_or_else(|| invalid("patch without game_file".into()))?,
                signature: text(p, &["signature"]).map(|s| hex_bytes(&s)).transpose()?,
                fields: Vec::new(),
                changes: p
                    .get("changes")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .map(change)
                    .collect::<Result<_>>()?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(JsonMod {
        title,
        allow_partial,
        patches,
    })
}

#[cfg(test)]
pub(crate) mod tests;
