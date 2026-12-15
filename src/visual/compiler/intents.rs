//! Collects the intents and notes of the action nodes, by target file.

use super::super::graph::{Graph, Node, NodeType};
use super::incoming_nodes;
use super::resolve_numeric_input;
use super::set_drop_quantity;
use super::set_drop_rate;
use super::set_stack_limit;
use crate::tables::format3::Intent;
use serde_json::json;
use std::collections::HashMap;

/// The intents and notes collected from the action nodes, by target file.
#[derive(Default)]
pub(super) struct Collected {
    pub(super) groups: HashMap<String, Vec<Intent>>,
    pub(super) notes: Vec<String>,
}

/// Adds one intent to the group of a target file.
pub(super) fn push_intent(out: &mut Collected, target: &str, intent: Intent) {
    out.groups.entry(target.into()).or_default().push(intent);
}

/// Adds the intents and notes of one node, when it is an action node.
pub(super) fn add_node_intents(graph: &Graph, node: &Node, out: &mut Collected) {
    match &node.node_type {
        NodeType::SetItemStackLimit { max_stack } => {
            set_stack_limit(graph, node, *max_stack, out);
        }
        NodeType::SetDropRate { rate_percent } => {
            set_drop_rate(graph, node, *rate_percent, out);
        }
        NodeType::SetDropQuantity {
            min_amount,
            max_amount,
        } => set_drop_quantity(graph, node, (*min_amount, *max_amount), out),
        NodeType::SetBountyPrice { price } => set_bounty_price(graph, node, *price, out),
        _ => {}
    }
}

/// Sets the bounty price of the wanted records a node is connected to.
fn set_bounty_price(graph: &Graph, node: &Node, price: i64, out: &mut Collected) {
    let p = resolve_numeric_input(graph, node, "price").unwrap_or(price as f64) as i64;
    for src in incoming_nodes(graph, &node.id, "record") {
        let NodeType::WantedPriceSource { record_name } = &src.node_type else {
            continue;
        };
        let intent = Intent {
            entry: Some(record_name.clone()),
            key: None,
            field: Some("_increasePrice".into()),
            op: "set".into(),
            new: json!(p),
            old: None,
            matches: None,
        };
        push_intent(out, "wantedinfo.pabgb", intent);
        out.notes
            .push(format!("{record_name}: set bounty price = {p}"));
    }
}
