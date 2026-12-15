//! Writes a group index with one more archive and the records of redirected
//! files pointing into it.

use super::layout::{bad, layout};
use super::types::{AddedPaz, Entry};
use crate::error::Result;
use crate::paz::hash::pa_hash;
use std::collections::BTreeMap;

/// The index with `added` registered as the group's next archive and the
/// records of `redirects` pointing into it. Returns the new index and the
/// added archive's number (its file is `<number>.paz`).
pub fn redirect(
    pamt: &[u8],
    added: AddedPaz,
    redirects: &BTreeMap<String, Entry>,
) -> Result<(Vec<u8>, u32)> {
    let (paz_count, table_end, records) = layout(pamt)?;
    let index = paz_count;
    let paz_index = u16::try_from(index).map_err(|_| bad("too many archives".into()))?;
    let mut out = pamt.to_vec();
    for (vpath, entry) in redirects {
        let at = *records
            .get(vpath)
            .ok_or_else(|| bad(format!("{vpath} is not in this group")))?;
        out[at + 4..at + 8].copy_from_slice(&entry.offset.to_le_bytes());
        out[at + 8..at + 12].copy_from_slice(&entry.stored_size.to_le_bytes());
        out[at + 12..at + 16].copy_from_slice(&entry.orig_size.to_le_bytes());
        out[at + 16..at + 18].copy_from_slice(&paz_index.to_le_bytes());
        out[at + 18..at + 20].copy_from_slice(&entry.flags.to_le_bytes());
    }
    let row: Vec<u8> = [index, added.crc, added.size]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    out.splice(table_end..table_end, row);
    out[4..8].copy_from_slice(&(paz_count + 1).to_le_bytes());
    let crc = pa_hash(&out[12..]);
    out[..4].copy_from_slice(&crc.to_le_bytes());
    Ok((out, index))
}
