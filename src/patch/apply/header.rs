//! Rewrites a table's index for the size changes one patch makes to its body.

use super::super::Edit;
use super::frame::Resolved;

/// The index rewritten for the size changes of `valid`, or `None` when the
/// table has no size change. Errors when the index cannot follow the body.
///
/// The index is rewritten against the body as it is before any edit lands, so
/// a size change whose index cannot be rewritten is refused whole.
pub(super) fn rewritten_index(
    header: Option<&[u8]>,
    body: &[u8],
    valid: &[Resolved],
    is_table: bool,
) -> Result<Option<Vec<u8>>, String> {
    let shifts: Vec<(usize, i64)> = valid
        .iter()
        .filter(|_| is_table)
        .filter_map(|r| match &r.change.edit {
            Edit::Insert { bytes } => Some((r.at, bytes.len() as i64)),
            Edit::Replace { original, patched } => {
                let span = original.as_ref().map_or(patched.len(), Vec::len);
                (span != patched.len()).then_some((r.at, patched.len() as i64 - span as i64))
            }
        })
        .collect();
    match header.filter(|_| !shifts.is_empty()) {
        None => Ok(None),
        Some(h) => crate::patch::table::rewrite_index(h, body, &shifts)
            .map(Some)
            .ok_or_else(|| {
                "the table index cannot be rewritten, so size-changing edits are refused".into()
            }),
    }
}
