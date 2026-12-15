//! Pure rules that turn facts about the installation into findings. The
//! filesystem is read elsewhere, so these rules are tested without it.

use super::Finding;
use crate::backup::MetaBackup;
use crate::paz::papgt::Papgt;
use crate::symlink::{BAK_SUFFIX, LinkRecord};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// What the scan knows about one entry of the game directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Location of the entry.
    pub path: PathBuf,
    /// The entry is a symbolic link (not followed).
    pub symlink: bool,
    /// The entry is a regular file (not followed).
    pub file: bool,
    /// For a symbolic link: its target exists.
    pub resolves: bool,
}

/// Recorded links whose staged source is gone. `source_exists` is passed in
/// so the rule itself does no I/O.
pub fn orphan_links(links: &[LinkRecord], source_exists: impl Fn(&Path) -> bool) -> Vec<Finding> {
    links
        .iter()
        .filter(|record| !source_exists(&record.source))
        .map(|record| Finding::OrphanLink {
            target: record.target.clone(),
            source: record.source.clone(),
        })
        .collect()
}

/// The finding for a game-directory entry that no record accounts for, if any.
///
/// `recorded` holds the link targets of the manifest and `referenced` the
/// `.bak` paths it names. A recorded entry is never stray: its own finding
/// comes from [`orphan_links`].
pub fn stray_entry(
    entry: &Entry,
    recorded: &HashSet<&Path>,
    referenced: &HashSet<&Path>,
) -> Option<Finding> {
    if recorded.contains(entry.path.as_path()) {
        return None;
    }
    if entry.symlink {
        return (!entry.resolves).then(|| Finding::DanglingLink {
            target: entry.path.clone(),
        });
    }
    let is_bak = entry
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(BAK_SUFFIX));
    (entry.file && is_bak && !referenced.contains(entry.path.as_path())).then(|| {
        Finding::StaleBak {
            path: entry.path.clone(),
            reason: "no link record refers to it".into(),
        }
    })
}

/// Problems of `table` against the index checksums on disk. `disk_crc` gives
/// the checksum of a group's `0.pamt`, or `None` when the file is missing or unreadable.
pub fn papgt_problems(table: &Papgt, disk_crc: impl Fn(&str) -> Option<u32>) -> Vec<String> {
    table
        .groups
        .iter()
        .filter_map(|group| match disk_crc(&group.name) {
            Some(crc) if crc == group.pamt_crc => None,
            Some(_) => Some(format!("group {} index differs from 0.papgt", group.name)),
            None if group.is_optional => None,
            None => Some(format!("group {} has no readable 0.pamt", group.name)),
        })
        .collect()
}

/// A stale-snapshot finding when the metadata snapshot predates the installed game.
pub fn snapshot_finding(state: MetaBackup, bak: &Path) -> Option<Finding> {
    (state == MetaBackup::Outdated).then(|| Finding::StaleBak {
        path: bak.to_path_buf(),
        reason: "the game was updated after this snapshot was taken".into(),
    })
}
