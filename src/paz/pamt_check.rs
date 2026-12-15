//! Strict checks of a group index (`0.pamt`) against the invariants the
//! game's own indexes keep (`docs/paz-format.md` §5): folder hashes, sorted
//! folders and names, contiguous file ranges, archive checksums and sizes,
//! aligned offsets. Every vanilla group passes; Pailune checks its own
//! overlay with it before deploying.

use super::hash::pa_hash;
use super::pamt::{detect_folder_format, detect_name_format, resolve_name};
use super::reader::Reader;
use crate::error::Result;
use std::path::Path;

/// The problem with one archive of a group, if any: unreadable, the wrong size, or a bad checksum.
fn archive_problem(path: &Path, index: u32, size: u32, paz_crc: u32) -> Option<String> {
    match std::fs::read(path) {
        Ok(paz) if paz.len() as u64 != u64::from(size) => {
            Some(format!("{index}.paz size {} ≠ {size}", paz.len()))
        }
        Ok(paz) if pa_hash(&paz) != paz_crc => Some(format!("{index}.paz checksum")),
        Ok(_) => None,
        Err(err) => Some(format!("{index}.paz: {err}")),
    }
}

/// The problems with the files of one folder: their order by name, their alignment, and whether each
/// fits in its archive. `files` holds the folder's records as (name, offset, stored size, archive).
fn folder_file_problems<'a>(
    folder: &str,
    names: &[u8],
    name_format: crate::paz::pamt::TrieFormat,
    files: impl Iterator<Item = &'a (u32, u32, u32, u16)>,
    sizes: &[u64],
) -> Result<Vec<String>> {
    let mut found = Vec::new();
    let mut last_name: Option<String> = None;
    for (name, offset, stored, paz) in files {
        let file = resolve_name(names, name_format, *name)?;
        if last_name.as_ref().is_some_and(|l| *l >= file) {
            found.push(format!("{folder}/{file} out of order"));
        }
        if offset % 16 != 0 {
            found.push(format!("{folder}/{file} offset not 16-aligned"));
        }
        let end = u64::from(*offset) + u64::from(*stored);
        if sizes.get(usize::from(*paz)).is_none_or(|size| end > *size) {
            found.push(format!("{folder}/{file} outside its archive"));
        }
        last_name = Some(file);
    }
    Ok(found)
}

/// The problems found in `data`, the `0.pamt` of the group in `dir`
/// (empty when the index is sound).
pub fn problems(data: &[u8], dir: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    let mut r = Reader::new(data);
    let crc = r.u32()?;
    if data.len() < 12 || pa_hash(&data[12..]) != crc {
        found.push("index checksum".into());
    }
    let paz_count = r.u32()?;
    let _unknown = r.u32()?;
    let mut sizes = Vec::new();
    for _ in 0..paz_count {
        let (index, paz_crc, size) = (r.u32()?, r.u32()?, r.u32()?);
        let path = dir.join(format!("{index}.paz"));
        found.extend(archive_problem(&path, index, size, paz_crc));
        sizes.push(u64::from(size));
    }
    let dir_size = r.u32()? as usize;
    let dirs = r.bytes(dir_size)?.to_vec();
    let name_size = r.u32()? as usize;
    let names = r.bytes(name_size)?.to_vec();
    let folders = (0..r.u32()?)
        .map(|_| Ok((r.u32()?, r.u32()?, r.u32()? as usize, r.u32()? as usize)))
        .collect::<Result<Vec<_>>>()?;
    let hashes: Vec<(u32, u32)> = folders.iter().map(|f| (f.0, f.1)).collect();
    let dir_format = detect_folder_format(&dirs, &hashes);
    let name_format = detect_name_format(&names);
    let files = (0..r.u32()?)
        .map(|_| {
            let name = r.u32()?;
            let (offset, stored, _orig) = (r.u32()?, r.u32()?, r.u32()?);
            let (paz, _flags) = (r.u16()?, r.u16()?);
            Ok((name, offset, stored, paz))
        })
        .collect::<Result<Vec<_>>>()?;
    if r.remaining() != 0 {
        found.push(format!("{} bytes after the file table", r.remaining()));
    }
    let mut next = 0;
    let mut last_folder: Option<String> = None;
    for (hash, name, first, count) in &folders {
        let folder = resolve_name(&dirs, dir_format, *name)?;
        if pa_hash(folder.as_bytes()) != *hash {
            found.push(format!("folder hash of \"{folder}\""));
        }
        if last_folder.as_ref().is_some_and(|l| *l >= folder) {
            found.push(format!("folder \"{folder}\" out of order"));
        }
        if *first != next {
            found.push(format!(
                "folder \"{folder}\" starts at file {first}, expected {next}"
            ));
        }
        next = first + count;
        found.extend(folder_file_problems(
            &folder,
            &names,
            name_format,
            files.iter().skip(*first).take(*count),
            &sizes,
        )?);
        last_folder = Some(folder);
    }
    if next != files.len() {
        found.push(format!("folders cover {next} of {} files", files.len()));
    }
    Ok(found)
}
