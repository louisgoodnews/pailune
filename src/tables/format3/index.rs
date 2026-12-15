//! Resolves an index selector on a list field into the byte span of one element.

use super::names::{Segment, same_name};
use super::target::{TargetSpan, resolve_target_spans};
use crate::tables::Field;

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
        if field.shape == "list:struct" {
            let elem_start = pos;
            let mut elem_end = elem_start;
            for sub in &field.subfields {
                elem_end = crate::tables::skip_field(sub, payload, elem_end)
                    .ok_or("failed to skip struct subfield")?;
            }
            pos = elem_end;
            if idx == *wanted_idx {
                if segments.len() == 1 {
                    return Ok(vec![TargetSpan {
                        field,
                        start: elem_start,
                        end: elem_end,
                        label: format!("{label}[{idx}]"),
                    }]);
                } else {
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
                    return Err(format!(
                        "{}: subfield not found in struct element of {}",
                        next_seg.field_name, field.name
                    ));
                }
            }
        } else {
            let elem_shape = field.shape.strip_prefix("list:").unwrap_or("4");
            let elem_end = crate::tables::skip(elem_shape, payload, pos)
                .ok_or("failed to skip list element")?;
            if idx == *wanted_idx && segments.len() == 1 {
                return Ok(vec![TargetSpan {
                    field,
                    start: pos,
                    end: elem_end,
                    label: format!("{label}[{idx}]"),
                }]);
            }
            pos = elem_end;
        }
    }
    Ok(Vec::new())
}
