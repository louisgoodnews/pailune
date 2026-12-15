//! Converts mod kinds to and from their stored text, and rows to entries.

use crate::error::Result;
use crate::mod_engine::model::{ModEntry, ModKind, NexusRef};
use rusqlite::Row;

/// Name of a mod kind in the database.
pub(crate) fn kind_to_str(kind: ModKind) -> &'static str {
    match kind {
        ModKind::Json => "json",
        ModKind::Raw => "raw",
        ModKind::Asi => "asi",
        ModKind::Overlay => "overlay",
        ModKind::Mixed => "mixed",
        ModKind::Empty => "empty",
    }
}

/// Mod kind from its database name (unknown names read as empty).
fn kind_from_str(text: &str) -> ModKind {
    match text {
        "json" => ModKind::Json,
        "raw" => ModKind::Raw,
        "asi" => ModKind::Asi,
        "overlay" => ModKind::Overlay,
        "mixed" => ModKind::Mixed,
        _ => ModKind::Empty,
    }
}

/// Builds a mod entry from a `mods` row.
pub(super) fn entry_from_row(row: &Row) -> rusqlite::Result<ModEntry> {
    let nexus_mod: Option<i64> = row.get("nexus_mod_id")?;
    let nexus_file: Option<i64> = row.get("nexus_file_id")?;
    let nexus_version: Option<String> = row.get("nexus_version")?;
    Ok(ModEntry {
        name: row.get("name")?,
        kind: kind_from_str(&row.get::<_, String>("kind")?),
        enabled: row.get("enabled")?,
        file_count: row.get::<_, i64>("file_count")? as usize,
        paz_files: row.get::<_, i64>("paz_files")? as usize,
        variant: row.get("variant")?,
        installed_at: row.get("installed_at")?,
        source: row.get("source")?,
        nexus: nexus_mod.zip(nexus_file).map(|(m, f)| NexusRef {
            mod_id: m as u64,
            file_id: f as u64,
            version: nexus_version.unwrap_or_default(),
        }),
    })
}
