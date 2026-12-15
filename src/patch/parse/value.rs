//! Parses the values of a patch: hex bytes, offsets and the invalid-value error.

use super::text;
use crate::error::{PailuneError, Result};
use serde_json::Value;

/// Shorthand for an invalid-input error.
pub(super) fn invalid(what: String) -> PailuneError {
    PailuneError::Invalid(what)
}

/// Hex bytes, tolerating spaces and a `0x` prefix.
pub fn hex_bytes(text: &str) -> Result<Vec<u8>> {
    let clean: String = text
        .trim()
        .trim_start_matches("0x")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if !clean.len().is_multiple_of(2) || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(invalid(format!("not a hex byte string: {text:?}")));
    }
    Ok((0..clean.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).unwrap_or(0))
        .collect())
}

/// Offsets: integers, `0x…` hex, decimal strings, or bare hex with a–f.
pub fn offset(value: &Value) -> Result<u64> {
    let bad = || invalid(format!("not an offset: {value}"));
    match value {
        Value::Number(n) => n.as_u64().ok_or_else(bad),
        Value::String(s) => {
            let s = s.trim();
            match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                Some(hex) => u64::from_str_radix(hex, 16).map_err(|_| bad()),
                None if s.chars().all(|c| c.is_ascii_digit()) => s.parse().map_err(|_| bad()),
                None => u64::from_str_radix(s, 16).map_err(|_| bad()),
            }
        }
        _ => Err(bad()),
    }
}
