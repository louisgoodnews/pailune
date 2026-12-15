//! Parses a group index into its `.paz` list and its file records, after
//! checking the index checksum.

use super::names::full_name;
use super::types::{FileRecord, Pamt, PazInfo};
use crate::error::{PailuneError, Result};
use crate::paz::hash::pa_hash;
use crate::paz::reader::Reader;

/// Parses an index and verifies its checksum.
pub fn parse(data: &[u8]) -> Result<Pamt> {
    let mut r = Reader::new(data);
    let crc = r.u32()?;
    if data.len() < 12 || pa_hash(&data[12..]) != crc {
        return Err(PailuneError::Archive("0.pamt checksum mismatch".into()));
    }
    let paz_count = r.u32()?;
    let unknown = r.u32()?;
    let pazs = (0..paz_count)
        .map(|_| {
            Ok(PazInfo {
                index: r.u32()?,
                crc: r.u32()?,
                size: r.u32()?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let dir_size = r.u32()? as usize;
    let dirs = r.bytes(dir_size)?;
    let name_size = r.u32()? as usize;
    let names = r.bytes(name_size)?;
    let folders = (0..r.u32()?)
        .map(|_| {
            let (_hash, name, first, count) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
            Ok((full_name(dirs, name, 0)?, first as usize, count as usize))
        })
        .collect::<Result<Vec<_>>>()?;
    let records = (0..r.u32()?)
        .map(|_| {
            let name = r.u32()?;
            let (offset, stored_size, orig_size) = (r.u32()?, r.u32()?, r.u32()?);
            let (paz_index, flags) = (r.u16()?, r.u16()?);
            Ok((
                name,
                FileRecord {
                    paz_index,
                    offset,
                    stored_size,
                    orig_size,
                    flags,
                },
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let files = folders
        .iter()
        .flat_map(|(folder, first, count)| (*first..first + count).map(move |i| (folder, i)))
        .map(|(folder, i)| {
            let (name, record) = records
                .get(i)
                .ok_or_else(|| PailuneError::Archive("pamt file range out of bounds".into()))?;
            let base = full_name(names, *name, 0)?;
            let path = match folder.is_empty() {
                true => base,
                false => format!("{folder}/{base}"),
            };
            Ok((path.to_lowercase(), *record))
        })
        .collect::<Result<_>>()?;
    Ok(Pamt {
        crc,
        unknown,
        pazs,
        files,
    })
}
