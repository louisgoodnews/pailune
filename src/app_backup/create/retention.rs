//! Lists backups and prunes old automatic ones, and says when one is due.

use super::super::{AUTO_LABEL, BackupInfo};
use super::read_info;
use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// Backups in `dir`, newest first.
pub fn list(dir: &Path) -> Vec<BackupInfo> {
    let mut found: Vec<BackupInfo> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "zip"))
                .filter_map(|p| read_info(&p))
                .collect()
        })
        .unwrap_or_default();
    found.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.path.cmp(&a.path)));
    found
}

/// Deletes all but the newest `keep` automatic backups.
pub fn prune_auto(dir: &Path, keep: usize) -> Result<usize> {
    let old: Vec<PathBuf> = list(dir)
        .into_iter()
        .filter(|b| b.label == AUTO_LABEL)
        .skip(keep)
        .map(|b| b.path)
        .collect();
    old.iter().try_for_each(|p| fs::remove_file(p).at(p))?;
    Ok(old.len())
}

/// Whether an automatic backup is due (none in the last 24 hours).
pub fn auto_due(dir: &Path, now: i64) -> bool {
    list(dir)
        .iter()
        .filter(|b| b.label == AUTO_LABEL)
        .all(|b| now - b.created_at > 24 * 3600)
}
