//! Reads the mods' patches and works out which ones are wanted, and resolves them.

use super::super::table_paths::{header_of, name_of, variants};
use super::ModPatch;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use crate::paz::extract;
use crate::paz::vanilla::{Vanilla, Wanted};
use std::fs;
use std::path::{Path, PathBuf};

/// Reads and parses every JSON patch file, keeping load order.
pub fn read_all(files: &[(String, PathBuf)]) -> Vec<ModPatch> {
    files
        .iter()
        .map(|(mod_name, file)| ModPatch {
            mod_name: mod_name.clone(),
            file: file.clone(),
            parsed: fs::read_to_string(file)
                .at(file)
                .and_then(|t| crate::patch::parse::parse(&t)),
        })
        .collect()
}

/// Files the vanilla scan must locate for these patches.
pub fn wanted(mods: &[ModPatch]) -> Wanted {
    mods.iter()
        .filter_map(|m| m.parsed.as_ref().ok())
        .flat_map(|m| &m.patches)
        .fold(Wanted::default(), |mut w, p| {
            variants(&p.game_file).into_iter().for_each(|v| {
                if let Some(header) = header_of(&v) {
                    w.names.insert(name_of(&header));
                }
                w.names.insert(name_of(&v));
                w.paths.insert(v);
            });
            w
        })
}

/// Resolves a mod's `game_file` to a vanilla virtual path: exact path (or
/// alias) first, then a unique file name.
pub(in crate::overlay) fn resolve(base: &Vanilla, game_file: &str) -> Result<String> {
    let names = variants(game_file);
    names
        .iter()
        .find(|v| base.locate(v).is_some())
        .cloned()
        .or_else(|| {
            let found: Vec<&String> = names
                .iter()
                .flat_map(|v| base.with_name(&name_of(v)))
                .collect();
            (found.len() == 1).then(|| found[0].clone())
        })
        .ok_or_else(|| {
            PailuneError::Invalid(format!("game file {game_file:?} not found (or ambiguous)"))
        })
}

/// Vanilla plaintext of a located file.
pub(in crate::overlay) fn vanilla_bytes(
    game_dir: &Path,
    base: &Vanilla,
    vpath: &str,
) -> Result<Vec<u8>> {
    let (group, record) = base
        .locate(vpath)
        .ok_or_else(|| PailuneError::Invalid(format!("{vpath} not in the game")))?;
    extract::extract(&game_dir.join(group), vpath, record)
}
