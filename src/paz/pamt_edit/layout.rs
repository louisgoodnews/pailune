//! Locates the file records and the archive table in a group index, so that
//! redirects can rewrite them.

use crate::error::{PailuneError, Result};
use crate::paz::pamt::{TrieFormat, detect_folder_format, detect_name_format, resolve_name};
use crate::paz::reader::Reader;
use std::collections::BTreeMap;

/// The error for an index whose layout does not match the format.
pub(super) fn bad(what: String) -> PailuneError {
    PailuneError::Archive(what)
}

/// The virtual path of a file: its name, prefixed by its folder when it has one.
fn in_folder(folder: &str, base: String) -> String {
    match folder.is_empty() {
        true => base,
        false => format!("{folder}/{base}"),
    }
}

/// Byte position of every file record, by lowercase virtual path, and the
/// position where the archive table ends.
pub(super) fn layout(pamt: &[u8]) -> Result<(u32, usize, BTreeMap<String, usize>)> {
    let mut r = Reader::new(pamt);
    r.u32()?;
    let paz_count = r.u32()?;
    r.u32()?;
    r.bytes(paz_count as usize * 12)?;
    let table_end = 12 + paz_count as usize * 12;
    let dir_size = r.u32()? as usize;
    let dirs = r.bytes(dir_size)?;
    let name_size = r.u32()? as usize;
    let names = r.bytes(name_size)?;
    let raw_folders = (0..r.u32()?)
        .map(|_| Ok((r.u32()?, r.u32()?, r.u32()?, r.u32()?)))
        .collect::<Result<Vec<_>>>()?;
    let hashes: Vec<(u32, u32)> = raw_folders.iter().map(|f| (f.0, f.1)).collect();
    let dir_format = detect_folder_format(dirs, &hashes);
    let name_format = detect_name_format(names);
    if dir_format != TrieFormat::Legacy || name_format != TrieFormat::Legacy {
        return Err(bad(
            "0.pamt uses the current name-trie layout, which Pailune does not rewrite".into(),
        ));
    }
    let folders = raw_folders
        .iter()
        .map(|(_, name, first, count)| {
            Ok((
                resolve_name(dirs, dir_format, *name)?,
                *first as usize,
                *count as usize,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let count = r.u32()? as usize;
    let first_record = pamt.len() - r.remaining();
    if r.remaining() != count * 20 {
        return Err(bad("unexpected index layout after the file table".into()));
    }
    let mut records = BTreeMap::new();
    for (folder, first, n) in folders {
        for i in first..first + n {
            let at = first_record + i * 20;
            let name_offset = u32::from_le_bytes(
                pamt.get(at..at + 4)
                    .ok_or_else(|| bad("file range out of bounds".into()))?
                    .try_into()
                    .expect("4 bytes"),
            );
            let base = resolve_name(names, name_format, name_offset)?;
            let path = in_folder(&folder, base);
            records.insert(path.to_lowercase(), at);
        }
    }
    Ok((paz_count, table_end, records))
}
