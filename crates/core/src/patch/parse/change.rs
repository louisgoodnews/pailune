//! Parses a change of a patch: its fields, its text and the change itself.

use super::super::{Anchor, Change, Edit};
use super::hex_bytes;
use super::invalid;
use super::offset;
use crate::error::Result;
use serde_json::Value;

/// First present key among `names`.
pub(super) fn field<'a>(obj: &'a Value, names: &[&str]) -> Option<&'a Value> {
    names
        .iter()
        .find_map(|n| obj.get(n))
        .filter(|v| !v.is_null())
}

/// String value of the first present key among `names`.
pub(super) fn text(obj: &Value, names: &[&str]) -> Option<String> {
    field(obj, names)
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Parses one entry of a patch's `changes` list.
pub(super) fn change(raw: &Value) -> Result<Change> {
    let label = text(raw, &["label", "name", "description"]).unwrap_or_default();
    let anchor = match (
        text(raw, &["entry"]),
        field(raw, &["rel_offset", "relative_offset"]),
    ) {
        (Some(name), Some(rel)) => Anchor::Entry {
            name,
            rel_offset: offset(rel)?,
        },
        _ => Anchor::Offset(offset(
            field(raw, &["offset"])
                .ok_or_else(|| invalid(format!("change without offset: {label}")))?,
        )?),
    };
    let kind = text(raw, &["type", "op"])
        .unwrap_or_else(|| "replace".into())
        .to_lowercase();
    let bytes = |names: &[&str]| text(raw, names).map(|t| hex_bytes(&t)).transpose();
    let edit = match kind.as_str() {
        "insert" => Edit::Insert {
            bytes: bytes(&["bytes", "patched", "new"])?
                .ok_or_else(|| invalid(format!("insert without bytes: {label}")))?,
        },
        "replace" | "patch" | "write" => Edit::Replace {
            original: bytes(&["original", "old"])?,
            patched: bytes(&["patched", "new", "bytes"])?
                .ok_or_else(|| invalid(format!("change without patched bytes: {label}")))?,
        },
        other => return Err(invalid(format!("unsupported change type {other:?}"))),
    };
    Ok(Change {
        anchor,
        edit,
        label,
    })
}
