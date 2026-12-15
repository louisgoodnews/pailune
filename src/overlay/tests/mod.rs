//! Test helpers and tests for the `overlay` module.

//! The archive overlay end to end: build, deploy, game-style lookup, revert.

use crate::paz::papgt;
use crate::paz::write::{self as group_write, Packed};
use crate::paz::{encode, extract, pamt};
use std::fs;
use std::path::Path;

/// Writes a pack group with the given (vpath, content, flags) files.
pub(crate) fn write_group(dir: &Path, files: &[(&str, &str, u16)]) -> u32 {
    let packed = files
        .iter()
        .map(|(vpath, data, flags)| Packed {
            vpath: vpath.to_string(),
            stored: encode::encode(vpath, data.as_bytes(), *flags).unwrap(),
            orig_size: data.len() as u32,
            flags: *flags,
        })
        .collect();
    let group = group_write::build(packed);
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("0.paz"), &group.paz).unwrap();
    fs::write(dir.join("0.pamt"), &group.pamt).unwrap();
    group.pamt_crc
}

/// Looks a file up the way the game does: first registered group wins.
pub(crate) fn game_lookup_bytes(game: &Path, vpath: &str) -> Option<Vec<u8>> {
    let table = papgt::parse(&fs::read(game.join("meta/0.papgt")).ok()?).ok()?;
    table.groups.iter().find_map(|g| {
        let dir = game.join(&g.name);
        let index = pamt::parse(&g.name, &fs::read(dir.join("0.pamt")).ok()?).ok()?;
        let record = index.files.get(vpath)?;
        extract::extract(&dir, vpath, record).ok()
    })
}

/// [`game_lookup_bytes`] as text.
pub(crate) fn game_lookup(game: &Path, vpath: &str) -> Option<String> {
    game_lookup_bytes(game, vpath).map(|d| String::from_utf8_lossy(&d).into_owned())
}

mod revert;
mod sources;
mod texture;
mod vanilla;

mod machine;
