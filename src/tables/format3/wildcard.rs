//! Resolves a `[*]` wildcard on a list field into the byte spans it selects.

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
        if field.shape == "list:struct" {
            let elem_start = pos;
            if segments.len() == 1 {
                let mut elem_end = elem_start;
                for sub in &field.subfields {
                    elem_end = crate::tables::skip_field(sub, payload, elem_end)
                        .ok_or("failed to skip struct subfield")?;
                }
                pos = elem_end;
                results.push(TargetSpan {
                    field,
                    start: elem_start,
                    end: elem_end,
                    label: format!("{label}[{idx}]"),
                });
            } else {
                let next_seg = &segments[1];
                let mut sub_pos = elem_start;
                let mut matched = false;
                for sub in &field.subfields {
                    let sub_end = crate::tables::skip_field(sub, payload, sub_pos)
                        .ok_or("failed to skip struct subfield")?;
                    if same_name(&sub.name, &next_seg.field_name) {
                        let sub_targets = resolve_target_spans(
                            sub,
                            (sub_pos, sub_end),
                            payload,
                            &segments[1..],
                            &format!("{label}[{idx}].{}", sub.name),
                        )?;
                        results.extend(sub_targets);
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
                pos = sub_pos;
            }
        } else {
            let elem_shape = field.shape.strip_prefix("list:").unwrap_or("4");
            let elem_end = crate::tables::skip(elem_shape, payload, pos)
                .ok_or("failed to skip list element")?;
            if segments.len() == 1 {
                results.push(TargetSpan {
                    field,
                    start: pos,
                    end: elem_end,
                    label: format!("{label}[{idx}]"),
                });
            }
            pos = elem_end;
        }
    }
    Ok(results)
}
