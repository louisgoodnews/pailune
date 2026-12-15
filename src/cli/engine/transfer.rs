//! Exports and imports engine data for the command line.

use super::super::ops::Report;
use crate::error::Result;
use crate::modlist;
use crate::ui::PailuneApp;

/// Writes the mod list to `path`.
pub(super) fn export(app: &PailuneApp, path: &std::path::Path) -> Result<Report> {
    let list = modlist::capture(
        &app.registry,
        &app.nexus.collections,
        &app.config.nexus.domain,
        crate::db::now(),
    );
    modlist::write(path, &list)?;
    Ok(Report::text(format!(
        "Exported {} mod(s) to {}",
        list.mods.len(),
        path.display()
    )))
}

/// Applies a mod list; missing mods are reported in the data.
pub(super) fn import(app: &mut PailuneApp, path: &std::path::Path) -> Result<Report> {
    let list = modlist::read(path, &app.config.nexus.domain)?;
    let line = app.apply_list(list)?;
    let missing: Vec<serde_json::Value> = app
        .mods
        .list_import
        .iter()
        .flat_map(|i| i.missing.iter())
        .map(|m| serde_json::json!({"name": m.name, "source": m.source, "nexus": m.nexus.as_ref().map(|n| serde_json::json!({"mod_id": n.mod_id, "file_id": n.file_id}))}))
        .collect();
    Ok(Report {
        text: line.text,
        data: serde_json::json!({ "missing": missing }),
    })
}
