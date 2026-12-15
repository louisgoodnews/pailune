//! Parses the value of an edit, and the helpers that check its input.

use super::super::body;
use crate::error::{PailuneError, Result};
use sha2::Sha256;

/// The error for an edit value that is not valid for its field.
pub(super) fn invalid(what: String) -> PailuneError {
    PailuneError::Invalid(what)
}

/// The bytes of `text` as a value of `type_name` with `size` bytes — the
/// inverse of [`super::super::view::scalar`]. Integers are range-checked.
pub fn parse_value(type_name: &str, size: usize, text: &str) -> Result<Vec<u8>> {
    let text = text.trim();
    let lower = type_name.to_lowercase();
    let bad = || invalid(format!("\"{text}\" is not a valid {type_name}"));
    match (lower.as_str(), size) {
        ("bool", 1) => match text.to_lowercase().as_str() {
            "true" | "1" => Ok(vec![1]),
            "false" | "0" => Ok(vec![0]),
            _ => Err(bad()),
        },
        ("float", 4) => text
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .map(|v| v.to_le_bytes().to_vec())
            .ok_or_else(bad),
        ("double", 8) => text
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(|v| v.to_le_bytes().to_vec())
            .ok_or_else(bad),
        (name, 1 | 2 | 4 | 8) => {
            let value: i128 = text.parse().map_err(|_| bad())?;
            let bits = size as u32 * 8;
            let (min, max) = match name.starts_with("int") {
                true => (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1),
                false => (0, (1i128 << bits) - 1),
            };
            if !(min..=max).contains(&value) {
                return Err(invalid(format!(
                    "{value} does not fit a {type_name} ({min} … {max})"
                )));
            }
            Ok(value.to_le_bytes()[..size].to_vec())
        }
        _ => crate::patch::parse::hex_bytes(text)
            .ok()
            .filter(|b| b.len() == size)
            .ok_or_else(|| invalid(format!("enter {size} bytes as hex"))),
    }
}

/// A fresh nonce for a rewritten save, derived from the old one and the
/// new content (no randomness source needed; never reused for other data).
pub(super) fn nonce(old: &[u8; 16], body: &[u8]) -> [u8; 16] {
    let digest = Sha256::new()
        .chain_update(old)
        .chain_update(body)
        .finalize();
    digest[..16].try_into().expect("16 bytes")
}
