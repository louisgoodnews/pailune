//! Builds the edit for one action, and applies a set of edits to the text.

use super::super::dom::Element;
use super::Action;
use super::Edit;
use super::eol;
use super::escape;
use super::indent;
use super::line_start;
use super::whole_lines;

/// The edit that performs `action` on `element`.
pub fn edit(text: &str, element: &Element, action: &Action) -> Edit {
    let at = |pos: usize, text: String| Edit {
        start: pos,
        end: pos,
        text,
    };
    let pad = indent(text, element.start);
    let nl = eol(text);
    match action {
        Action::Replace(xml) => Edit {
            start: element.start,
            end: element.end,
            text: xml.clone(),
        },
        Action::Remove => {
            let (start, end) = whole_lines(text, element.start, element.end);
            Edit {
                start,
                end,
                text: String::new(),
            }
        }
        Action::Prepend(xml) => match element.close_start {
            Some(_) => at(element.tag_end, xml.clone()),
            None => edit(text, element, &Action::Append(xml.clone())),
        },
        Action::Inner(xml) => match element.close_start {
            Some(close) => Edit {
                start: element.tag_end,
                end: close,
                text: xml.clone(),
            },
            None => edit(text, element, &Action::Append(xml.clone())),
        },
        Action::Before(xml) => at(element.start, format!("{xml}{nl}{pad}")),
        Action::After(xml) => at(element.end, format!("{nl}{pad}{xml}")),
        Action::Append(xml) => {
            let own_line = element
                .close_start
                .is_some_and(|close| text[line_start(text, close)..close].trim().is_empty());
            match (element.close_start, own_line) {
                // A close tag on its own line: a new line, indented like the
                // existing children.
                (Some(close), true) => {
                    let child_pad = element
                        .children
                        .first()
                        .map_or_else(|| format!("{pad}\t"), |c| indent(text, c.start).to_string());
                    at(line_start(text, close), format!("{child_pad}{xml}{nl}"))
                }
                (Some(close), false) => at(close, xml.clone()),
                // `<a/>` becomes `<a>…</a>`.
                (None, _) => {
                    let open = text[element.start..element.tag_end]
                        .trim_end_matches('>')
                        .trim_end_matches('/')
                        .trim_end();
                    let name = &element.name;
                    Edit {
                        start: element.start,
                        end: element.tag_end,
                        text: format!("{open}>{xml}</{name}>"),
                    }
                }
            }
        }
        Action::SetAttr(name, value) => match element.attrs.iter().find(|a| a.name == *name) {
            Some(attr) => Edit {
                start: attr.value_span.0,
                end: attr.value_span.1,
                text: escape(value),
            },
            None => {
                let close = text[element.start..element.tag_end].trim_end_matches('>');
                let insert = element.start + close.trim_end_matches('/').trim_end().len();
                at(insert, format!(" {name}=\"{}\"", escape(value)))
            }
        },
        Action::RemoveAttr(name) => match element.attrs.iter().find(|a| a.name == *name) {
            Some(attr) => Edit {
                start: attr.span.0,
                end: attr.span.1,
                text: String::new(),
            },
            None => at(element.start, String::new()),
        },
    }
}

/// Applies edits (non-overlapping; insertions at one position keep their
/// order) and returns the new text.
pub fn splice(text: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|e| (e.start, e.end));
    let (mut out, last) = edits
        .iter()
        .fold((String::new(), 0usize), |(mut out, pos), e| {
            if e.start < pos {
                return (out, pos); // overlaps an earlier edit (e.g. inside a removed element)
            }
            out.push_str(&text[pos..e.start]);
            out.push_str(&e.text);
            (out, e.end)
        });
    out.push_str(&text[last..]);
    out
}
