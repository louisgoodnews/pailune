//! Resolves a field path into the byte spans it selects inside one record payload.

use super::index::index_targets;
use super::names::{Segment, Selector, same_name};
use super::wildcard::wildcard_targets;
use crate::tables::Field;

/// One byte span a field path selects: the field, its span, and a label that
/// names it in the change.
pub(super) struct TargetSpan<'a> {
    pub(super) field: &'a Field,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) label: String,
}

/// Finds the byte spans that a field path selects inside one field's span.
pub(super) fn resolve_target_spans<'a>(
    field: &'a Field,
    span: (usize, usize),
    payload: &[u8],
    segments: &[Segment],
    label: &str,
) -> std::result::Result<Vec<TargetSpan<'a>>, String> {
    if segments.is_empty() {
        return Ok(vec![TargetSpan {
            field,
            start: span.0,
            end: span.1,
            label: label.to_string(),
        }]);
    }

    let seg = &segments[0];
    match &seg.selector {
        Selector::None => {
            if segments.len() == 1 && same_name(&field.name, &seg.field_name) {
                return Ok(vec![TargetSpan {
                    field,
                    start: span.0,
                    end: span.1,
                    label: format!("{label}.{}", field.name),
                }]);
            }
            // Navigate down into subfields
            let mut pos = span.0;
            for sub in &field.subfields {
                let sub_end = crate::tables::skip_field(sub, payload, pos)
                    .ok_or_else(|| format!("{}: failed to skip subfield in struct", sub.name))?;
                if same_name(&sub.name, &seg.field_name) {
                    return resolve_target_spans(
                        sub,
                        (pos, sub_end),
                        payload,
                        &segments[1..],
                        &format!("{label}.{}", sub.name),
                    );
                }
                pos = sub_end;
            }
            Err(format!(
                "{}: subfield not found in {}",
                seg.field_name, field.name
            ))
        }
        Selector::Wildcard => wildcard_targets(field, span, payload, segments, label),
        Selector::Index(wanted_idx) => {
            index_targets(field, span, payload, segments, label, wanted_idx)
        }
    }
}
