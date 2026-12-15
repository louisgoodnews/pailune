//! Reads tags of the XML: where they end, their attributes and their closing tags.

use super::Attr;
use super::Element;

/// Position of `needle` at or after `from`, or the end of `text`.
pub(super) fn find(text: &str, from: usize, needle: &str) -> usize {
    text[from..].find(needle).map_or(text.len(), |i| from + i)
}

/// Position of the `>` closing the tag at `from`, ignoring `>` inside
/// quoted attribute values (or the end of `text`).
pub(super) fn tag_end(text: &str, from: usize) -> usize {
    let mut quote = None;
    text.as_bytes()[from..]
        .iter()
        .position(|b| match (quote, *b) {
            (None, b'"' | b'\'') => {
                quote = Some(*b);
                false
            }
            (Some(q), b) if b == q => {
                quote = None;
                false
            }
            (None, b'>') => true,
            _ => false,
        })
        .map_or(text.len(), |p| from + p)
}

/// Parses the attributes inside a start tag (`inner` begins at `offset`).
pub(super) fn attributes(inner: &str, offset: usize) -> Vec<Attr> {
    let bytes = inner.as_bytes();
    let mut attrs = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let ws = i;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = &inner[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let skip = if name.is_empty() {
            inner[i..].chars().next().map_or(1, char::len_utf8)
        } else {
            0
        };
        if name.is_empty() || i >= bytes.len() || bytes[i] != b'=' {
            // A name without value: the next attribute starts here. Nothing
            // consumed: skip one whole character (never split a UTF-8 one).
            i += skip;
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let Some(&quote) = bytes.get(i).filter(|q| **q == b'"' || **q == b'\'') else {
            continue;
        };
        let value_start = i + 1;
        let value_end = inner[value_start..]
            .find(quote as char)
            .map_or(inner.len(), |e| value_start + e);
        attrs.push(Attr {
            name: name.to_string(),
            value: inner[value_start..value_end].to_string(),
            span: (offset + ws, offset + (value_end + 1).min(inner.len())),
            value_span: (offset + value_start, offset + value_end),
        });
        i = value_end + 1;
    }
    attrs
}

/// Closes the innermost element at `close_start..end` and attaches it.
pub(super) fn close(
    stack: &mut Vec<Element>,
    roots: &mut Vec<Element>,
    close_start: usize,
    end: usize,
) {
    if let Some(mut element) = stack.pop() {
        element.close_start = Some(close_start);
        element.end = end;
        match stack.last_mut() {
            Some(parent) => parent.children.push(element),
            None => roots.push(element),
        }
    }
}

/// HTML elements that never have a close tag.
pub(super) const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];
