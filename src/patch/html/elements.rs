//! Element operations on HTML: their ops and the class names they carry.

use super::HtmlAction;
use super::Op;
use crate::patch::xml::dom;
use crate::patch::xml::dom::Element;
use crate::patch::xml::edit::Action;

/// The actions of a `<set>` element: each attribute sets an attribute, except a `class` value made
/// only of `+` and `-` tokens, which adds or removes classes.
fn set_actions(op: &Element) -> Vec<HtmlAction> {
    op.attrs
        .iter()
        .filter(|a| a.name != "at" && a.name != "selector")
        .map(|a| match a.name.as_str() {
            "class"
                if a.value
                    .split_whitespace()
                    .all(|t| t.starts_with(['+', '-'])) =>
            {
                HtmlAction::Classes(a.value.clone())
            }
            _ => HtmlAction::Plain(Action::SetAttr(a.name.clone(), a.value.clone())),
        })
        .collect()
}

/// Operations written as `<html-patch>` elements.
pub(super) fn element_ops(patch: &str) -> Vec<Op> {
    let roots = dom::parse(patch);
    let ops = roots
        .iter()
        .filter(|e| e.name == "html-patch")
        .flat_map(|root| root.children.iter());
    ops.flat_map(|op: &Element| {
        let selector = op
            .attr("at")
            .or(op.attr("selector"))
            .unwrap_or_default()
            .to_string();
        let inner = op.inner(patch).trim().to_string();
        let actions: Vec<HtmlAction> = match op.name.as_str() {
            "set" => set_actions(op),
            "remove" => vec![HtmlAction::Plain(Action::Remove)],
            "replace" => vec![HtmlAction::Plain(Action::Replace(inner))],
            "inner" => vec![HtmlAction::Plain(Action::Inner(inner))],
            "append" => vec![HtmlAction::Plain(Action::Append(inner))],
            "prepend" => vec![HtmlAction::Plain(Action::Prepend(inner))],
            "before" => vec![HtmlAction::Plain(Action::Before(inner))],
            "after" => vec![HtmlAction::Plain(Action::After(inner))],
            _ => Vec::new(),
        };
        actions.into_iter().map(move |action| Op {
            selector: selector.clone(),
            action,
        })
    })
    .collect()
}

/// The class attribute after `+add -remove` changes.
pub(super) fn classes(current: Option<&str>, changes: &str) -> String {
    let mut list: Vec<String> = current
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    changes
        .split_whitespace()
        .for_each(|t| match (t.strip_prefix('+'), t.strip_prefix('-')) {
            (Some(add), _) if !list.iter().any(|c| c == add) => list.push(add.to_string()),
            (_, Some(remove)) => list.retain(|c| c != remove),
            _ => {}
        });
    list.join(" ")
}
