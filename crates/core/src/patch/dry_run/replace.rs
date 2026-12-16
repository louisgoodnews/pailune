//! Verifies the inserts and replaces of a patch, and suggests rebases when the original bytes moved.

use super::super::apply::Frame;
use super::super::{Anchor, Change};
use super::Claims;
use super::DryRunStatus;
use super::RebaseSuggestion;
use super::Target;
use super::overlaps;

/// Verifies an insert at `at` of `len` bytes, and claims its span.
pub(super) fn check_insert(
    at: usize,
    len: usize,
    target: &Target,
    occupied: &mut Vec<(usize, usize)>,
) -> DryRunStatus {
    if at > target.data.len() {
        return DryRunStatus::Failed("Offset beyond end of file".into());
    }
    let end = at + len;
    if overlaps(occupied, at, end) {
        return DryRunStatus::Failed("Overlaps an earlier change".into());
    }
    occupied.push((at, end));
    DryRunStatus::Verified
}

/// Verifies a replace: the original bytes must match, and the span must not overlap.
pub(super) fn check_replace(
    frame: &Frame,
    at: usize,
    (index, change): (usize, &Change),
    original: Option<&[u8]>,
    patched: &[u8],
    target: &Target,
    claims: &mut Claims,
) -> DryRunStatus {
    let data = target.data;
    if target.is_table && original.is_some_and(|o| o.len() != patched.len()) && !target.has_header {
        return DryRunStatus::Failed(
            "Changes to data tables without an index must keep their length".into(),
        );
    }

    let span_len = original.map_or(patched.len(), <[u8]>::len);
    let Some(end) = at.checked_add(span_len).filter(|&e| e <= data.len()) else {
        return DryRunStatus::Failed("Offset beyond end of file".into());
    };

    if let Some(orig) = original
        && data.get(at..end) != Some(orig)
    {
        return match rebase_for(&change.anchor, frame, data, orig) {
            Some(sug) => {
                let text = format!(
                    "Original bytes moved to +{} (was +{})",
                    sug.new_offset, sug.old_offset
                );
                claims.rebases.insert(index, sug);
                DryRunStatus::Failed(text)
            }
            None => DryRunStatus::Failed("Original bytes do not match installed game data".into()),
        };
    }

    if overlaps(&claims.occupied, at, end) {
        return DryRunStatus::Failed("Overlaps an earlier change".into());
    }
    claims.occupied.push((at, end));
    DryRunStatus::Verified
}

/// Finds where the original bytes moved to within the anchored record, if they moved.
fn rebase_for(
    anchor: &Anchor,
    frame: &Frame,
    data: &[u8],
    orig: &[u8],
) -> Option<RebaseSuggestion> {
    let Anchor::Entry { name, rel_offset } = anchor else {
        return None;
    };
    let anchors = frame.anchors.as_ref()?;
    let name_at = *anchors.get(name)?;
    let search_end = (name_at + 16384).min(data.len());
    if search_end <= name_at {
        return None;
    }
    let slice = &data[name_at..search_end];
    let pos = slice.windows(orig.len()).position(|w| w == orig)?;
    (pos as u64 != *rel_offset).then(|| RebaseSuggestion {
        entry_name: name.clone(),
        old_offset: *rel_offset,
        new_offset: pos as u64,
    })
}
