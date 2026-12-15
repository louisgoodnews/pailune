//! Formats and parses the numbers and bytes of the document.

use serde_json::Value;

/// The document pretty-printed (two spaces, key order kept, final newline).
pub fn pretty(root: &Value) -> String {
    serde_json::to_string_pretty(root).unwrap_or_default() + "\n"
}

/// Bytes as lower-case hex without separators.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A 1, 2, 4 or 8-byte string as a little-endian integer: signed when the
/// top bit is set and the value is small enough to be meant as negative.
pub fn number(bytes: &[u8]) -> Option<i128> {
    if !matches!(bytes.len(), 1 | 2 | 4 | 8) {
        return None;
    }
    let mut le = [0u8; 8];
    le[..bytes.len()].copy_from_slice(bytes);
    let raw = u64::from_le_bytes(le);
    let bits = bytes.len() as u32 * 8;
    let negative = bits > 8 && raw >> (bits - 1) == 1;
    Some(match negative {
        true => raw as i128 - (1i128 << bits),
        false => raw as i128,
    })
}

/// `value` as `len` little-endian bytes, if it fits (signed or unsigned).
pub fn number_bytes(value: i128, len: usize) -> Option<Vec<u8>> {
    let bits = u32::try_from(len * 8)
        .ok()
        .filter(|b| matches!(b, 8 | 16 | 32 | 64))?;
    let fits = value >= -(1i128 << (bits - 1)) && value < (1i128 << bits);
    let raw = value.rem_euclid(1i128 << bits) as u64;
    fits.then(|| raw.to_le_bytes()[..len].to_vec())
}
