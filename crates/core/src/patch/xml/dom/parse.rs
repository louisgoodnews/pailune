//! Parses XML and HTML into elements.

use super::Element;
use super::VOID;
use super::attributes;
use super::close;
use super::find;
use super::tag_end;

/// Reads the top-level elements of `text`.
pub fn parse(text: &str) -> Vec<Element> {
    parse_with(text, false)
}

/// Like [`parse`], treating HTML void elements as self-closing.
pub fn parse_html(text: &str) -> Vec<Element> {
    parse_with(text, true)
}

/// How many open elements a close tag closes: `</>` (an empty name) closes the innermost one, a
/// named close tag closes up to its match, and none is closed when nothing matches.
fn close_depth(stack: &[Element], name: &str) -> usize {
    match name.is_empty() {
        true => stack.len().min(1),
        false => stack
            .iter()
            .rev()
            .position(|e| e.name == name)
            .map_or(0, |d| d + 1),
    }
}

/// Parses the text into elements, with the given rules for void tags and nesting.
fn parse_with(text: &str, html: bool) -> Vec<Element> {
    let (mut roots, mut stack): (Vec<Element>, Vec<Element>) = (Vec::new(), Vec::new());
    let mut pos = 0;
    while let Some(i) = text[pos..].find('<').map(|i| pos + i) {
        let rest = &text[i..];
        let skip = [
            ("<!--", "-->"),
            ("<![CDATA[", "]]>"),
            ("<?", "?>"),
            ("<!", ">"),
        ]
        .iter()
        .find(|(open, _)| rest.starts_with(open));
        if let Some((_, end)) = skip {
            pos = (find(text, i + 2, end) + end.len()).min(text.len());
            continue;
        }
        let gt = tag_end(text, i);
        let end = (gt + 1).min(text.len());
        if let Some(name) = rest.strip_prefix("</") {
            let name = name[..gt - i - 2].trim();
            // `</>` closes the innermost element; a named close tag closes
            // up to its match (and is ignored if nothing matches).
            let depth = close_depth(&stack, name);
            (0..depth).for_each(|_| close(&mut stack, &mut roots, i, end));
            pos = end;
            continue;
        }
        let body = &text[i + 1..gt];
        let explicit = body.ends_with('/');
        let body = body.trim_end_matches('/');
        let name_len = body.find(|c: char| c.is_whitespace()).unwrap_or(body.len());
        let void = html && VOID.contains(&body[..name_len].to_lowercase().as_str());
        let self_closing = explicit || void;
        let element = Element {
            name: body[..name_len].to_string(),
            attrs: attributes(&body[name_len..], i + 1 + name_len),
            start: i,
            tag_end: end,
            close_start: None,
            end,
            children: Vec::new(),
        };
        match (self_closing, stack.last_mut()) {
            (true, Some(parent)) => parent.children.push(element),
            (true, None) => roots.push(element),
            (false, _) => stack.push(element),
        }
        pos = end;
    }
    while !stack.is_empty() {
        close(&mut stack, &mut roots, text.len(), text.len());
    }
    roots
}
