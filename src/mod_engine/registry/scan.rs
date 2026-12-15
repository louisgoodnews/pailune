//! Scans the staging folder for mods and discovers the ones not yet registered.

use super::super::classify::classify;
use super::super::model::{ModEntry, ModKind, Scan, Scanned};
use super::super::plan::{Placement, deployable_files};
use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::Path;

/// Classifies one staged mod. Unreadable folders count as empty (with a
/// warning in the log) instead of failing the whole scan.
fn scan_one(staging: &Path, name: &str) -> Scanned {
    match deployable_files(&staging.join(name), None) {
        Ok(files) => {
            let paz_files = files
                .iter()
                .filter(|f| matches!(f.place, Placement::NeedsPaz(_)))
                .count();
            Scanned {
                kind: classify(files.iter().map(|f| f.place)),
                file_count: files.len() - paz_files,
                paz_files,
            }
        }
        Err(err) => {
            tracing::warn!(mod_name = name, %err, "could not scan staged mod");
            Scanned {
                kind: ModKind::Empty,
                file_count: 0,
                paz_files: 0,
            }
        }
    }
}

/// Classifies every staged mod. Runs outside any database transaction.
pub fn scan(staging: &Path) -> Result<Scan> {
    Ok(staged_names(staging)?
        .into_iter()
        .map(|n| {
            let scanned = scan_one(staging, &n);
            (n, scanned)
        })
        .collect())
}

/// A disabled entry for a mod found in staging without a database row.
pub(crate) fn discovered(name: &str, now: i64) -> ModEntry {
    ModEntry {
        name: name.to_string(),
        kind: ModKind::Empty,
        enabled: false,
        file_count: 0,
        paz_files: 0,
        installed_at: now,
        source: String::new(),
        nexus: None,
        variant: None,
    }
}

/// Lists the mod directory names currently in the staging folder.
fn staged_names(staging: &Path) -> Result<Vec<String>> {
    let mut names = fs::read_dir(staging)
        .at(staging)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect::<Vec<_>>();
    names.sort();
    Ok(names)
}
