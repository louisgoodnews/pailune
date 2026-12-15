//! The crate coin rewards template.

use super::super::graph::{Graph, Node, NodeType};

/// Generates the "Crate Coin Rewards" starter template graph.
pub fn crate_coin_rewards(copper_amount: u64) -> Graph {
    let mut graph = Graph::new("Crate Coin Rewards");
    graph.version = "1.0.0".into();

    let barrels = Node::new(
        "barrels_source",
        "Barrels Drop Set",
        NodeType::DropSetSource {
            table_name: "DropSet_BoxBarrel_01".into(),
            item_filter: Some("Money_Copper".into()),
        },
    )
    .with_pos(120.0, 180.0);

    let pots = Node::new(
        "pots_source",
        "Pots Drop Set",
        NodeType::DropSetSource {
            table_name: "DropSet_Pot_01".into(),
            item_filter: Some("Money_Copper".into()),
        },
    )
    .with_pos(120.0, 380.0);

    let set_coins = Node::new(
        "set_coins",
        "Set 100 Copper Yield",
        NodeType::SetDropQuantity {
            min_amount: copper_amount,
            max_amount: copper_amount,
        },
    )
    .with_pos(480.0, 280.0);

    let target = Node::new(
        "mod_target",
        "Mod Configuration",
        NodeType::ModTarget {
            title: "Crate Coin Rewards".into(),
            author: "Pailune Creator".into(),
            version: "1.0.0".into(),
            description: format!(
                "Guarantees {copper_amount} copper coins from breaking crates, barrels, and pots."
            ),
        },
    )
    .with_pos(820.0, 280.0);

    graph.add_node(barrels);
    graph.add_node(pots);
    graph.add_node(set_coins);
    graph.add_node(target);

    let _ = graph.connect("barrels_source", "drop", "set_coins", "drop");
    let _ = graph.connect("set_coins", "action", "mod_target", "rules");

    graph
}
