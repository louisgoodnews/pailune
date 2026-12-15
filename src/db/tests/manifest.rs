//! Test helper: replaces the stored deployment manifest.

use crate::error::Result;
use crate::symlink::Manifest;
use rusqlite::{Connection, params};
use std::path::PathBuf;

/// Replaces the stored manifest (tests; jobs use [`DbJournal`]).
pub(crate) fn save(conn: &mut Connection, manifest: &Manifest) -> Result<()> {
    let lossy = |p: &PathBuf| p.to_string_lossy().into_owned();
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM links", [])?;
    tx.execute("DELETE FROM created_dirs", [])?;
    manifest.links.iter().try_for_each(|r| {
        tx.execute(
            "INSERT INTO links (target, source, backup, stamp_size, stamp_mtime)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                lossy(&r.target),
                lossy(&r.source),
                r.backup.as_ref().map(lossy),
                r.stamp.map(|s| s.size as i64),
                r.stamp.map(|s| s.modified_ns)
            ],
        )
        .map(|_| ())
    })?;
    manifest.created_dirs.iter().try_for_each(|dir| {
        tx.execute("INSERT INTO created_dirs (path) VALUES (?1)", [lossy(dir)])
            .map(|_| ())
    })?;
    tx.commit()?;
    Ok(())
}
