//! Splits a table body into its records: key, name and payload.

use super::spans::u32_at;
use crate::error::{PailuneError, Result};
use crate::formats::table::IndexForm;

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
///
/// The installed form takes each name from the index, and its body record is
/// `key | u32 ordinal | payload`. The legacy form reads the name from the body.
pub fn records(header: &[u8], body: &[u8]) -> Result<Vec<Record>> {
    let index = crate::formats::table::parse_index(header, body)
        .ok_or_else(|| PailuneError::Invalid("unreadable table index".into()))?;
    let ks = index.key_size;
    let starts: Vec<usize> = index.offsets.iter().map(|o| *o as usize).collect();
    let ends: Vec<usize> = starts
        .iter()
        .skip(1)
        .copied()
        .chain(std::iter::once(body.len()))
        .collect();
    starts
        .iter()
        .zip(ends)
        .zip(index.rows.iter())
        .map(|((&start, end), row)| {
            let key_bytes = body
                .get(start..start + ks)
                .ok_or_else(|| PailuneError::Invalid("record outside the table".into()))?;
            let mut key = [0u8; 8];
            key[..ks.min(8)].copy_from_slice(&key_bytes[..ks.min(8)]);
            let (name, payload) = match index.form {
                IndexForm::Installed => (row.name.clone(), start + ks + 4),
                IndexForm::Legacy => {
                    let name_len = u32_at(body, start + ks)
                        .ok_or_else(|| PailuneError::Invalid("record name".into()))?;
                    let payload = start + ks + 4 + name_len;
                    let name = body
                        .get(start + ks + 4..payload)
                        .map(|n| String::from_utf8_lossy(n).into_owned())
                        .unwrap_or_default();
                    (name, payload)
                }
            };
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
