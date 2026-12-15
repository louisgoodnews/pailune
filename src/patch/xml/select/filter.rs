//! Filters the elements a selection step matches, and applies the selection to them.

use super::super::dom::Element;
use super::Step;

/// Every element below `roots`, depth first in document order.
pub(super) fn all(roots: &[Element]) -> Vec<&Element> {
    roots
        .iter()
        .flat_map(|e| std::iter::once(e).chain(all(&e.children)))
        .collect()
}

/// Whether an element passes a non-positional predicate.
fn passes(element: &Element, predicate: &str) -> bool {
    let unquote = |v: &str| v.trim().trim_matches(['\'', '"']).to_string();
    match predicate.strip_prefix('@').map(|p| p.split_once('=')) {
        Some(Some((name, value))) => element.attr(name.trim()) == Some(unquote(value).as_str()),
        Some(None) => element.attr(predicate[1..].trim()).is_some(),
        // Anything else (`text()`, `contains()`, child tests …) is not
        // supported: it matches nothing rather than everything.
        None => false,
    }
}

/// Applies the predicates to the matching children of one parent, so a
/// position like `[2]` counts among siblings, as in XPath.
fn filter<'d>(children: &'d [Element], step: &Step) -> Vec<&'d Element> {
    let mut found: Vec<&Element> = children
        .iter()
        .filter(|e| step.name == "*" || e.name == step.name)
        .collect();
    for p in &step.predicates {
        found = match p.trim().parse::<usize>() {
            Ok(n) => found.get(n.wrapping_sub(1)).copied().into_iter().collect(),
            Err(_) => found.into_iter().filter(|e| passes(e, p)).collect(),
        };
    }
    found
}

/// Applies one step to a set of context elements (`None`: the document).
pub(super) fn apply<'d>(
    roots: &'d [Element],
    context: &[Option<&'d Element>],
    step: &Step,
) -> Vec<&'d Element> {
    context
        .iter()
        .flat_map(|ctx| {
            let children = ctx.map_or(roots, |e| e.children.as_slice());
            // Descendants: the matching children of the context and of every
            // element below it, each parent filtered on its own.
            let mut found = filter(children, step);
            if step.descendant {
                all(children)
                    .into_iter()
                    .for_each(|parent| found.extend(filter(&parent.children, step)));
            }
            found
        })
        .collect()
}
