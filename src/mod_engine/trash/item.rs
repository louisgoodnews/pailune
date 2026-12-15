//! A trashed mod item: its record and how its metadata is read.

use super::super::model::{ModEntry, NexusRef};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

/// A deleted mod waiting in the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashItem {
    /// Folder name inside the trash (`<unix time>-<mod name>`).
    pub id: String,
    pub name: String,
    pub deleted_at: i64,
    pub source: String,
    pub nexus: Option<NexusRef>,
    pub variant: Option<String>,
}

/// Metadata stored with a deleted mod (`entry.json`): name, time, origin, variant.
pub(super) fn metadata(entry: &ModEntry, deleted_at: i64) -> Value {
    json!({
        "name": entry.name,
        "deleted_at": deleted_at,
        "source": entry.source,
        "variant": entry.variant,
        "nexus": entry.nexus.as_ref().map(|n| json!({"mod_id": n.mod_id, "file_id": n.file_id, "version": n.version})),
    })
}

/// Reads one trash entry, if it is complete.
pub(super) fn read_item(dir: &Path) -> Option<TrashItem> {
    let meta: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("entry.json")).ok()?).ok()?;
    let text = |k: &str| meta.get(k).and_then(Value::as_str).map(str::to_string);
    let nexus = meta.get("nexus").filter(|n| !n.is_null()).and_then(|n| {
        Some(NexusRef {
            mod_id: n.get("mod_id")?.as_u64()?,
            file_id: n.get("file_id")?.as_u64()?,
            version: n
                .get("version")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        })
    });
    Some(TrashItem {
        id: dir.file_name()?.to_string_lossy().into_owned(),
        name: text("name")?,
        deleted_at: meta.get("deleted_at").and_then(Value::as_i64).unwrap_or(0),
        source: text("source").unwrap_or_default(),
        nexus,
        variant: text("variant"),
    })
}
