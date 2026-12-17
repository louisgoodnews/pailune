//! Rewrites a table's index after its body changes size.

use super::parse_index;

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
