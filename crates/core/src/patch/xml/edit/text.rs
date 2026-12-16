//! Text helpers that find line boundaries and escape values for XML edits.

/// Leading whitespace of the line `pos` is on.
pub(super) fn indent(text: &str, pos: usize) -> &str {
    let line = text[..pos].rfind('\n').map_or(0, |i| i + 1);
    let rest = &text[line..pos];
    &rest[..rest.len() - rest.trim_start().len()]
}

/// Start of the line `pos` is on, after a byte-order mark (which stays).
pub(super) fn line_start(text: &str, pos: usize) -> usize {
    let start = text[..pos].rfind('\n').map_or(0, |i| i + 1);
    match text[start..].starts_with('\u{feff}') {
        true => start + '\u{feff}'.len_utf8(),
        false => start,
    }
}

/// Widens `start..end` to whole lines when nothing else is on them.
pub(super) fn whole_lines(text: &str, start: usize, end: usize) -> (usize, usize) {
    let first = line_start(text, start);
    let line_end = text[end..].find('\n').map_or(text.len(), |i| end + i + 1);
    let alone = text[first..start].trim().is_empty() && text[end..line_end].trim().is_empty();
    match alone {
        true => (first, line_end),
        false => (start, end),
    }
}

/// The file's line ending (the game's XML mostly uses CRLF).
pub fn eol(text: &str) -> &'static str {
    match text.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    }
}

/// Escapes a value for a double-quoted attribute.
pub(super) fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}
