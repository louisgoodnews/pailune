//! Applies one patch to a text file.

use super::PatchNote;
use super::vanilla_bytes;
use crate::error::IoContext;
use crate::error::PailuneError;
use crate::paz::vanilla::Vanilla;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Applies CSS and XML patch/merge files in load order on top of `files`
/// (patched content), the mod's own shipped file, or vanilla.
pub fn apply_text(
    game_dir: &Path,
    base: &Vanilla,
    patches: &[(String, String, PathBuf)],
    packed: &BTreeMap<String, PathBuf>,
    files: &mut BTreeMap<String, Vec<u8>>,
    notes: &mut Vec<PatchNote>,
) {
    patches.iter().for_each(|(mod_name, target, file)| {
        let (ok, message) = apply_one(game_dir, base, packed, files, target, file);
        notes.push(PatchNote {
            mod_name: mod_name.clone(),
            ok,
            message,
        });
    });
}

/// Applies one patch file to one target. Returns whether every change was found, and the note text.
/// A changed target is stored in `files`.
fn apply_one(
    game_dir: &Path,
    base: &Vanilla,
    packed: &BTreeMap<String, PathBuf>,
    files: &mut BTreeMap<String, Vec<u8>>,
    target: &str,
    file: &Path,
) -> (bool, String) {
    let current = match (files.get(target), packed.get(target)) {
        (Some(bytes), _) => Ok(bytes.clone()),
        (None, Some(source)) => fs::read(source).at(source),
        (None, None) => vanilla_bytes(game_dir, base, target),
    };
    let result = current.and_then(|base_bytes| {
        let patch = fs::read_to_string(file).at(file)?;
        // Never rewrite a file lossily: untouched bytes must stay as shipped.
        let base_text = String::from_utf8(base_bytes).map_err(|_| {
            PailuneError::Invalid("the game file is not UTF-8 text; not patched".into())
        })?;
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        crate::patch::text::apply(target, &name, &base_text, &patch).map(|r| (r, base_text))
    });
    match result {
        Ok(((text, what, all_found), before)) => {
            let changed = text != before;
            if changed {
                files.insert(target.to_string(), text.into_bytes());
            }
            let note = if changed { "" } else { " — nothing changed" };
            (all_found, format!("{target}: {what}{note}"))
        }
        Err(err) => (false, format!("{target}: {err}")),
    }
}
