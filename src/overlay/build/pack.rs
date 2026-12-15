//! Packs the overlay files into archives, and names the groups they go into.

use super::super::OverlayInput;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use crate::paz::pathc::Pathc;
use crate::paz::write::Packed;
use crate::paz::{encode, pamt, vanilla};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Overlay group numbers start here, far above the game's own groups.
const FIRST_GROUP: u32 = 100;

/// `count` unused four-digit group names above every vanilla number.
pub(super) fn free_names(game_dir: &Path, taken: &BTreeSet<String>, count: usize) -> Vec<String> {
    let start = taken
        .iter()
        .filter_map(|n| n.parse::<u32>().ok())
        .max()
        .map_or(FIRST_GROUP, |m| (m + 1).max(FIRST_GROUP));
    (start..)
        .map(|n| format!("{n:04}"))
        .filter(|name| !taken.contains(name) && !game_dir.join(name).exists())
        .take(count)
        .collect()
}

/// Encodes each packable file with the flags of the game file it replaces;
/// textures are also registered in `textures` (the PATHC being rebuilt).
pub(super) fn pack(
    input: &OverlayInput,
    patched: &BTreeMap<String, Vec<u8>>,
    base: &vanilla::Vanilla,
    textures: &mut Pathc,
) -> Result<(Vec<Packed>, Vec<String>)> {
    // Patched content replaces a mod's shipped file of the same path.
    let vpaths: BTreeSet<&String> = input.packs.keys().chain(patched.keys()).collect();
    vpaths.into_iter().try_fold(
        (Vec::new(), Vec::new()),
        |(mut packed, mut skipped), vpath| {
            let data = match (patched.get(vpath), input.packs.get(vpath)) {
                (Some(bytes), _) => bytes.clone(),
                (None, Some(source)) => fs::read(source).at(source)?,
                (None, None) => return Ok((packed, skipped)),
            };
            let flags = super::super::storage::storage_flags(vpath, base.flags_for(vpath));
            let result = match is_texture(vpath) {
                true => super::super::textures::pack(vpath, &data, flags, textures),
                false => encode::encode(vpath, &data, flags).map(|stored| Packed {
                    vpath: vpath.clone(),
                    stored,
                    orig_size: data.len() as u32,
                    flags,
                }),
            };
            match result {
                Ok(file) => packed.push(file),
                Err(err) => skipped.push(format!("{vpath}: {err}")),
            }
            Ok((packed, skipped))
        },
    )
}

/// Whether a virtual path is a DDS texture.
pub(super) fn is_texture(vpath: &str) -> bool {
    vpath.ends_with(".dds")
}

/// Writes `bytes` to `path`, creating the parent folder.
pub(super) fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).at(dir)?;
    }
    fs::write(path, bytes).at(path)
}

/// Checksum of a prebuilt group's index (validated by parsing it).
pub(super) fn prebuilt_crc(group: &Path) -> Result<u32> {
    let path = group.join("0.pamt");
    pamt::parse(
        group
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default(),
        &fs::read(&path).at(&path)?,
    )
    .map(|index| index.crc)
    .map_err(|err| PailuneError::Invalid(format!("{}: {err}", group.display())))
}
