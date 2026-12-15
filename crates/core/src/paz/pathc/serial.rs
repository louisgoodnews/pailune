//! Reads and writes the byte layout of the texture table.

use super::types::{Collision, MapEntry, Pathc};
use crate::error::Result;
use crate::paz::reader::Reader;

/// Reads the four chunk sizes m1..m4.
fn sizes(r: &mut Reader) -> Result<[u32; 4]> {
    Ok([r.u32()?, r.u32()?, r.u32()?, r.u32()?])
}

/// Parses the table.
pub fn parse(data: &[u8]) -> Result<Pathc> {
    let mut r = Reader::new(data);
    let unknown = [r.u32()?, r.u32()?];
    let (record_size, records, hashes, collisions, blob) =
        (r.u32()?, r.u32()?, r.u32()?, r.u32()?, r.u32()?);
    let records = (0..records)
        .map(|_| Ok(r.bytes(record_size as usize)?.to_vec()))
        .collect::<Result<_>>()?;
    let hashes: Vec<u32> = (0..hashes).map(|_| r.u32()).collect::<Result<_>>()?;
    let map = (0..hashes.len())
        .map(|_| {
            Ok(MapEntry {
                selector: r.u32()?,
                m: sizes(&mut r)?,
            })
        })
        .collect::<Result<_>>()?;
    let collisions = (0..collisions)
        .map(|_| {
            Ok(Collision {
                path_offset: r.u32()?,
                record: r.u32()?,
                m: sizes(&mut r)?,
            })
        })
        .collect::<Result<_>>()?;
    let blob = r.bytes(blob as usize)?.to_vec();
    Ok(Pathc {
        unknown,
        record_size,
        records,
        hashes,
        map,
        collisions,
        blob,
    })
}

/// Serialises the table (no checksum to fix).
pub fn serialize(p: &Pathc) -> Vec<u8> {
    let words = [
        p.unknown[0],
        p.unknown[1],
        p.record_size,
        p.records.len() as u32,
        p.hashes.len() as u32,
    ];
    let tail = [p.collisions.len() as u32, p.blob.len() as u32];
    let le = |v: &u32| v.to_le_bytes();
    words
        .iter()
        .chain(&tail)
        .flat_map(le)
        .chain(p.records.iter().flatten().copied())
        .chain(p.hashes.iter().flat_map(le))
        .chain(p.map.iter().flat_map(|e| {
            std::iter::once(e.selector)
                .chain(e.m)
                .flat_map(|v| v.to_le_bytes())
        }))
        .chain(p.collisions.iter().flat_map(|c| {
            [c.path_offset, c.record]
                .into_iter()
                .chain(c.m)
                .flat_map(|v| v.to_le_bytes())
        }))
        .chain(p.blob.iter().copied())
        .collect()
}
