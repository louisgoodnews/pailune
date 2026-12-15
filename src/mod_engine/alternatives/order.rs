//! The natural sort order for mod names, so that numbers sort by value.

/// Orders names with numbers by value: `2x` before `10x`.
pub fn natural_key(name: &str) -> Vec<(String, u64)> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut digits = String::new();
    for c in name.to_lowercase().chars().chain(std::iter::once('\0')) {
        match c.is_ascii_digit() {
            true => digits.push(c),
            false => {
                if !digits.is_empty() {
                    let value = digits.parse().unwrap_or(u64::MAX);
                    parts.push((std::mem::take(&mut text), value));
                    digits.clear();
                }
                text.push(c);
            }
        }
    }
    parts.push((text, 0));
    parts
}
