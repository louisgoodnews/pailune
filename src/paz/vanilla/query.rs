//! Storage flags and lookups on a loaded vanilla table.

use super::load::extension;
use super::types::Vanilla;
use crate::paz::pamt;
use std::collections::BTreeSet;

/// Default for files the game has no counterpart for: LZ4, unencrypted.
const FALLBACK_FLAGS: u16 = 0x0002;

impl Vanilla {
    /// Storage flags for a file: the shadowed vanilla entry's, else the
    /// usual flags of its extension, else plain LZ4.
    pub fn flags_for(&self, vpath: &str) -> u16 {
        self.flags
            .get(vpath)
            .or_else(|| self.located.get(vpath).map(|(_, record)| &record.flags))
            .or_else(|| self.by_extension.get(&extension(vpath)))
            .copied()
            .unwrap_or(FALLBACK_FLAGS)
    }

    /// Whether the game ships a file at this path (i.e. it is replaced).
    pub fn replaces(&self, vpath: &str) -> bool {
        self.flags.contains_key(vpath)
    }

    /// Group and record of a wanted vanilla file.
    pub fn locate(&self, vpath: &str) -> Option<&(String, pamt::FileRecord)> {
        self.located.get(vpath)
    }

    /// Located virtual paths whose file name is `name`.
    pub fn with_name(&self, name: &str) -> Vec<&String> {
        let mut paths: Vec<&String> = self
            .located
            .keys()
            .filter(|p| p.rsplit('/').next() == Some(name))
            .collect();
        paths.sort();
        paths
    }

    /// Names already used by the game, which overlays must never take.
    pub fn group_names(&self) -> BTreeSet<String> {
        self.papgt.groups.iter().map(|g| g.name.clone()).collect()
    }
}
