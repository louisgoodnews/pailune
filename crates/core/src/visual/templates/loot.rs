//! The loot multiplier template.

use super::super::graph::{Graph, Node, NodeType};

/// Generates the "Loot Bounty" starter template graph for hunting and animal drops.
pub fn loot_multiplier(rate_pct: f64, min_amount: u64, max_amount: u64) -> Graph {
    let mut graph = Graph::new("Hunting & Animal Yields");
    graph.version = "1.0.0".into();

    let middle_animals = Node::new(
        "middle_animals",
        "Medium Animals Drop Set",
        NodeType::DropSetSource {
            table_name: "DropSet_Middle_Animal_Common".into(),
            item_filter: None,
        },
    )
    .with_pos(120.0, 160.0);

    let small_animals = Node::new(
        "small_animals",
        "Small Animals Drop Set",
        NodeType::DropSetSource {
            table_name: "DropSet_Small_Animal_Common".into(),
            item_filter: None,
        },
    )
    .with_pos(120.0, 380.0);

    let set_rate = Node::new(
        "set_rate",
        "Set 100% Drop Rate",
        NodeType::SetDropRate {
            rate_percent: rate_pct,
        },
    )
    .with_pos(460.0, 160.0);

    let set_yield = Node::new(
        "set_yield",
        "Set Loot Amounts",
        NodeType::SetDropQuantity {
            min_amount,
            max_amount,
        },
    )
    .with_pos(460.0, 380.0);

    let target = Node::new(
        "mod_target",
        "Mod Configuration",
        NodeType::ModTarget {
            title: "Hunting & Animal Yields".into(),
            author: "Pailune Creator".into(),
            version: "1.0.0".into(),
            description: format!(
                "Guarantees hunting drops ({rate_pct:.0}%) and increases meat and leather yield to {min_amount}..{max_amount}."
            ),
        },
    )
    .with_pos(800.0, 260.0);

    graph.add_node(middle_animals);
    graph.add_node(small_animals);
    graph.add_node(set_rate);
    graph.add_node(set_yield);
    graph.add_node(target);

    let _ = graph.connect("middle_animals", "drop", "set_rate", "drop");
    let _ = graph.connect("small_animals", "drop", "set_yield", "drop");
    let _ = graph.connect("set_rate", "action", "mod_target", "rules");

    graph
}
