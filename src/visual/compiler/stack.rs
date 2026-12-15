//! The stack limit action: its intents for each matching item, and their notes.

use super::super::graph::{Graph, ItemMatchMode, Node, NodeType};
use super::Collected;
use super::incoming_nodes;
use super::push_intent;
use super::resolve_numeric_input;
use crate::tables::format3::Intent;
use serde_json::{Value, json};

/// Builds the stack limit intent for an item source, and the note that describes it.
fn stack_limit_intent(item_name: &str, mode: &ItemMatchMode, limit: u64) -> (Intent, String) {
    let set = |entry: Option<String>, matches: Option<Value>| Intent {
        entry,
        key: None,
        field: Some("_maxStackCount".into()),
        op: "set".into(),
        new: json!(limit),
        old: None,
        matches,
    };
    match mode {
        ItemMatchMode::Exact => (
            set(Some(item_name.into()), None),
            format!("{item_name}: set _maxStackCount = {limit}"),
        ),
        ItemMatchMode::Contains => (
            set(None, Some(json!({ "name_contains": item_name }))),
            format!("Items containing \"{item_name}\": set _maxStackCount = {limit}"),
        ),
        ItemMatchMode::All => (
            set(None, Some(json!({ "all": true }))),
            format!("All Items: set _maxStackCount = {limit}"),
        ),
    }
}

/// Sets the stack limit of the items a node is connected to, or of Arrow when none is.
pub(super) fn set_stack_limit(graph: &Graph, node: &Node, max_stack: u64, out: &mut Collected) {
    let limit =
        resolve_numeric_input(graph, node, "override_val").unwrap_or(max_stack as f64) as u64;
    let sources = incoming_nodes(graph, &node.id, "item");
    if sources.is_empty() {
        let intent = Intent {
            entry: Some("Arrow".into()),
            key: None,
            field: Some("_maxStackCount".into()),
            op: "set".into(),
            new: json!(limit),
            old: None,
            matches: None,
        };
        push_intent(out, "iteminfo.pabgb", intent);
        out.notes
            .push(format!("Arrow: set _maxStackCount = {limit}"));
        return;
    }
    for src in sources {
        let NodeType::ItemSource {
            item_name,
            match_mode,
        } = &src.node_type
        else {
            continue;
        };
        let (intent, note) = stack_limit_intent(item_name, match_mode, limit);
        push_intent(out, "iteminfo.pabgb", intent);
        out.notes.push(note);
    }
}
