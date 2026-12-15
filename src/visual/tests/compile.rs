//! Tests for compiling the templates and the math node into their formats.

use crate::visual::compiler::compile;
use crate::visual::graph::{Graph, ItemMatchMode, MathOp, Node, NodeType};
use crate::visual::templates;

/// The mega stacks template compiles to format 3.
#[test]
fn compiles_mega_stacks_template_to_format3() {
    let template = templates::mega_stacks(999);
    let compiled = compile(&template).expect("compiles cleanly");

    assert_eq!(compiled.title, "Mega Stacks");
    assert_eq!(compiled.field_patches.len(), 1);

    let patch = &compiled.field_patches[0];
    assert_eq!(patch.target, "iteminfo.pabgb");
    assert_eq!(patch.intents.len(), 2);

    // Arrow intent
    assert_eq!(patch.intents[0].field.as_deref(), Some("_maxStackCount"));
    assert_eq!(patch.intents[0].new, serde_json::json!(999));
    assert!(patch.intents[0].matches.is_some());

    // Potion intent
    assert_eq!(patch.intents[1].field.as_deref(), Some("_maxStackCount"));
    assert_eq!(patch.intents[1].new, serde_json::json!(999));
    assert!(patch.intents[1].matches.is_some());
}

/// The loot multiplier template compiles to a drop set info file.
#[test]
fn compiles_loot_multiplier_template_to_dropsetinfo() {
    let template = templates::loot_multiplier(100.0, 30, 30);
    let compiled = compile(&template).expect("compiles cleanly");

    assert_eq!(compiled.field_patches.len(), 1);
    let patch = &compiled.field_patches[0];
    assert_eq!(patch.target, "dropsetinfo.pabgb");

    // Should have rate intent and yield intents
    assert!(patch.intents.len() >= 3);

    let rate_intent = patch
        .intents
        .iter()
        .find(|i| i.field.as_deref() == Some("_dropInfoList[*]._dropRate"))
        .expect("rate intent found");
    assert_eq!(rate_intent.new, serde_json::json!(1_000_000)); // 100%

    let min_intent = patch
        .intents
        .iter()
        .find(|i| i.field.as_deref() == Some("_dropInfoList[*]._minDropCount"))
        .expect("min yield intent found");
    assert_eq!(min_intent.new, serde_json::json!(30));

    let max_intent = patch
        .intents
        .iter()
        .find(|i| i.field.as_deref() == Some("_dropInfoList[*]._maxDropCount"))
        .expect("max yield intent found");
    assert_eq!(max_intent.new, serde_json::json!(30));
}

/// A graph with a math operator node compiles.
#[test]
fn compiles_with_math_operator_node() {
    let mut graph = Graph::new("Dynamic Math Mod");
    let item = Node::new(
        "item_node",
        "Arrow",
        NodeType::ItemSource {
            item_name: "Pyeonjeon_Arrow".into(),
            match_mode: ItemMatchMode::Exact,
        },
    );
    let const_node = Node::new("c", "Base", NodeType::NumberConstant { value: 100.0 });
    let math_node = Node::new(
        "m",
        "10x Multiplier",
        NodeType::MathOperation {
            op: MathOp::Multiply,
            operand: 10.0,
        },
    );
    let action = Node::new(
        "act",
        "Set Stacks",
        NodeType::SetItemStackLimit { max_stack: 0 },
    );

    graph.add_node(item);
    graph.add_node(const_node);
    graph.add_node(math_node);
    graph.add_node(action);

    graph.connect("item_node", "item", "act", "item").unwrap();
    graph.connect("c", "val", "m", "in").unwrap();
    graph.connect("m", "out", "act", "override_val").unwrap();

    let compiled = compile(&graph).expect("compiles math graph");
    assert_eq!(compiled.field_patches.len(), 1);

    let intent = &compiled.field_patches[0].intents[0];
    assert_eq!(intent.entry.as_deref(), Some("Pyeonjeon_Arrow"));
    assert_eq!(intent.field.as_deref(), Some("_maxStackCount"));
    // 100.0 * 10.0 = 1000
    assert_eq!(intent.new, serde_json::json!(1000));
}
