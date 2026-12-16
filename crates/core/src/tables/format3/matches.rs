//! Matches records against the predicates of a format-3 `match` clause.

use super::names::same_name;
use crate::tables::Table;
use serde_json::Value;

/// Whether an actual field value satisfies an expected value; an expected array
/// matches when any of its items does.
fn value_matches(actual: &Value, expected: &Value) -> bool {
    if actual == expected {
        return true;
    }
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => {
            if let (Some(ai), Some(bi)) = (a.as_i64(), b.as_i64()) {
                ai == bi
            } else if let (Some(au), Some(bu)) = (a.as_u64(), b.as_u64()) {
                au == bu
            } else if let (Some(af), Some(bf)) = (a.as_f64(), b.as_f64()) {
                (af - bf).abs() < 1e-6
            } else {
                false
            }
        }
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        (scalar, Value::Array(list)) => list.iter().any(|item| value_matches(scalar, item)),
        _ => false,
    }
}

/// The records of `records` whose fields satisfy every predicate of `pattern`.
pub(super) fn filter_by_matches<'a>(
    layout: &std::result::Result<&Table, String>,
    body: &[u8],
    records: &[&'a crate::tables::Record],
    pattern: &Value,
) -> std::result::Result<Vec<&'a crate::tables::Record>, String> {
    let table = layout.as_ref().map_err(String::clone)?;
    let Value::Object(predicates) = pattern else {
        return Err("match predicate must be a JSON object".into());
    };
    let mut matched = Vec::new();
    for &r in records {
        let payload = &body[r.payload..r.end];
        let spans = crate::tables::spans(table, payload).ok_or("record does not match layout")?;
        if record_matches(table, r, payload, &spans, predicates)? {
            matched.push(r);
        }
    }
    Ok(matched)
}

/// Whether one record satisfies every predicate of a pattern.
fn record_matches(
    table: &Table,
    r: &crate::tables::Record,
    payload: &[u8],
    spans: &[(usize, usize)],
    predicates: &serde_json::Map<String, Value>,
) -> std::result::Result<bool, String> {
    for (field_name, expected) in predicates {
        if !predicate_holds(table, r, payload, spans, field_name, expected)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether one record satisfies one predicate: `key` and `name` (or `entry`) test the record itself,
/// a mapped field is decoded and compared, and an unmapped field of a partial table is searched for
/// in the payload.
fn predicate_holds(
    table: &Table,
    r: &crate::tables::Record,
    payload: &[u8],
    spans: &[(usize, usize)],
    field_name: &str,
    expected: &Value,
) -> std::result::Result<bool, String> {
    if same_name(field_name, "key") {
        return Ok(value_matches(&Value::from(r.key), expected));
    }
    if same_name(field_name, "name") || same_name(field_name, "entry") {
        return Ok(value_matches(&Value::String(r.name.clone()), expected));
    }
    match table
        .fields
        .iter()
        .position(|f| same_name(&f.name, field_name))
    {
        Some(index) => {
            let field = &table.fields[index];
            let (start, end) = spans[index];
            let actual = crate::tables::value::decode(field, &payload[start..end])?;
            Ok(value_matches(&actual, expected))
        }
        None if table.partial => Ok(payload_mentions(payload, expected)),
        None => Err(format!("{field_name}: no such field in {}", table.class)),
    }
}

/// Whether the payload holds one of the expected integers, as a 4- or 8-byte little-endian value.
/// The expected value is one integer, or an array of them.
fn payload_mentions(payload: &[u8], expected: &Value) -> bool {
    let numbers: Vec<u64> = match expected {
        Value::Number(n) => n.as_u64().into_iter().collect(),
        Value::Array(items) => items
            .iter()
            .filter_map(|item| match item {
                Value::Number(n) => n.as_u64(),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    numbers.iter().any(|&val| {
        let b4 = (val as u32).to_le_bytes();
        let b8 = val.to_le_bytes();
        payload.windows(4).any(|w| w == b4) || payload.windows(8).any(|w| w == b8)
    })
}
