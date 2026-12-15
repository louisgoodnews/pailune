//! Expands folder installs into files and maps each one to its destination path.

use super::super::FileInstall;
use crate::mod_engine::plan::resolve_case;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// A FOMOD path (`\\` or `/`, any case) as a plain relative path; `None`
/// for anything that could leave its folder (`..`, drive or root prefixes).
fn rel_path(text: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = text
        .split(['\\', '/'])
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    let unsafe_part = |p: &&str| *p == ".." || p.contains(':');
    match parts.iter().any(unsafe_part) {
        true => None,
        false => Some(parts.into_iter().collect()),
    }
}

/// Whether `path` lies inside `root` once symlinks are resolved.
fn inside(root: &Path, path: &Path) -> bool {
    match (root.canonicalize(), path.canonicalize()) {
        (Ok(root), Ok(path)) => path.starts_with(root),
        _ => false,
    }
}

/// Files of one install: `(source, destination)`. Installs whose paths
/// would leave the mod or the game folder are dropped.
pub(super) fn expand(mod_root: &Path, install: &FileInstall) -> Vec<(PathBuf, PathBuf)> {
    let (Some(source_rel), Some(dest)) =
        (rel_path(&install.source), rel_path(&install.destination))
    else {
        tracing::warn!(source = %install.source, destination = %install.destination, "FOMOD path leaves its folder; ignored");
        return Vec::new();
    };
    let source = resolve_case(mod_root, &source_rel);
    if !inside(mod_root, &source) {
        return Vec::new();
    }
    match install.folder {
        false => {
            let dest = match dest.as_os_str().is_empty() {
                true => source_rel,
                false => dest,
            };
            source
                .is_file()
                .then_some((source, dest))
                .into_iter()
                .collect()
        }
        true => WalkDir::new(&source)
            .sort_by_file_name()
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| {
                let inner = e
                    .path()
                    .strip_prefix(&source)
                    .unwrap_or(e.path())
                    .to_path_buf();
                (e.into_path(), dest.join(inner))
            })
            .collect(),
    }
}
