//! Resolves an index selector on a list field into the byte span of one element.

use super::names::{Segment, same_name};
use super::target::{TargetSpan, resolve_target_spans};
use crate::tables::Field;

/// The end of the list element that starts at `start`: a struct element, or a scalar of the list's shape.
fn element_end(field: &Field, payload: &[u8], start: usize) -> Result<usize, String> {
    if field.shape == "list:struct" {
        return struct_element_end(field, payload, start);
    }
    let elem_shape = field.shape.strip_prefix("list:").unwrap_or("4");
    crate::tables::skip(elem_shape, payload, start)
        .ok_or_else(|| "failed to skip list element".to_string())
}

/// The target of element `idx` when it is the wanted one. A struct element is always resolved; a
/// scalar is a target only when the selector ends there. `None` when the element is not wanted, or
/// is not a target.
fn wanted_target<'a>(
    field: &'a Field,
    segments: &[Segment],
    payload: &[u8],
    elem: (usize, usize),
    label: &str,
    idx: usize,
    wanted_idx: usize,
) -> Option<Result<Vec<TargetSpan<'a>>, String>> {
    if idx != wanted_idx {
        return None;
    }
    if field.shape == "list:struct" {
        return Some(struct_target(field, segments, payload, elem, label, idx));
    }
    (segments.len() == 1).then(|| {
        Ok(vec![TargetSpan {
            field,
            start: elem.0,
            end: elem.1,
            label: format!("{label}[{idx}]"),
        }])
    })
}

/// The end of a struct list element that starts at `start`: its subfields follow each other.
pub(super) fn struct_element_end(
    field: &Field,
    payload: &[u8],
    start: usize,
) -> Result<usize, String> {
    let mut end = start;
    for sub in &field.subfields {
        end =
            crate::tables::skip_field(sub, payload, end).ok_or("failed to skip struct subfield")?;
    }
    Ok(end)
}

/// The target of index `idx` of a struct list element at `elem`: the element itself when the
/// selector ends there, else the named subfield of the element.
fn struct_target<'a>(
    field: &'a Field,
    segments: &[Segment],
    payload: &[u8],
    elem: (usize, usize),
    label: &str,
    idx: usize,
) -> Result<Vec<TargetSpan<'a>>, String> {
    let (elem_start, elem_end) = elem;
    if segments.len() == 1 {
        return Ok(vec![TargetSpan {
            field,
            start: elem_start,
            end: elem_end,
            label: format!("{label}[{idx}]"),
        }]);
    }
    let next_seg = &segments[1];
    let mut sub_pos = elem_start;
    for sub in &field.subfields {
        let sub_end = crate::tables::skip_field(sub, payload, sub_pos)
            .ok_or("failed to skip struct subfield")?;
        if same_name(&sub.name, &next_seg.field_name) {
            return resolve_target_spans(
                sub,
                (sub_pos, sub_end),
                payload,
                &segments[1..],
                &format!("{label}[{idx}].{}", sub.name),
            );
        }
        sub_pos = sub_end;
    }
    Err(format!(
        "{}: subfield not found in struct element of {}",
        next_seg.field_name, field.name
    ))
}

/// The byte spans an index selector such as `[2]` selects: the element at that
/// index of a list field, or the named subfield of that struct element.
pub(super) fn index_targets<'a>(
    field: &'a Field,
    span: (usize, usize),
    payload: &[u8],
    segments: &[Segment],
    label: &str,
    wanted_idx: &usize,
) -> std::result::Result<Vec<TargetSpan<'a>>, String> {
    if !field.shape.starts_with("list") {
        return Err(format!(
            "{}: indexing only valid on list fields",
            field.name
        ));
    }
    let count = crate::tables::u32_at(payload, span.0).ok_or("truncated list")?;
    if *wanted_idx >= count {
        return Ok(Vec::new());
    }
    let mut pos = span.0 + 4;
    for idx in 0..count {
        let elem_end = element_end(field, payload, pos)?;
        if let Some(found) = wanted_target(
            field,
            segments,
            payload,
            (pos, elem_end),
            label,
            idx,
            *wanted_idx,
        ) {
            return found;
        }
        pos = elem_end;
    }
    Ok(Vec::new())
}
