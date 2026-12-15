//! Splits a table body into its records: key, name and payload.

use super::spans::u32_at;
use crate::error::{PailuneError, Result};

/// A record of a table body: where it starts, its key, name and payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub start: usize,
    pub key: u64,
    pub name: String,
    /// Offset of the payload in the body.
    pub payload: usize,
    pub end: usize,
}

/// The records of a table, in body order.
pub fn records(header: &[u8], body: &[u8]) -> Result<Vec<Record>> {
    let index = crate::patch::table::parse_index(header)
        .ok_or_else(|| PailuneError::Invalid("unreadable table index".into()))?;
    let mut starts: Vec<usize> = index.offsets.iter().map(|o| *o as usize).collect();
    starts.sort_unstable();
    let ends = starts
        .iter()
        .skip(1)
        .copied()
        .chain(std::iter::once(body.len()));
    starts
        .iter()
        .zip(ends.collect::<Vec<_>>())
        .map(|(&start, end)| {
            let ks = index.key_size;
            let key_bytes = body
                .get(start..start + ks)
                .ok_or_else(|| PailuneError::Invalid("record outside the table".into()))?;
            let mut key = [0u8; 8];
            key[..ks.min(8)].copy_from_slice(&key_bytes[..ks.min(8)]);
            let name_len = u32_at(body, start + ks)
                .ok_or_else(|| PailuneError::Invalid("record name".into()))?;
            let payload = start + ks + 4 + name_len;
            let name = body
                .get(start + ks + 4..payload)
                .map(|n| String::from_utf8_lossy(n).into_owned())
                .unwrap_or_default();
            match payload <= end {
                true => Ok(Record {
                    start,
                    key: u64::from_le_bytes(key),
                    name,
                    payload,
                    end,
                }),
                false => Err(PailuneError::Invalid(
                    "record name runs past the record".into(),
                )),
            }
        })
        .collect()
}
