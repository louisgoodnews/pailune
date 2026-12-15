//! Tests for the `doctor` module: pure rules, the scan, repairs and the report text.

mod describe;
mod repair;
mod repair_confirm;
mod repair_papgt;
mod rules;
mod rules_papgt;
mod scan;

use crate::paz::papgt::{self, GroupEntry, Papgt};
use crate::paz::write::{self, Packed};
use crate::steam::SteamInfo;
use crate::symlink::{LinkRecord, Manifest};
use std::fs;
use std::path::{Path, PathBuf};

/// A fake game installation in a temporary directory, removed on drop.
pub(super) struct Install {
    pub(super) _dir: tempfile::TempDir,
    pub(super) info: SteamInfo,
}

/// A game directory with an empty `meta/` folder.
pub(super) fn install() -> Install {
    let dir = tempfile::tempdir().expect("temporary directory");
    let game_dir = dir.path().join("game");
    let meta_dir = game_dir.join("meta");
    fs::create_dir_all(&meta_dir).expect("meta directory");
    let info = SteamInfo {
        app_id: 0,
        bin64_dir: game_dir.join("bin64"),
        game_dir,
        meta_dir,
        prefix_dir: None,
    };
    Install { _dir: dir, info }
}

/// Writes a valid archive group `name` (`0.paz` and `0.pamt`) and returns its index checksum.
pub(super) fn write_group(game_dir: &Path, name: &str) -> u32 {
    let file = Packed {
        vpath: "data/file.txt".into(),
        stored: b"hello".to_vec(),
        orig_size: 5,
        flags: 0,
    };
    let group = write::build(vec![file]);
    let dir = game_dir.join(name);
    fs::create_dir_all(&dir).expect("group directory");
    fs::write(dir.join("0.paz"), &group.paz).expect("0.paz");
    fs::write(dir.join("0.pamt"), &group.pamt).expect("0.pamt");
    group.pamt_crc
}

/// The bytes of a `0.papgt` registering `groups` as (name, checksum) pairs.
pub(super) fn papgt_bytes(groups: &[(&str, u32)]) -> Vec<u8> {
    let table = Papgt {
        format: Default::default(),
        unknown0: 0,
        unknown1: 0,
        groups: groups
            .iter()
            .map(|(name, crc)| GroupEntry {
                is_optional: false,
                lang_mask: 0,
                name: (*name).into(),
                pamt_crc: *crc,
            })
            .collect(),
    };
    papgt::serialize(&table).expect("serialise 0.papgt")
}

/// A link record with an optional `.bak` original.
pub(super) fn record(target: PathBuf, source: PathBuf, backup: Option<PathBuf>) -> LinkRecord {
    LinkRecord {
        target,
        source,
        backup,
        stamp: None,
    }
}

/// A manifest holding exactly `links`.
pub(super) fn manifest(links: Vec<LinkRecord>) -> Manifest {
    Manifest {
        links,
        created_dirs: Vec::new(),
    }
}
