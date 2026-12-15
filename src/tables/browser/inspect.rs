//! Decodes the fields of one inspected record, using the table's layout when
//! there is one.

use super::types::{DecodedField, InspectedRecord};
use crate::tables::Field;
use crate::tables::{Record, spans, table as lookup_layout, value};

/// The text shown for one field's bytes: a string as it is, other values as JSON, and the hex when
/// the bytes do not decode.
fn field_text(field: &Field, bytes: &[u8]) -> String {
    value::decode(field, bytes)
        .map(|v| match v {
            serde_json::Value::String(s) => s,
            other => other.to_string(),
        })
        .unwrap_or_else(|_| crate::patch::document::hex(bytes))
}

/// Decodes fields of a single record using the table layout (if any).
pub fn inspect_record(stem: &str, record: &Record, body: &[u8]) -> InspectedRecord {
    let payload = match body.get(record.payload..record.end) {
        Some(p) => p,
        None => &[],
    };
    let raw_hex = crate::patch::document::hex(payload);
    let mut fields = Vec::new();

    if let Some(table) = lookup_layout(stem)
        && let Some(spans) = spans(table, payload)
    {
        let located = table
            .fields
            .iter()
            .zip(&spans)
            .filter(|&(_, &(start, end))| end <= payload.len() && start <= end);
        for (field, &(start, end)) in located {
            let field_bytes = &payload[start..end];
            fields.push(DecodedField {
                name: field.name.clone(),
                offset: start,
                shape: field.shape.clone(),
                meaning: field.meaning.clone(),
                value: field_text(field, field_bytes),
                raw_hex: crate::patch::document::hex(field_bytes),
                editable: field.editable(table.has_unique_shape(field)),
            });
        }
    }

    InspectedRecord {
        key: record.key,
        name: record.name.clone(),
        payload_size: payload.len(),
        fields,
        raw_hex,
    }
}
