//! Resolves a `[*]` wildcard on a list field into the byte spans it selects.

use super::index::struct_element_end;
use super::names::{Segment, same_name};
use super::target::{TargetSpan, resolve_target_spans};
use crate::tables::Field;

/// The byte spans a `[*]` wildcard selects: every element of a list field, or
/// the named subfield of each struct element.
pub(super) fn wildcard_targets<'a>(
    field: &'a Field,
    span: (usize, usize),
    payload: &[u8],
    segments: &[Segment],
    label: &str,
) -> std::result::Result<Vec<TargetSpan<'a>>, String> {
    if !field.shape.starts_with("list") {
        return Err(format!(
            "{}: wildcard [*] only valid on list fields",
            field.name
        ));
    }
    let count = crate::tables::u32_at(payload, span.0).ok_or("truncated list")?;
    let mut pos = span.0 + 4;
    let mut results = Vec::new();
    for idx in 0..count {
        let (next, found) = element_targets(field, segments, payload, pos, label, idx)?;
        results.extend(found);
        pos = next;
    }
    Ok(results)
}

/// The wildcard targets of the list element `idx` that starts at `pos`, and the position after it.
fn element_targets<'a>(
    field: &'a Field,
    segments: &[Segment],
    payload: &[u8],
    pos: usize,
    label: &str,
    idx: usize,
) -> std::result::Result<(usize, Vec<TargetSpan<'a>>), String> {
    if field.shape != "list:struct" {
        let elem_shape = field.shape.strip_prefix("list:").unwrap_or("4");
        let end =
            crate::tables::skip(elem_shape, payload, pos).ok_or("failed to skip list element")?;
        let found = match segments.len() {
            1 => vec![TargetSpan {
                field,
                start: pos,
                end,
                label: format!("{label}[{idx}]"),
            }],
            _ => Vec::new(),
        };
        return Ok((end, found));
    }
    if segments.len() == 1 {
        let end = struct_element_end(field, payload, pos)?;
        let span = TargetSpan {
            field,
            start: pos,
            end,
            label: format!("{label}[{idx}]"),
        };
        return Ok((end, vec![span]));
    }
    let next_seg = &segments[1];
    let (mut found, mut matched, mut sub_pos) = (Vec::new(), false, pos);
    for sub in &field.subfields {
        let sub_end = crate::tables::skip_field(sub, payload, sub_pos)
            .ok_or("failed to skip struct subfield")?;
        if same_name(&sub.name, &next_seg.field_name) {
            let label = format!("{label}[{idx}].{}", sub.name);
            found.extend(resolve_target_spans(
                sub,
                (sub_pos, sub_end),
                payload,
                &segments[1..],
                &label,
            )?);
            matched = true;
        }
        sub_pos = sub_end;
    }
    if !matched {
        return Err(format!(
            "{}: subfield not found in struct elements of {}",
            next_seg.field_name, field.name
        ));
    }
    Ok((sub_pos, found))
}
