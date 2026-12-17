//! Inserts one record into an installed-form table: its body record, its index row and the
//! count, with the ordinals and offsets of the records after it.

use super::{IndexForm, parse_index};

/// The record to insert: its place in body order, and its key, name and payload.
#[derive(Debug, Clone, Copy)]
pub struct NewRecord<'a> {
    /// Position in body order. The record count appends after the last record.
    pub position: usize,
    pub key: u64,
    pub name: &'a str,
    pub payload: &'a [u8],
}

/// Inserts `record` into a table and returns the new header and body.
///
/// Only the installed form is supported. Records after the insert point move by the record's
/// length, and their ordinals count up by one. The result is parsed again before it is returned,
/// so a table that no longer reads is refused.
pub fn insert_record(
    header: &[u8],
    body: &[u8],
    record: NewRecord,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let index = parse_index(header, body).ok_or("the table index cannot be read")?;
    if index.form != IndexForm::Installed {
        return Err("records can be inserted only into the installed table form".into());
    }
    let (ks, n, p) = (index.key_size, index.rows.len(), record.position);
    if p > n {
        return Err(format!("position {p} is beyond the last record ({n})"));
    }
    if index.rows.iter().any(|r| r.name == record.name) {
        return Err(format!("a record named {:?} already exists", record.name));
    }
    let key = key_bytes(record.key, ks)?;
    let keys = index
        .offsets
        .iter()
        .map(|o| body.get(*o as usize..*o as usize + ks))
        .collect::<Option<Vec<&[u8]>>>()
        .ok_or("a record key lies outside the body")?;
    if keys.contains(&key.as_slice()) {
        return Err(format!("a record with key {} already exists", record.key));
    }

    let boundary = index.offsets.get(p).map_or(body.len(), |o| *o as usize);
    let len = ks + 4 + record.payload.len();
    let shift = |at: usize| if at >= boundary { at + len } else { at };
    let mut new_body = [
        &body[..boundary],
        &key[..],
        &(p as u32).to_le_bytes()[..],
        record.payload,
        &body[boundary..],
    ]
    .concat();
    for (k, offset) in index.offsets.iter().enumerate().skip(p) {
        let at = shift(*offset as usize) + ks;
        if let Some(slot) = new_body.get_mut(at..at + 4) {
            slot.copy_from_slice(&((k + 1) as u32).to_le_bytes());
        }
    }

    let row = |key: &[u8], name: &str, offset: usize, size: usize| {
        [
            key,
            &(name.len() as u32).to_le_bytes()[..],
            name.as_bytes(),
            &(offset as u32).to_le_bytes()[..],
            &(size as u32).to_le_bytes()[..],
        ]
        .concat()
    };
    let mut rows = Vec::with_capacity(n + 1);
    for k in 0..=n {
        if k == p {
            rows.push(row(&key[..], record.name, boundary, len));
            continue;
        }
        let old = if k < p { k } else { k - 1 };
        let start = index.offsets[old] as usize;
        let old_key = body
            .get(start..start + ks)
            .ok_or("a record key lies outside the body")?;
        let old_row = &index.rows[old];
        rows.push(row(
            old_key,
            old_row.name.as_str(),
            shift(start),
            old_row.size as usize,
        ));
    }
    let width = index.count_width;
    let max = match width {
        1 => u8::MAX as usize,
        2 => u16::MAX as usize,
        _ => u32::MAX as usize,
    };
    if n + 1 > max {
        return Err(format!("{} records do not fit a {width}-byte count", n + 1));
    }
    let new_header = [&(n + 1).to_le_bytes()[..width], rows.concat().as_slice()].concat();
    parse_index(&new_header, &new_body).ok_or("the table no longer reads after the insert")?;
    Ok((new_header, new_body))
}

/// The key as `ks` little-endian bytes. Keys wider than 8 bytes cannot be written, and a key must fit.
fn key_bytes(key: u64, ks: usize) -> Result<Vec<u8>, String> {
    if ks > 8 {
        return Err(format!("keys of {ks} bytes cannot be written"));
    }
    if ks < 8 && key >> (8 * ks) != 0 {
        return Err(format!("key {key} does not fit in {ks} bytes"));
    }
    Ok(key.to_le_bytes()[..ks].to_vec())
}
