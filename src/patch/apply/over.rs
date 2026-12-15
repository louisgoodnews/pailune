//! Applies a patch over the text it targets.

use super::super::{ApplyReport, Edit, FilePatch};
use super::Frame;
use super::Resolved;
use super::describe;
use super::header::rewritten_index;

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
        let verdict = match (at, &change.edit) {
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
                let span = original.as_ref().map_or(patched.len(), Vec::len);
                match at.checked_add(span).and_then(|end| data.get(at..end)) {
                    None => Err("offset beyond the end of the file".into()),
                    Some(now) if now == patched.as_slice() => Ok(true),
                    Some(now) if original.as_ref().is_none_or(|o| o.as_slice() == now) => Ok(false),
                    Some(_)
                        if original.as_ref().is_some_and(|o| {
                            reference.and_then(|r| r.get(at..at + span)) == Some(o.as_slice())
                        }) =>
                    {
                        Ok(false)
                    }
                    Some(_) => Err("original bytes do not match (different game version?)".into()),
                }
            }
        };
        match verdict {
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
