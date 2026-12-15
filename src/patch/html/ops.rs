//! The HTML patch operations: the op and action types, and the comment and directive ops.

use crate::patch::xml::dom;
use crate::patch::xml::edit::Action;

/// One operation: a selector and what to do there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Op {
    pub(super) selector: String,
    pub(super) action: HtmlAction,
}

/// What to do with a matched HTML node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HtmlAction {
    Plain(Action),
    /// `+add -remove` class tokens.
    Classes(String),
}

/// `key="value"` pairs of a comment directive.
fn directive_attrs(text: &str) -> Vec<(String, String)> {
    let roots = dom::parse(&format!("<d {text}/>"));
    roots.first().map_or_else(Vec::new, |d| {
        d.attrs
            .iter()
            .map(|a| (a.name.clone(), a.value.clone()))
            .collect()
    })
}

/// Operations written as comment directives.
pub(super) fn comment_ops(patch: &str) -> Vec<Op> {
    let mut ops = Vec::new();
    let mut rest = patch;
    while let Some(start) = rest.find("<!--") {
        // Search after the opening `<!--`, so `<!-->` cannot end before it.
        let end = rest[start + 4..]
            .find("-->")
            .map_or(rest.len(), |e| start + 4 + e);
        let body = rest[start + 4..end].trim();
        rest = rest.get(end + 3..).unwrap_or("");
        let Some((name, args)) = body
            .strip_prefix('@')
            .map(|b| b.split_once(char::is_whitespace).unwrap_or((b, "")))
        else {
            continue;
        };
        let attrs = directive_attrs(args);
        let get = |k: &str| {
            attrs
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let selector = get("selector");
        let action = match name {
            "replace" => {
                let close = rest
                    .find("<!-- @end -->")
                    .or_else(|| rest.find("<!--@end-->"))
                    .unwrap_or(rest.len());
                let content = rest[..close].trim().to_string();
                rest = rest.get(close..).unwrap_or("");
                HtmlAction::Plain(Action::Replace(content))
            }
            "set-attr" if get("name").is_empty() => continue,
            "set-attr" => HtmlAction::Plain(Action::SetAttr(get("name"), get("value"))),
            "add-class" => HtmlAction::Classes(
                get("class")
                    .split_whitespace()
                    .map(|c| format!("+{c}"))
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            _ => continue,
        };
        ops.push(Op { selector, action });
    }
    ops
}
