//! Moves mods to the trash, and lists, restores, purges and prunes them.

use super::super::model::ModEntry;
use super::TrashItem;
use super::metadata;
use super::read_item;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::Path;

/// Moves a staged mod into the trash (a rename: fast and atomic).
pub fn move_to_trash(
    staging: &Path,
    trash: &Path,
    entry: &ModEntry,
    now: i64,
) -> Result<TrashItem> {
    let id = format!("{now}-{}", entry.name);
    let dir = trash.join(&id);
    fs::create_dir_all(&dir).at(&dir)?;
    let from = staging.join(&entry.name);
    fs::rename(&from, dir.join("mod")).at(&from)?;
    fs::write(dir.join("entry.json"), metadata(entry, now).to_string()).at(&dir)?;
    read_item(&dir).ok_or_else(|| PailuneError::Invalid("trash entry unreadable".into()))
}

/// Trash entries, newest first.
pub fn list(trash: &Path) -> Vec<TrashItem> {
    let mut items: Vec<TrashItem> = fs::read_dir(trash)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter_map(|e| read_item(&e.path()))
                .collect()
        })
        .unwrap_or_default();
    items.sort_by(|a, b| b.deleted_at.cmp(&a.deleted_at).then(b.id.cmp(&a.id)));
    items
}

/// Moves a trashed mod back into staging, under a free name. Returns the
/// staged name and the item's metadata.
pub fn restore(trash: &Path, staging: &Path, id: &str) -> Result<(String, TrashItem)> {
    let dir = trash.join(id);
    let item = read_item(&dir)
        .ok_or_else(|| PailuneError::Invalid(format!("nothing to restore for {id}")))?;
    let name = (1..)
        .map(|i| match i {
            1 => item.name.clone(),
            i => format!("{} ({i})", item.name),
        })
        .find(|n| !staging.join(n).exists())
        .unwrap_or_default();
    fs::rename(dir.join("mod"), staging.join(&name)).at(&dir)?;
    fs::remove_dir_all(&dir).at(&dir)?;
    Ok((name, item))
}

/// Deletes a trash entry for good.
pub fn purge(trash: &Path, id: &str) -> Result<()> {
    let dir = trash.join(id);
    fs::remove_dir_all(&dir).at(&dir)
}

/// Keeps the newest `keep` entries.
pub fn prune(trash: &Path, keep: usize) -> Result<usize> {
    let old: Vec<TrashItem> = list(trash).into_iter().skip(keep).collect();
    old.iter().try_for_each(|item| purge(trash, &item.id))?;
    Ok(old.len())
}
