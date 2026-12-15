//! The verdict on each change of a patch: already applied, still to apply, or refused, with the reason.

use super::super::{Change, Edit};

/// The verdict for one change: `Ok(true)` when it is already applied, `Ok(false)` when it still
/// applies, and an error with the reason when it cannot.
pub(super) fn verdict(
    data: &[u8],
    reference: Option<&[u8]>,
    header: Option<&[u8]>,
    is_table: bool,
    change: &Change,
    at: Option<usize>,
) -> Result<bool, String> {
    match (at, &change.edit) {
        (None, _) => Err("entry not found in the table".to_string()),
        (Some(_), Edit::Insert { .. }) if is_table => {
            Err("inserts into data tables are not supported".into())
        }
        (Some(at), Edit::Insert { .. }) if at > data.len() => {
            Err("offset beyond the end of the file".into())
        }
        (Some(_), Edit::Insert { .. }) => Ok(false),
        (
            Some(_),
            Edit::Replace {
                original: Some(o),
                patched,
            },
        ) if is_table && o.len() != patched.len() && header.is_none() => {
            Err("changes to data tables without an index must keep their length".into())
        }
        (Some(at), Edit::Replace { original, patched }) => {
            replace_verdict(data, reference, at, original.as_deref(), patched)
        }
    }
}

/// The verdict for one replacement at `at`: `Ok(true)` when the patched bytes are already there,
/// `Ok(false)` when the original bytes are there or match the unmodded `reference`, else an error.
fn replace_verdict(
    data: &[u8],
    reference: Option<&[u8]>,
    at: usize,
    original: Option<&[u8]>,
    patched: &[u8],
) -> Result<bool, String> {
    let span = original.map_or(patched.len(), <[u8]>::len);
    match at.checked_add(span).and_then(|end| data.get(at..end)) {
        None => Err("offset beyond the end of the file".into()),
        Some(now) if now == patched => Ok(true),
        Some(now) if original.is_none_or(|o| o == now) => Ok(false),
        Some(_)
            if original
                .is_some_and(|o| reference.and_then(|r| r.get(at..at + span)) == Some(o)) =>
        {
            Ok(false)
        }
        Some(_) => Err("original bytes do not match (different game version?)".into()),
    }
}
