//! Game data tables: a `.pabgh`/`.staticinfoheader` index over a
//! `.pabgb`/`.staticinfobody` body (§10.1).
//!
//! Two index forms exist:
//! - Legacy: `count` (u16, u32 or u8) then `count × (key[key_size] + u32
//!   offset)`. Body record: `key | u32 name_len | name | payload`.
//! - Installed: `count` then `count × (key[key_size] | u32 name_len | name |
//!   u32 offset | u32 size)`. The names live only in the index. Body record:
//!   `key | u32 ordinal | payload`.

use std::collections::HashMap;

/// Which index form a header uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexForm {
    Legacy,
    Installed,
}

/// Count widths tried, in order.
const COUNT_WIDTHS: [usize; 3] = [2, 4, 1];

/// One record of the index, in body order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) offset: u32,
    /// Position of the offset field in the header.
    pub(crate) offset_at: usize,
    /// Size and its position in the header (installed form only).
    pub(crate) size: u32,
    pub(crate) size_at: Option<usize>,
    /// Name from the header (installed form only; empty otherwise).
    pub(crate) name: String,
}

/// A parsed table index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableIndex {
    pub form: IndexForm,
    pub key_size: usize,
    /// Record start offsets in the body, sorted.
    pub offsets: Vec<u32>,
    /// One row per record, in `offsets` order.
    pub(crate) rows: Vec<Row>,
}

/// Little-endian u32 at `off`, if in bounds.
fn u32_at(data: &[u8], off: usize) -> Option<u32> {
    data.get(off..off + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The count stored in the first `width` bytes of a header.
fn count_at(header: &[u8], width: usize) -> Option<usize> {
    let b = header.get(..width)?;
    Some(match width {
        1 => b[0] as usize,
        2 => u16::from_le_bytes([b[0], b[1]]) as usize,
        _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize,
    })
}

impl TableIndex {
    fn from_rows(form: IndexForm, key_size: usize, mut rows: Vec<Row>) -> Self {
        rows.sort_by_key(|r| r.offset);
        let offsets = rows.iter().map(|r| r.offset).collect();
        Self {
            form,
            key_size,
            offsets,
            rows,
        }
    }

    /// Name → offset right after the name in the legacy form, or the payload
    /// start in the installed form (where the name is not in the body).
    pub fn name_anchors(&self, body: &[u8]) -> HashMap<String, usize> {
        // Iterating backwards lets the first record win for duplicates.
        self.rows
            .iter()
            .rev()
            .filter_map(|row| self.anchor(row, body))
            .collect()
    }

    /// The `(name, anchor)` of one record, if its name is known.
    fn anchor(&self, row: &Row, body: &[u8]) -> Option<(String, usize)> {
        let start = row.offset as usize;
        match self.form {
            IndexForm::Installed => Some((row.name.clone(), start + self.key_size + 4)),
            IndexForm::Legacy => {
                let name_at = start + self.key_size;
                let len = u32_at(body, name_at)
                    .map(|l| l as usize)
                    .filter(|l| *l < 1024)?;
                let name = body.get(name_at + 4..name_at + 4 + len)?;
                Some((
                    String::from_utf8_lossy(name).into_owned(),
                    name_at + 4 + len,
                ))
            }
        }
    }
}

/// Reads an index for a body: the installed form when it validates against
/// the body, otherwise the legacy form.
///
/// The installed form must tile the body exactly, and each record's key and
/// ordinal must match the body. Only one `(count width, key size)` pair may
/// validate, so an ambiguous header is refused.
pub fn parse_index(header: &[u8], body: &[u8]) -> Option<TableIndex> {
    installed::parse_installed(header, body).or_else(|| legacy::parse_legacy(header))
}

/// Rewrites a table header index by shifting record offsets (and, for the
/// installed form, sizes). `shifts` contains `(splice_offset, delta)` where
/// each delta applies to any record offset originally located strictly after
/// `splice_offset`. `body` is the body before the shifts apply.
pub fn rewrite_index(header: &[u8], body: &[u8], shifts: &[(usize, i64)]) -> Option<Vec<u8>> {
    let index = parse_index(header, body)?;
    let moved = |at: u64| -> i64 {
        let delta: i64 = shifts
            .iter()
            .filter(|(splice, _)| at > *splice as u64)
            .map(|(_, d)| *d)
            .sum();
        at as i64 + delta
    };
    let mut out = header.to_vec();
    let put = |out: &mut Vec<u8>, at: usize, value: i64| {
        out[at..at + 4].copy_from_slice(&(value.max(0) as u32).to_le_bytes());
    };
    index.rows.iter().for_each(|row| {
        let start = u64::from(row.offset);
        put(&mut out, row.offset_at, moved(start));
        if let Some(size_at) = row.size_at {
            let end = start + u64::from(row.size);
            put(&mut out, size_at, moved(end) - moved(start));
        }
    });
    Some(out)
}

mod installed;
mod legacy;

#[cfg(test)]
pub(crate) mod tests;
