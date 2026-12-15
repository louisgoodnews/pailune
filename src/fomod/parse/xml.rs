//! Finds child elements and attributes of the installer's XML.

use roxmltree::Node;

/// Child elements named `name` (namespace-free, case-insensitive).
pub(super) fn children<'a, 'i>(
    node: Node<'a, 'i>,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children()
        .filter(move |n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case(name))
}

/// The first child element named `name`.
pub(super) fn child<'a, 'i>(node: Node<'a, 'i>, name: &'a str) -> Option<Node<'a, 'i>> {
    children(node, name).next()
}

/// An attribute, empty when missing.
pub(super) fn attr(node: Node, name: &str) -> String {
    node.attributes()
        .find(|a| a.name().eq_ignore_ascii_case(name))
        .map(|a| a.value().to_string())
        .unwrap_or_default()
}

/// Sorts by name unless the container says `order="Explicit"` (the
/// schema's default order is ascending).
pub(super) fn ordered<T>(
    container: Node,
    mut items: Vec<T>,
    name: impl Fn(&T) -> String,
) -> Vec<T> {
    match attr(container, "order").as_str() {
        "Explicit" => items,
        "Descending" => {
            items.sort_by_key(|i| std::cmp::Reverse(name(i).to_lowercase()));
            items
        }
        _ => {
            items.sort_by_key(|i| name(i).to_lowercase());
            items
        }
    }
}
