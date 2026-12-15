//! The current `0.papgt` layout (`docs/paz-format.md` §4.1): a 4-byte value,
//! N 12-byte entries, a string table and a 64-byte trailer, with no checksum.
//! N is not stored; it is the one count that makes the file's length and
//! name offsets consistent.

use super::{GroupEntry, Papgt, PapgtFormat, name_at};

/// Bytes before the first entry: the leading value.
const HEADER_LEN: usize = 4;
/// Bytes per group entry, the same fields as the legacy layout.
const ENTRY_LEN: usize = 12;
/// Bytes after the string table. Their meaning is not known; they are not read.
const TRAILER_LEN: usize = 64;
/// Largest group count the table can hold (the legacy layout stores it in one byte).
const MAX_GROUPS: usize = 255;

/// The little-endian u32 at `at`, if four bytes are there.
pub(super) fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes: [u8; 4] = data.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

/// The string table for `count` entries, if the file's length and the name
/// offsets fit that count exactly.
fn string_table(data: &[u8], count: usize) -> Option<&[u8]> {
    let size_at = HEADER_LEN + ENTRY_LEN * count;
    let size = u32_at(data, size_at)? as usize;
    let table_end = size_at + 4 + size;
    if table_end + TRAILER_LEN != data.len() {
        return None;
    }
    let table = &data[size_at + 4..table_end];
    let offsets_fit = (0..count).all(|i| {
        u32_at(data, HEADER_LEN + ENTRY_LEN * i + 4)
            .and_then(|offset| table.get(offset as usize..))
            .is_some_and(|rest| rest.contains(&0))
    });
    offsets_fit.then_some(table)
}

/// The group count N, if exactly one count fits the file.
fn group_count(data: &[u8]) -> Option<usize> {
    let mut fitting = (0..=MAX_GROUPS).filter(|count| string_table(data, *count).is_some());
    let count = fitting.next()?;
    fitting.next().is_none().then_some(count)
}

/// Parses the current layout, or `None` when the file does not have it.
pub(super) fn parse(data: &[u8]) -> Option<Papgt> {
    let count = group_count(data)?;
    let table = string_table(data, count)?;
    let groups = (0..count)
        .map(|i| {
            let at = HEADER_LEN + ENTRY_LEN * i;
            Some(GroupEntry {
                is_optional: data[at] == 1,
                lang_mask: u16::from_le_bytes([data[at + 1], data[at + 2]]),
                name: name_at(table, u32_at(data, at + 4)?).ok()?,
                pamt_crc: u32_at(data, at + 8)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Papgt {
        unknown0: u32_at(data, 0)?,
        unknown1: 0,
        groups,
        format: PapgtFormat::Current,
    })
}
