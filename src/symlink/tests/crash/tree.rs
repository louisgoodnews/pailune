//! Filesystem helpers for the crash tests: a tree snapshot and a copy linker.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

/// Every entry below `root` with its content (or link target).
pub(super) fn snapshot(root: &Path) -> BTreeMap<String, String> {
    WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| {
            let rel = e.path().strip_prefix(root).unwrap().display().to_string();
            let what = match (e.path_is_symlink(), e.file_type().is_file()) {
                (true, _) => format!("link:{}", fs::read_link(e.path()).unwrap().display()),
                (false, true) => fs::read_to_string(e.path()).unwrap_or_default(),
                (false, false) => "dir".into(),
            };
            (rel, what)
        })
        .collect()
}

/// Places a copy instead of a symlink (the Windows fallback, D-11).
pub(super) fn copy(source: &Path, target: &Path) -> std::io::Result<crate::platform::LinkKind> {
    fs::copy(source, target).map(|_| crate::platform::LinkKind::Copy)
}
