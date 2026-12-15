//! Groups the candidate files by vanilla group, packs their archives and verifies the redirects.

use super::super::classify::is_inplace_candidate;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use crate::paz::pamt;
use crate::paz::pamt_edit::Entry;
use crate::paz::{encode, vanilla::Vanilla};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Sorts the candidate files into their vanilla groups; files that cannot be
/// redirected are recorded in `skipped`.
pub(super) fn group_candidates(
    vanilla: &Vanilla,
    files: &BTreeMap<String, PathBuf>,
    skipped: &mut Vec<String>,
) -> BTreeMap<String, Vec<(String, PathBuf, u16)>> {
    let mut grouped: BTreeMap<String, Vec<(String, PathBuf, u16)>> = BTreeMap::new();
    for (vpath, source) in files {
        if !is_inplace_candidate(vpath) {
            continue;
        }
        let Some((group_name, record)) = vanilla.locate(vpath) else {
            skipped.push(format!(
                "{vpath}: in-place candidate not found in vanilla archives (cannot redirect)"
            ));
            continue;
        };
        grouped.entry(group_name.clone()).or_default().push((
            vpath.clone(),
            source.clone(),
            record.flags,
        ));
    }
    grouped
}

/// Encodes one group's entries into a padded archive, and the redirect record of each.
pub(super) fn pack_entries(
    mut entries: Vec<(String, PathBuf, u16)>,
) -> Result<(Vec<u8>, BTreeMap<String, Entry>)> {
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut paz_bytes = Vec::new();
    let mut redirects = BTreeMap::new();
    for (vpath, source, flags) in entries {
        let raw_data = fs::read(&source).at(&source)?;
        let stored = encode::encode(&vpath, &raw_data, flags)?;
        let offset = paz_bytes.len() as u32;
        paz_bytes.extend(&stored);
        paz_bytes.resize(paz_bytes.len().next_multiple_of(16), 0);
        redirects.insert(
            vpath,
            Entry {
                offset,
                stored_size: stored.len() as u32,
                orig_size: raw_data.len() as u32,
                flags,
            },
        );
    }
    Ok((paz_bytes, redirects))
}

/// Checks that the rewritten index parses and holds every redirected record.
pub(super) fn verify_redirects(
    new_pamt: &[u8],
    redirects: &BTreeMap<String, Entry>,
    archive_index: u32,
) -> Result<()> {
    let parsed = pamt::parse("", new_pamt)?;
    for (vpath, expected) in redirects {
        let record = parsed.files.get(vpath).ok_or_else(|| {
            PailuneError::Archive(format!("verification failed: {vpath} missing"))
        })?;
        let found = (
            record.offset,
            record.stored_size,
            record.orig_size,
            record.flags,
            record.paz_index as u32,
        );
        let wanted = (
            expected.offset,
            expected.stored_size,
            expected.orig_size,
            expected.flags,
            archive_index,
        );
        if found != wanted {
            return Err(PailuneError::Archive(format!(
                "verification failed: record mismatch for {vpath}"
            )));
        }
    }
    Ok(())
}
