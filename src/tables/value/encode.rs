//! Encodes a format-3 `new` value into the bytes of a fixed-size field.

use crate::tables::Field;
use serde_json::Value;

/// Bytes of a list field: a 4-byte count, then each item encoded as an element of the list's shape.
/// An empty list is a count of zero.
fn encode_list(field: &Field, items: &[Value]) -> std::result::Result<Vec<u8>, String> {
    if items.is_empty() {
        return Ok(vec![0u8; 4]);
    }
    let elem_shape = field.shape.strip_prefix("list:").unwrap_or("4");
    let elem_size: usize = match elem_shape {
        "1" => 1,
        "2" => 2,
        "4" => 4,
        "8" => 8,
        _ => {
            return Err(format!(
                "{}: unsupported list element shape {elem_shape}",
                field.name
            ));
        }
    };
    let mut out = Vec::with_capacity(4 + items.len() * elem_size);
    out.extend_from_slice(&(items.len() as u32).to_le_bytes());
    for item in items {
        let dummy_field = Field {
            name: field.name.clone(),
            shape: format!("fixed:{elem_size}"),
            meaning: if field.meaning == "list" {
                "int".into()
            } else {
                field.meaning.clone()
            },
            offset: "proven".into(),
            name_certain: true,
            subfields: Vec::new(),
        };
        out.extend_from_slice(&encode(&dummy_field, elem_size, item)?);
    }
    Ok(out)
}

/// Bytes of `new` for a fixed or list field of `size` bytes.
pub fn encode(field: &Field, size: usize, new: &Value) -> std::result::Result<Vec<u8>, String> {
    let bad = |what: &str| Err(format!("{}: {what}", field.name));

    if field.shape.starts_with("list") {
        return match new {
            Value::Null => Ok(vec![0u8; 4]),
            Value::Array(items) => encode_list(field, items),
            _ => bad("expects a JSON array for list field"),
        };
    }

    // Shipped layouts only have 1-8 byte scalars (and 12-byte vec3); anything else is refused.
    if (!((1..=8).contains(&size) || (field.meaning == "vec3" && size == 12)))
        || (field.meaning == "bool" && size != 1)
    {
        return bad(&format!("unsupported field size {size}"));
    }
    let int = |v: i128| -> std::result::Result<Vec<u8>, String> {
        let bits = size as u32 * 8;
        let (min, max) = (-(1i128 << (bits - 1)), (1i128 << bits) - 1);
        match (min..=max).contains(&v) {
            true => Ok(v.to_le_bytes()[..size].to_vec()),
            false => Err(format!(
                "{}: {v} does not fit in {size} byte(s)",
                field.name
            )),
        }
    };
    match (field.meaning.as_str(), new) {
        ("bool", Value::Bool(b)) => Ok(vec![u8::from(*b)]),
        ("bool", Value::Number(n)) if n.as_u64().is_some_and(|v| v <= 1) => {
            Ok(vec![n.as_u64().unwrap_or(0) as u8])
        }
        ("float", Value::Number(n)) if size == 4 => {
            Ok((n.as_f64().unwrap_or(0.0) as f32).to_le_bytes().to_vec())
        }
        ("float", Value::Number(n)) if size == 8 => {
            Ok(n.as_f64().unwrap_or(0.0).to_le_bytes().to_vec())
        }
        ("vec3", Value::Array(xs)) if xs.len() == 3 && size == 12 => Ok(xs
            .iter()
            .flat_map(|x| (x.as_f64().unwrap_or(0.0) as f32).to_le_bytes())
            .collect()),
        ("int" | "ref" | "hash", Value::Number(n)) => match n
            .as_i64()
            .map(i128::from)
            .or_else(|| n.as_u64().map(i128::from))
        {
            Some(v) => int(v),
            None => bad("expects a whole number"),
        },
        (_, Value::String(hex)) => match crate::patch::parse::hex_bytes(hex) {
            Ok(bytes) if bytes.len() == size => Ok(bytes),
            _ => bad(&format!("expects {size} byte(s) as hex")),
        },
        (meaning, _) => bad(&format!("unsupported value for a {meaning} field")),
    }
}
