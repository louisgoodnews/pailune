//! Turns one format-3 intent into the byte changes it stands for.

use super::names::{parse_segments, same_name};
use super::target::resolve_target_spans;
use crate::formats::change::{Anchor, Change, Edit};
use crate::formats::intent::Intent;
use crate::tables::{Record, Table, spans};
use serde_json::Value;

/// Turns one intent into changes, or explains why it cannot be applied.
/// Raw replaces need only record boundaries; `set` needs a verified
/// layout (`layout` explains why there is none).
pub(crate) fn change(
    layout: &std::result::Result<&Table, String>,
    body: &[u8],
    record: &Record,
    i: &Intent,
) -> std::result::Result<Vec<Change>, String> {
    let payload = &body[record.payload..record.end];
    let at = |offset: usize, original: Vec<u8>, patched: Vec<u8>, label: String| Change {
        anchor: Anchor::Offset((record.payload + offset) as u64),
        edit: Edit::Replace {
            original: Some(original),
            patched,
        },
        label,
    };
    if let (Some(old), Value::String(new)) = (&i.old, &i.new) {
        let (old, new) = (
            crate::formats::hex::hex_bytes(old).map_err(|e| e.to_string())?,
            crate::formats::hex::hex_bytes(new).map_err(|e| e.to_string())?,
        );
        let hits: Vec<usize> = payload
            .windows(old.len().max(1))
            .enumerate()
            .filter(|(_, w)| *w == old.as_slice())
            .map(|(p, _)| p)
            .collect();
        return match (hits.as_slice(), old.len() == new.len()) {
            ([one], true) => Ok(vec![at(
                *one,
                old,
                new,
                format!("{}: raw replace", record.name),
            )]),
            (_, false) => Err("raw replace must keep the length".into()),
            ([], _) => Err(format!("{}: old bytes not found", record.name)),
            _ => Err(format!(
                "{}: old bytes are not unique in the record",
                record.name
            )),
        };
    }
    if i.op != "set" {
        return Err(format!("operation \"{}\" is not supported yet", i.op));
    }
    let table = layout.as_ref().map_err(String::clone)?;
    let name = i.field.as_deref().ok_or("an intent without a field")?;
    let segments = parse_segments(name);
    if segments.is_empty() {
        return Err("an intent without a field".into());
    }
    let top_seg = &segments[0];
    let index = table
        .fields
        .iter()
        .position(|f| same_name(&f.name, &top_seg.field_name))
        .ok_or_else(|| format!("{name}: no such field in {}", table.class))?;
    let top_field = &table.fields[index];
    let spans = spans(table, payload).ok_or("record does not match the layout")?;
    let top_span = spans[index];

    let targets = resolve_target_spans(top_field, top_span, payload, &segments, &record.name)?;

    if targets.is_empty() {
        return Err(format!(
            "{}: field matched no targets in record {}",
            name, record.name
        ));
    }

    let mut changes = Vec::with_capacity(targets.len());
    for t in targets {
        if !t.field.editable(table.has_unique_shape(t.field)) {
            return Err(format!(
                "{}: the layout of this field is not proven yet, so it is not changed",
                t.field.name
            ));
        }
        let bytes = crate::tables::value::encode(t.field, t.end - t.start, &i.new)?;
        changes.push(at(
            t.start,
            payload[t.start..t.end].to_vec(),
            bytes,
            t.label,
        ));
    }
    Ok(changes)
}
