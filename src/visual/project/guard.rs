//! Refuses project folders that would sit inside the staging folder.

use crate::error::{PailuneError, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Fails when `project_dir` is the staging folder or lies inside it.
///
/// Both paths are resolved first, so symlinks and `..` segments cannot hide
/// an overlap. A path that does not exist yet is compared as written.
pub fn ensure_outside_staging(project_dir: &Path, staging_root: &Path) -> Result<()> {
    let project = resolve(project_dir);
    let staging = resolve(staging_root);
    if project.starts_with(&staging) {
        return Err(PailuneError::Invalid(format!(
            "project folder {} must not be inside the staging folder {}",
            project_dir.display(),
            staging_root.display()
        )));
    }
    Ok(())
}

/// Returns the canonical form of `path` when it exists, otherwise `path` as given.
fn resolve(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
