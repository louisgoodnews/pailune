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
    'record: for &r in records {
        let payload = &body[r.payload..r.end];
        let spans = crate::tables::spans(table, payload).ok_or("record does not match layout")?;
        for (field_name, expected) in predicates {
            if same_name(field_name, "key") {
                if !value_matches(&Value::from(r.key), expected) {
                    continue 'record;
                }
                continue;
            }
            if same_name(field_name, "name") || same_name(field_name, "entry") {
                if !value_matches(&Value::String(r.name.clone()), expected) {
                    continue 'record;
                }
                continue;
            }
            let maybe_idx = table
                .fields
                .iter()
                .position(|f| same_name(&f.name, field_name));
            if let Some(index) = maybe_idx {
                let field = &table.fields[index];
                let (start, end) = spans[index];
                let actual = crate::tables::value::decode(field, &payload[start..end])?;
                if !value_matches(&actual, expected) {
                    continue 'record;
                }
            } else if table.partial {
                // Heuristic search for partial tables when filtering by unmapped fields:
                // Check if any expected integer values exist in the payload
                let mut found_value = false;
                match expected {
                    Value::Number(n) => {
                        if let Some(val) = n.as_u64() {
                            let b4 = (val as u32).to_le_bytes();
                            let b8 = val.to_le_bytes();
                            if payload.windows(4).any(|w| w == b4)
                                || payload.windows(8).any(|w| w == b8)
                            {
                                found_value = true;
                            }
                        }
                    }
                    Value::Array(items) => {
                        for item in items {
                            if let Value::Number(n) = item
                                && let Some(val) = n.as_u64()
                            {
                                let b4 = (val as u32).to_le_bytes();
                                let b8 = val.to_le_bytes();
                                if payload.windows(4).any(|w| w == b4)
                                    || payload.windows(8).any(|w| w == b8)
                                {
                                    found_value = true;
                                    break;
                                }
                            }
                        }
                    }
                    _ => {}
                }
                if !found_value {
                    continue 'record;
                }
            } else {
                return Err(format!("{field_name}: no such field in {}", table.class));
            }
        }
        matched.push(r);
    }
    Ok(matched)
}
