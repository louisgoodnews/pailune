//! The legacy index form: `count` then `count × (key + u32 offset)`, with the
//! name carried in the body record.

use super::{COUNT_WIDTHS, IndexForm, Row, TableIndex, count_at, u32_at};

/// The legacy form: the header must tile exactly by count and key size, and
/// the offsets must start at 0.
pub(super) fn parse_legacy(header: &[u8]) -> Option<TableIndex> {
    COUNT_WIDTHS
        .iter()
        .flat_map(|&cs| [4usize, 2, 8, 12].iter().map(move |&ks| (cs, ks)))
        .find_map(|(cs, ks)| {
            let n = count_at(header, cs)?;
            (n > 0 && header.len() == cs + n * (ks + 4)).then_some(())?;
            let rows: Vec<Row> = (0..n)
                .filter_map(|i| {
                    let offset_at = cs + i * (ks + 4) + ks;
                    Some(Row {
                        offset: u32_at(header, offset_at)?,
                        offset_at,
                        size: 0,
                        size_at: None,
                        name: String::new(),
                    })
                })
                .collect();
            let index = TableIndex::from_rows(IndexForm::Legacy, ks, cs, rows);
            (index.offsets.first() == Some(&0)).then_some(index)
        })
}
