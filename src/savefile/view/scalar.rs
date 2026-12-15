//! Formats scalar save values and lists of them as text.

/// A scalar by its declared type name and size.
pub fn scalar(type_name: &str, bytes: &[u8]) -> String {
    let int = |signed: bool| -> Option<String> {
        let mut le = [0u8; 8];
        le.get_mut(..bytes.len())?.copy_from_slice(bytes);
        let raw = u64::from_le_bytes(le);
        let bits = bytes.len() as u32 * 8;
        Some(match signed && bits < 64 && raw >> (bits - 1) & 1 == 1 {
            true => format!("{}", raw as i64 - (1i64 << bits)),
            false if signed => format!("{}", raw as i64),
            false => format!("{raw}"),
        })
    };
    let lower = type_name.to_lowercase();
    match (lower.as_str(), bytes.len()) {
        ("bool", 1) => (bytes[0] != 0).to_string(),
        ("float", 4) => f32::from_le_bytes(bytes.try_into().expect("4")).to_string(),
        ("double", 8) => f64::from_le_bytes(bytes.try_into().expect("8")).to_string(),
        (name, 1 | 2 | 4 | 8) if name.starts_with("int") => int(true).unwrap_or_default(),
        (_, 1 | 2 | 4 | 8) => int(false).unwrap_or_default(),
        _ => bytes.iter().map(|b| format!("{b:02x}")).collect(),
    }
}

/// Counted items: text when they look like a string, else a short summary.
pub(super) fn items(type_name: &str, count: u32, data: &[u8]) -> String {
    let printable = !data.is_empty() && data.iter().all(|b| (0x20..0x7f).contains(b));
    match (printable, count as usize == data.len()) {
        (true, true) => format!("\"{}\"", String::from_utf8_lossy(data)),
        _ if count == 0 => "(empty)".into(),
        _ => format!("{count} × {type_name}"),
    }
}
