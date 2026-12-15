//! Decodes field bytes into a JSON value, by the field's meaning, shape and size.

use crate::patch::document::hex;
use crate::tables::Field;
use serde_json::Value;

/// Decodes the subfields that follow each other from `pos` into `obj`, and returns the position
/// after the last one decoded. A subfield that does not fit is skipped.
fn decode_struct(
    subfields: &[Field],
    bytes: &[u8],
    mut pos: usize,
    obj: &mut serde_json::Map<String, Value>,
) -> usize {
    for sub in subfields {
        let sub_end = crate::tables::skip_field(sub, bytes, pos).unwrap_or(pos);
        if sub_end <= bytes.len() && sub_end >= pos {
            let sub_val = decode(sub, &bytes[pos..sub_end])
                .unwrap_or_else(|_| serde_json::json!(hex(&bytes[pos..sub_end])));
            obj.insert(sub.name.clone(), sub_val);
            pos = sub_end;
        }
    }
    pos
}

/// The value of a field without a known meaning: its text when it is a length-prefixed string,
/// else the hex of its bytes.
fn text_or_hex(field: &Field, bytes: &[u8]) -> std::result::Result<Value, String> {
    if field.shape == "str" && bytes.len() >= 4 {
        let len = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
        if 4 + len <= bytes.len() {
            let s = String::from_utf8_lossy(&bytes[4..4 + len]);
            return Ok(Value::String(s.to_string()));
        }
    }
    Ok(serde_json::json!(hex(bytes)))
}

/// Decodes field bytes into a JSON value based on the field's meaning and shape.
pub fn decode(field: &Field, bytes: &[u8]) -> std::result::Result<Value, String> {
    let size = bytes.len();

    if field.shape == "list:struct" && size >= 4 {
        let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
        let mut pos = 4;
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            let mut obj = serde_json::Map::new();
            pos = decode_struct(&field.subfields, bytes, pos, &mut obj);
            items.push(Value::Object(obj));
        }
        return Ok(Value::Array(items));
    }

    if field.shape == "struct" {
        let mut obj = serde_json::Map::new();
        decode_struct(&field.subfields, bytes, 0, &mut obj);
        return Ok(Value::Object(obj));
    }

    match field.meaning.as_str() {
        "bool" if size == 1 => Ok(Value::Bool(bytes[0] != 0)),
        "float" if size == 4 => {
            let arr: [u8; 4] = bytes
                .try_into()
                .map_err(|_| format!("{}: expects 4 bytes for float", field.name))?;
            Ok(serde_json::json!(f32::from_le_bytes(arr)))
        }
        "float" if size == 8 => {
            let arr: [u8; 8] = bytes
                .try_into()
                .map_err(|_| format!("{}: expects 8 bytes for float", field.name))?;
            Ok(serde_json::json!(f64::from_le_bytes(arr)))
        }
        "vec3" if size == 12 => {
            let x = f32::from_le_bytes(bytes[0..4].try_into().unwrap());
            let y = f32::from_le_bytes(bytes[4..8].try_into().unwrap());
            let z = f32::from_le_bytes(bytes[8..12].try_into().unwrap());
            Ok(serde_json::json!([x, y, z]))
        }
        "int" => match size {
            1 => Ok(serde_json::json!(bytes[0] as i8)),
            2 => {
                let arr: [u8; 2] = bytes.try_into().unwrap();
                Ok(serde_json::json!(i16::from_le_bytes(arr)))
            }
            4 => {
                let arr: [u8; 4] = bytes.try_into().unwrap();
                Ok(serde_json::json!(i32::from_le_bytes(arr)))
            }
            8 => {
                let arr: [u8; 8] = bytes.try_into().unwrap();
                Ok(serde_json::json!(i64::from_le_bytes(arr)))
            }
            _ => Ok(serde_json::json!(crate::patch::document::hex(bytes))),
        },
        "ref" | "hash" => match size {
            1 => Ok(serde_json::json!(bytes[0])),
            2 => {
                let arr: [u8; 2] = bytes.try_into().unwrap();
                Ok(serde_json::json!(u16::from_le_bytes(arr)))
            }
            4 => {
                let arr: [u8; 4] = bytes.try_into().unwrap();
                Ok(serde_json::json!(u32::from_le_bytes(arr)))
            }
            8 => {
                let arr: [u8; 8] = bytes.try_into().unwrap();
                Ok(serde_json::json!(u64::from_le_bytes(arr)))
            }
            _ => Ok(serde_json::json!(crate::patch::document::hex(bytes))),
        },
        _ => text_or_hex(field, bytes),
    }
}
