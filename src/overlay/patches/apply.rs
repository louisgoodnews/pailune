//! Applies all the wanted patches to the files they change.

use super::super::table_paths::header_of;
use super::ModPatch;
use super::PatchNote;
use super::resolve;
use super::vanilla_bytes;
use crate::error::IoContext;
use crate::error::PailuneError;
use crate::patch::apply::apply_over;
use crate::paz::vanilla::Vanilla;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Applies all patches in load order. Returns patched files (virtual path
/// → plaintext, starting from `packed` content when a mod also ships the
/// file) and a report per mod and file.
pub fn apply_all(
    game_dir: &Path,
    base: &Vanilla,
    mods: &[ModPatch],
    packed: &BTreeMap<String, PathBuf>,
) -> (BTreeMap<String, Vec<u8>>, Vec<PatchNote>) {
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    // What each file looked like before any mod changed it.
    let mut unmodded: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut notes = Vec::new();
    let note = |notes: &mut Vec<PatchNote>, m: &ModPatch, ok, message: String| {
        notes.push(PatchNote {
            mod_name: m.mod_name.clone(),
            ok,
            message,
        });
    };
    mods.iter().for_each(|m| {
        let file_name = m
            .file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parsed = match &m.parsed {
            Ok(parsed) => parsed,
            Err(err) => return note(&mut notes, m, false, format!("{file_name}: {err}")),
        };
        parsed.patches.iter().for_each(|p| {
            let loaded = load_target(game_dir, base, &p.game_file, &files, packed, &mut unmodded);
            let Ok((vpath, data, header)) = loaded else {
                let err = loaded.err().map(|e| e.to_string()).unwrap_or_default();
                return note(&mut notes, m, false, format!("{file_name}: {err}"));
            };
            // New records come first, so that the other intents of the file see them.
            let inserted = crate::tables::format3::insert_records(&vpath, header, data, &p.fields);
            let (patch, unresolved) = crate::tables::format3::with_fields(
                p,
                &vpath,
                inserted.header.as_deref(),
                &inserted.body,
            );
            let mut data = inserted.body;
            let header = inserted.header;
            // Later mods override earlier ones on the same bytes.
            let mut report = apply_over(
                &mut data,
                &patch,
                header.as_deref(),
                header.is_some(),
                parsed.allow_partial,
                unmodded.get(&vpath).map(Vec::as_slice),
            );
            report.failed.extend(unresolved);
            report.failed.extend(inserted.failed);
            let header = report.rewritten_header.or(header);
            let ok = report.failed.is_empty();
            let mut message = format!(
                "{vpath}: {} applied, {} already applied, {} failed",
                report.applied,
                report.already,
                report.failed.len()
            );
            report
                .failed
                .iter()
                .take(5)
                .for_each(|f| message.push_str(&format!("; {f}")));
            note(&mut notes, m, ok, message);
            let changed = report.applied > 0 || report.already > 0 || inserted.count > 0;
            let true = changed else {
                return;
            };
            // The game reads a table's body from the group that holds its header, so the
            // header goes along.
            let companion = header_of(&vpath)
                .zip(header)
                .filter(|(path, _)| !packed.contains_key(path));
            files.extend(companion);
            files.insert(vpath, data);
        });
    });
    (files, notes)
}

/// Reads the file a patch changes and its index header. The body comes from the patched files, the
/// The target's path, its patched bytes, and the untouched bytes when a mod changed it.
type LoadedTarget = (String, Vec<u8>, Option<Vec<u8>>);

/// mod's own copy or vanilla, in that order; the first version of the body is kept in `unmodded`.
fn load_target(
    game_dir: &Path,
    base: &Vanilla,
    game_file: &str,
    files: &BTreeMap<String, Vec<u8>>,
    packed: &BTreeMap<String, PathBuf>,
    unmodded: &mut BTreeMap<String, Vec<u8>>,
) -> Result<LoadedTarget, PailuneError> {
    let vpath = resolve(base, game_file)?;
    let current = match files.get(&vpath) {
        Some(bytes) => bytes.clone(),
        None => {
            let first = match packed.get(&vpath) {
                Some(source) => fs::read(source).at(source)?,
                None => vanilla_bytes(game_dir, base, &vpath)?,
            };
            unmodded.insert(vpath.clone(), first.clone());
            first
        }
    };
    // The index must come from the same place as the body.
    let header = header_of(&vpath)
        .map(|h| match (packed.get(&h), packed.contains_key(&vpath)) {
            (Some(own), _) => fs::read(own).at(own),
            (None, true) => Err(PailuneError::Invalid(format!(
                "{vpath}: a mod ships this table without its index ({h})"
            ))),
            (None, false) => vanilla_bytes(game_dir, base, &h),
        })
        .transpose()?;
    Ok((vpath, current, header))
}
