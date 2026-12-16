//! Applies a patch over the text it targets.

use super::super::{ApplyReport, Edit, FilePatch};
use super::Frame;
use super::Resolved;
use super::describe;
use super::header::rewritten_index;
use super::verdict::verdict;

/// [`apply`] on data that earlier mods may have changed: an `original` that
/// matches `reference` (the unmodded bytes, same length) also counts, so a
/// later mod overrides an earlier one instead of failing — later mods win.
pub fn apply_over(
    data: &mut Vec<u8>,
    patch: &FilePatch,
    header: Option<&[u8]>,
    is_table: bool,
    allow_partial: bool,
    reference: Option<&[u8]>,
) -> ApplyReport {
    let Some(frame) = Frame::of(data, patch, header) else {
        return ApplyReport {
            failed: vec!["signature not found".into()],
            ..ApplyReport::default()
        };
    };
    // Positions match the reference only while no insert moved them.
    let reference = reference.filter(|r| r.len() == data.len());
    let mut report = ApplyReport::default();
    let mut valid: Vec<Resolved> = Vec::new();
    patch.changes.iter().for_each(|change| {
        let at = frame.position(change);
        let outcome = verdict(data.as_slice(), reference, header, is_table, change, at);
        match outcome {
            Ok(true) => report.already += 1,
            Ok(false) => valid.push(Resolved {
                at: at.unwrap_or(0),
                change,
            }),
            Err(reason) => report
                .failed
                .push(format!("{}: {reason}", describe(change, at))),
        }
    });
    // Two changes to the same bytes cannot both be honoured: the later one
    // (in file order) is refused instead of silently overwriting the first.
    let span = |r: &Resolved| match &r.change.edit {
        Edit::Insert { .. } => 0,
        Edit::Replace { original, patched } => original.as_ref().map_or(patched.len(), Vec::len),
    };
    let mut taken: Vec<(usize, usize)> = Vec::new();
    valid.retain(|r| {
        let (start, end) = (r.at, r.at + span(r));
        let clash = taken.iter().any(|(s, e)| match end == start {
            true => *s < start && start < *e,
            false => start < *e && *s < end,
        });
        match clash {
            true => {
                report.failed.push(format!(
                    "{}: overlaps an earlier change",
                    describe(r.change, Some(r.at))
                ));
                false
            }
            false => {
                taken.push((start, end));
                true
            }
        }
    });
    if !report.failed.is_empty() && !allow_partial {
        return ApplyReport {
            applied: 0,
            ..report
        };
    }
    // Highest offset first: size changes never move offsets still to apply.
    valid.sort_by_key(|r| std::cmp::Reverse(r.at));
    // The index is rewritten before any edit lands, so a refusal leaves the body as it was.
    let rewritten = match rewritten_index(header.filter(|_| is_table), data, &valid, is_table) {
        Ok(rewritten) => rewritten,
        Err(why) => {
            report.failed.push(why);
            return ApplyReport {
                applied: 0,
                ..report
            };
        }
    };
    valid.iter().for_each(|r| match &r.change.edit {
        Edit::Insert { bytes } => drop(data.splice(r.at..r.at, bytes.iter().copied())),
        Edit::Replace { original, patched } => {
            let span = original.as_ref().map_or(patched.len(), Vec::len);
            drop(data.splice(r.at..r.at + span, patched.iter().copied()));
        }
    });
    ApplyReport {
        applied: valid.len(),
        rewritten_header: rewritten,
        ..report
    }
}
