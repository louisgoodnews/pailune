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
            let target = resolve(base, &p.game_file).and_then(|vpath| {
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
            });
            match target {
                Err(err) => note(&mut notes, m, false, format!("{file_name}: {err}")),
                Ok((vpath, mut data, header)) => {
                    let (patch, unresolved) =
                        crate::tables::format3::with_fields(p, &vpath, header.as_deref(), &data);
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
                    let mut header = header;
                    if let Some(rewritten) = report.rewritten_header {
                        header = Some(rewritten);
                    }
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
                    if report.applied > 0 || report.already > 0 {
                        // The game reads a table's body from the group that
                        // holds its header, so the header goes along.
                        let companion = header_of(&vpath).zip(header);
                        if let Some((path, bytes)) = companion
                            && !packed.contains_key(&path)
                        {
                            files.insert(path, bytes);
                        }
                        files.insert(vpath, data);
                    }
                }
            }
        });
    });
    (files, notes)
}
