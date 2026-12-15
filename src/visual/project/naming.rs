//! Turns a graph title into a folder name that is safe to create on disk.

/// Folder name used when a title has no usable characters.
const FALLBACK_NAME: &str = "untitled";

/// Returns a folder name derived from `title`.
///
/// Letters, digits, spaces, `.`, `-` and `_` are kept. Every other character
/// becomes `_`, so a title cannot add path separators. Leading and trailing
/// spaces and dots are trimmed, so the name is never `.` or `..`. An empty
/// result becomes `untitled`.
pub fn project_folder_name(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == ' ' || c == '.');
    if trimmed.is_empty() {
        FALLBACK_NAME.to_string()
    } else {
        trimmed.to_string()
    }
}
