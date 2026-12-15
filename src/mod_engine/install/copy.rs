//! Copies files and trees into place, and removes wrapper folders from them.

use super::super::plan::is_archive_dir;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Copies a single file into the staging folder.
pub(super) fn copy_file(source: &Path, dest_dir: &Path) -> Result<()> {
    let name = source
        .file_name()
        .ok_or_else(|| PailuneError::Invalid("source has no file name".into()))?;
    fs::copy(source, dest_dir.join(name)).at(source).map(|_| ())
}

/// Recursively copies a directory, following no symlinks.
pub(super) fn copy_tree(source: &Path, dest: &Path) -> Result<()> {
    WalkDir::new(source)
        .min_depth(1)
        .into_iter()
        .try_for_each(|entry| {
            let entry = entry?;
            let rel = entry.path().strip_prefix(source).unwrap_or(entry.path());
            let target = dest.join(rel);
            match entry.file_type() {
                t if t.is_dir() => fs::create_dir_all(&target).at(&target),
                t if t.is_file() => fs::copy(entry.path(), &target).at(&target).map(|_| ()),
                _ => Ok(()),
            }
        })
}

/// Returns the single child directory if `dir` contains nothing else.
fn sole_child_dir(dir: &Path) -> Result<Option<PathBuf>> {
    let children = fs::read_dir(dir)
        .at(dir)?
        .map(|e| e.map(|e| e.path()).at(dir))
        .collect::<Result<Vec<_>>>()?;
    Ok(match children.as_slice() {
        [only] if only.is_dir() => Some(only.clone()),
        _ => None,
    })
}

/// Whether a directory name is part of the game layout and must stay.
fn is_game_dir(path: &Path) -> bool {
    path.file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .is_some_and(|n| n == "bin64" || n == "meta" || is_archive_dir(&n))
}

/// Strips redundant wrapper folders (`MyMod/MyMod-1.2/...`) common in archives.
pub(super) fn hoist_wrapper_dirs(dest: &Path) -> Result<()> {
    match sole_child_dir(dest)? {
        Some(child) if !is_game_dir(&child) => {
            let tmp = dest.join(".pailune-hoist");
            fs::rename(&child, &tmp).at(&child)?;
            fs::read_dir(&tmp).at(&tmp)?.try_for_each(|entry| {
                let from = entry.at(&tmp)?.path();
                let to = dest.join(from.file_name().unwrap_or_default());
                fs::rename(&from, &to).at(&from)
            })?;
            fs::remove_dir(&tmp).at(&tmp)?;
            hoist_wrapper_dirs(dest)
        }
        _ => Ok(()),
    }
}
