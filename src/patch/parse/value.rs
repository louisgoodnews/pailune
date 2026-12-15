//! Parses the values of a patch: hex bytes, offsets and the invalid-value error.

use crate::error::{PailuneError, Result};
use serde_json::Value;

/// Shorthand for an invalid-input error.
pub(super) fn invalid(what: String) -> PailuneError {
    PailuneError::Invalid(what)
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
