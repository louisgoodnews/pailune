//! The drop actions: the drop rate and the drop quantity of drop tables.

use super::super::graph::{Graph, Node, NodeType};
use super::Collected;
use super::incoming_nodes;
use super::push_intent;
use super::resolve_numeric_input;
use crate::tables::format3::Intent;
use serde_json::json;

/// Sets the drop rate of the drop tables a node is connected to.
pub(super) fn set_drop_rate(graph: &Graph, node: &Node, rate_percent: f64, out: &mut Collected) {
    let pct = resolve_numeric_input(graph, node, "rate").unwrap_or(rate_percent);
    let rate_val = ((pct.clamp(0.0, 100.0) / 100.0) * 1_000_000.0) as u32;
    for src in incoming_nodes(graph, &node.id, "drop") {
        let NodeType::DropSetSource { table_name, .. } = &src.node_type else {
            continue;
        };
        let intent = Intent {
            entry: Some(table_name.clone()),
            key: None,
            field: Some("_dropInfoList[*]._dropRate".into()),
            op: "set".into(),
            new: json!(rate_val),
            old: None,
            matches: None,
        };
        push_intent(out, "dropsetinfo.pabgb", intent);
        out.notes.push(format!(
            "{table_name}: set drop rate = {pct:.1}% ({rate_val})"
        ));
    }
}

/// Sets the minimum and maximum drop counts of the drop tables a node is connected to.
pub(super) fn set_drop_quantity(
    graph: &Graph,
    node: &Node,
    amounts: (u64, u64),
    out: &mut Collected,
) {
    let min_val = resolve_numeric_input(graph, node, "min").unwrap_or(amounts.0 as f64) as u64;
    let max_val = resolve_numeric_input(graph, node, "max").unwrap_or(amounts.1 as f64) as u64;
    for src in incoming_nodes(graph, &node.id, "drop") {
        let NodeType::DropSetSource { table_name, .. } = &src.node_type else {
            continue;
        };
        let min_intent = Intent {
            entry: Some(table_name.clone()),
            key: None,
            field: Some("_dropInfoList[*]._minDropCount".into()),
            op: "set".into(),
            new: json!(min_val),
            old: None,
            matches: None,
        };
        let max_intent = Intent {
            entry: Some(table_name.clone()),
            key: None,
            field: Some("_dropInfoList[*]._maxDropCount".into()),
            op: "set".into(),
            new: json!(max_val),
            old: None,
            matches: None,
        };
        out.groups
            .entry("dropsetinfo.pabgb".into())
            .or_default()
            .extend([min_intent, max_intent]);
        out.notes
            .push(format!("{table_name}: set yield = {min_val}..{max_val}"));
    }
}
