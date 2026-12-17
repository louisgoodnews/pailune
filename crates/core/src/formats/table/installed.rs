//! The installed index form: names live in the index, and each body record
//! is `key | u32 ordinal | payload`. Only a header that tiles the body and
//! matches its keys and ordinals is accepted.

use super::{COUNT_WIDTHS, IndexForm, Row, TableIndex, count_at, u32_at};

/// Key sizes tried for the installed form. Only one pair may validate.
pub(super) const INSTALLED_KEY_SIZES: [usize; 5] = [1, 2, 4, 8, 12];

/// The installed form, if exactly one count width and key size validate.
pub(super) fn parse_installed(header: &[u8], body: &[u8]) -> Option<TableIndex> {
    let mut candidates = COUNT_WIDTHS
        .iter()
        .flat_map(|&cs| INSTALLED_KEY_SIZES.iter().map(move |&ks| (cs, ks)))
        .filter_map(|(cs, ks)| installed_with(header, body, cs, ks));
    let first = candidates.next()?;
    candidates.next().is_none().then_some(first)
}

/// The installed form read with one count width and key size.
fn installed_with(header: &[u8], body: &[u8], cs: usize, ks: usize) -> Option<TableIndex> {
    let n = count_at(header, cs)?;
    // Each record takes at least 8 header bytes, so a larger count cannot fit.
    if n == 0 || n > header.len() / 8 {
        return None;
    }
    let mut pos = cs;
    let mut rows = Vec::with_capacity(n);
    for _ in 0..n {
        let key = header.get(pos..pos + ks)?;
        let len = u32_at(header, pos + ks)? as usize;
        let name_at = pos + ks + 4;
        let name = std::str::from_utf8(header.get(name_at..name_at + len)?).ok()?;
        let offset_at = name_at + len;
        rows.push((
            key,
            Row {
                offset: u32_at(header, offset_at)?,
                offset_at,
                size: u32_at(header, offset_at + 4)?,
                size_at: Some(offset_at + 4),
                name: name.to_owned(),
            },
        ));
        pos = offset_at + 8;
    }
    if pos != header.len() {
        return None;
    }
    rows.sort_by_key(|(_, row)| row.offset);
    // The records must tile the body, and each must carry its key and ordinal.
    let mut next = 0u64;
    for (ordinal, (key, row)) in rows.iter().enumerate() {
        let start = row.offset as usize;
        if u64::from(row.offset) != next
            || body.get(start..start + ks)? != *key
            || u32_at(body, start + ks)? as usize != ordinal
        {
            return None;
        }
        next = u64::from(row.offset) + u64::from(row.size);
    }
    (next == body.len() as u64).then(|| {
        TableIndex::from_rows(
            IndexForm::Installed,
            ks,
            cs,
            rows.into_iter().map(|(_, row)| row).collect(),
        )
    })
}
