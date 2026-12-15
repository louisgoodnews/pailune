//! Merges a scan into the registry and syncs the registry with the staging folder.

use super::super::model::{ModEntry, Registry, Scan};
use super::discovered;
#[cfg(test)]
use super::scan;
#[cfg(test)]
use crate::error::Result;
#[cfg(test)]
use std::path::Path;

/// Reconciles `registry` with a staging [`Scan`] (pure).
///
/// Known mods keep their order, flags and metadata; vanished mods are
/// dropped; newly found folders are appended disabled.
pub fn merge(registry: &Registry, scan: &Scan, now: i64) -> Registry {
    let refresh = |m: ModEntry| {
        scan.get(&m.name).map(|s| ModEntry {
            kind: s.kind,
            file_count: s.file_count,
            paz_files: s.paz_files,
            ..m
        })
    };
    let known = registry.mods.iter().cloned().filter_map(refresh);
    let fresh = scan
        .iter()
        .filter(|(n, _)| registry.mods.iter().all(|m| &m.name != *n))
        .map(|(n, s)| ModEntry {
            kind: s.kind,
            file_count: s.file_count,
            paz_files: s.paz_files,
            ..discovered(n, now)
        });
    Registry {
        mods: known.chain(fresh).collect(),
    }
}

/// [`scan`] followed by [`merge`] (tests; production code scans before
/// opening the write transaction).
#[cfg(test)]
pub fn sync(registry: &Registry, staging: &Path, now: i64) -> Result<Registry> {
    Ok(merge(registry, &scan(staging)?, now))
}
