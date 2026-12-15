//! Walks the game directory for entries that no link record accounts for.

use super::Finding;
use super::rules::{Entry, stray_entry};
use crate::symlink::Manifest;
use std::collections::HashSet;
use std::path::Path;
use walkdir::{DirEntry, WalkDir};

/// How far below the game directory the walk goes. Links go into `bin64/` and
/// into archive folders, both shallow, so this bounds the cost of a scan.
const MAX_DEPTH: usize = 6;

/// Findings for every entry under `game_dir` (except `meta_dir`) that no
/// record accounts for.
///
/// Entries that cannot be read are skipped on purpose: the check reports what
/// it could see and must not fail the whole report over one unreadable folder.
pub fn stray_findings(game_dir: &Path, meta_dir: &Path, manifest: &Manifest) -> Vec<Finding> {
    let recorded: HashSet<&Path> = manifest.links.iter().map(|r| r.target.as_path()).collect();
    let referenced: HashSet<&Path> = manifest
        .links
        .iter()
        .filter_map(|r| r.backup.as_deref())
        .collect();
    WalkDir::new(game_dir)
        .max_depth(MAX_DEPTH)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| entry.path() != meta_dir)
        .filter_map(Result::ok)
        .filter_map(|entry| stray_entry(&entry_of(&entry), &recorded, &referenced))
        .collect()
}

/// What the rules need to know about a walked entry.
fn entry_of(entry: &DirEntry) -> Entry {
    let kind = entry.file_type();
    let symlink = kind.is_symlink();
    Entry {
        path: entry.path().to_path_buf(),
        symlink,
        file: kind.is_file(),
        resolves: symlink && entry.path().exists(),
    }
}
