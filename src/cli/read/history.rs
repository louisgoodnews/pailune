//! Read-only history views: the event log and the list of backups.

use super::super::ops::Report;
use super::list;
use crate::config::paths::DataPaths;
use crate::db;
use crate::error::Result;
use serde_json::{Value, json};

/// The recent events, optionally for one mod, as a report.
pub(super) fn log(
    conn: &rusqlite::Connection,
    mod_name: Option<&str>,
    limit: usize,
) -> Result<Report> {
    let events = db::events::recent(conn, limit, mod_name)?;
    let text = events
        .iter()
        .map(|e| {
            format!(
                "{} {:<8} {:<8} {} {}",
                crate::logging::timestamp(e.ts),
                e.severity.as_str(),
                e.kind.as_str(),
                e.mod_name.as_deref().unwrap_or("-"),
                e.message
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let data = events
        .iter()
        .map(|e| json!({"ts": e.ts, "severity": e.severity.as_str(), "kind": e.kind.as_str(), "mod": e.mod_name, "message": e.message}))
        .collect();
    Ok(Report {
        text,
        data: Value::Array(data),
    })
}

/// Lists the app and save backups as a report.
pub(super) fn backups(paths: &DataPaths) -> Report {
    let own = crate::app_backup::create::list(&paths.backups);
    let saves = crate::save_backup::list(&paths.save_backups);
    let lines = own
        .iter()
        .map(|b| {
            format!(
                "{} pailune {} {} {}",
                crate::logging::timestamp(b.created_at),
                b.kind.as_str(),
                b.label,
                b.path.display()
            )
        })
        .chain(saves.iter().map(|b| {
            format!(
                "{} saves {} {}",
                crate::logging::timestamp(b.created_at),
                b.label,
                b.path.display()
            )
        }));
    Report {
        text: lines.collect::<Vec<_>>().join("\n"),
        data: json!({
            "pailune": own.iter().map(|b| json!({"path": b.path, "created_at": b.created_at, "kind": b.kind.as_str(), "label": b.label, "mods": b.mods})).collect::<Vec<_>>(),
            "saves": saves.iter().map(|b| json!({"path": b.path, "created_at": b.created_at, "label": b.label, "files": b.files})).collect::<Vec<_>>(),
        }),
    }
}
