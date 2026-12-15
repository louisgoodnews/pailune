//! Builds a pack group from encoded files: sorts them, packs the `.paz` and
//! writes the `0.pamt` index.

use super::names::{NONE, folder_trie, le, split};
use super::types::{Group, Packed};
use crate::paz::hash::pa_hash;

/// Header field copied by every known tool for new groups.
const PAMT_UNKNOWN: u32 = 0x610E_0232;

/// Builds the group from encoded files (sorted like vanilla: folders by
/// name, files by name, contiguous ranges; 16-byte aligned PAZ entries).
pub fn build(mut files: Vec<Packed>) -> Group {
    files.sort_by(|a, b| split(&a.vpath).cmp(&split(&b.vpath)));
    files.dedup_by(|a, b| a.vpath == b.vpath);
    let (paz, offsets) =
        files
            .iter()
            .fold((Vec::new(), Vec::new()), |(mut paz, mut offsets), f| {
                offsets.push(paz.len() as u32);
                paz.extend(&f.stored);
                paz.resize(paz.len().next_multiple_of(16), 0);
                (paz, offsets)
            });
    let mut folders: Vec<&str> = files.iter().map(|f| split(&f.vpath).0).collect();
    folders.dedup();
    let (dir_block, dir_offsets) = folder_trie(&folders);
    let (name_block, name_offsets) =
        files
            .iter()
            .fold((Vec::new(), Vec::new()), |(mut block, mut offs), f| {
                let name = split(&f.vpath).1;
                offs.push(block.len() as u32);
                le(&mut block, NONE);
                block.push(name.len() as u8);
                block.extend(name.as_bytes());
                (block, offs)
            });
    let mut pamt = Vec::new();
    [0, 1, PAMT_UNKNOWN, 0, pa_hash(&paz), paz.len() as u32]
        .into_iter()
        .for_each(|v| le(&mut pamt, v));
    le(&mut pamt, dir_block.len() as u32);
    pamt.extend(&dir_block);
    le(&mut pamt, name_block.len() as u32);
    pamt.extend(&name_block);
    le(&mut pamt, folders.len() as u32);
    folders.iter().for_each(|folder| {
        let first = files
            .iter()
            .position(|f| split(&f.vpath).0 == *folder)
            .unwrap_or(0);
        let count = files
            .iter()
            .filter(|f| split(&f.vpath).0 == *folder)
            .count();
        le(&mut pamt, pa_hash(folder.as_bytes()));
        le(&mut pamt, dir_offsets.get(*folder).copied().unwrap_or(NONE));
        le(&mut pamt, first as u32);
        le(&mut pamt, count as u32);
    });
    le(&mut pamt, files.len() as u32);
    files
        .iter()
        .zip(offsets)
        .zip(name_offsets)
        .for_each(|((f, offset), name)| {
            [name, offset, f.stored.len() as u32, f.orig_size]
                .into_iter()
                .for_each(|v| le(&mut pamt, v));
            pamt.extend(0u16.to_le_bytes());
            pamt.extend(f.flags.to_le_bytes());
        });
    let pamt_crc = pa_hash(&pamt[12..]);
    pamt[0..4].copy_from_slice(&pamt_crc.to_le_bytes());
    Group {
        paz,
        pamt,
        pamt_crc,
    }
}
