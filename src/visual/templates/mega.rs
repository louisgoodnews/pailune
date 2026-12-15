//! The mega stacks template: the stack-size graph for the stacks mod.

use super::super::graph::{Graph, ItemMatchMode, Node, NodeType};

/// Generates the "Mega Stacks" starter template graph.
pub fn mega_stacks(max_stack: u64) -> Graph {
    let mut graph = Graph::new("Mega Stacks");
    graph.version = "1.0.0".into();

    let arrows = Node::new(
        "arrows_source",
        "Ammunition Query",
        NodeType::ItemSource {
            item_name: "Arrow".into(),
            match_mode: ItemMatchMode::Contains,
        },
    )
    .with_pos(120.0, 160.0);

    let potions = Node::new(
        "potions_source",
        "Potions Query",
        NodeType::ItemSource {
            item_name: "Potion".into(),
            match_mode: ItemMatchMode::Contains,
        },
    )
    .with_pos(120.0, 360.0);

    let stack_arrows = Node::new(
        "stack_arrows",
        "Set Arrow Stacks",
        NodeType::SetItemStackLimit { max_stack },
    )
    .with_pos(450.0, 160.0);

    let stack_potions = Node::new(
        "stack_potions",
        "Set Potion Stacks",
        NodeType::SetItemStackLimit { max_stack },
    )
    .with_pos(450.0, 360.0);

    let target = Node::new(
        "mod_target",
        "Mod Configuration",
        NodeType::ModTarget {
            title: "Mega Stacks".into(),
            author: "Pailune Creator".into(),
            version: "1.0.0".into(),
            description: format!("Increases ammunition and potion stack sizes to {max_stack}."),
        },
    )
    .with_pos(780.0, 260.0);

    graph.add_node(arrows);
    graph.add_node(potions);
    graph.add_node(stack_arrows);
    graph.add_node(stack_potions);
    graph.add_node(target);

    let _ = graph.connect("arrows_source", "item", "stack_arrows", "item");
    let _ = graph.connect("potions_source", "item", "stack_potions", "item");
    let _ = graph.connect("stack_arrows", "action", "mod_target", "rules");

    graph
}
