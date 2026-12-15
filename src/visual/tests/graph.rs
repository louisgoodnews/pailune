//! Tests for the graph: serialisation, ordering, cycles and socket types.

use crate::visual::graph::{Graph, ItemMatchMode, MathOp, Node, NodeType, Socket, SocketType};

/// A graph survives a serialisation round trip.
#[test]
fn graph_serialization_round_trip() {
    let mut graph = Graph::new("Test Mod");
    let item_node = Node::new(
        "n1",
        "Item Query",
        NodeType::ItemSource {
            item_name: "Arrow".into(),
            match_mode: ItemMatchMode::Exact,
        },
    );
    let action_node = Node::new(
        "n2",
        "Set Stacks",
        NodeType::SetItemStackLimit { max_stack: 500 },
    );

    graph.add_node(item_node);
    graph.add_node(action_node);
    graph.connect("n1", "item", "n2", "item").unwrap();

    let json_str = serde_json::to_string_pretty(&graph).expect("serializes to json");
    let deserialized: Graph = serde_json::from_str(&json_str).expect("deserializes from json");

    assert_eq!(graph, deserialized);
}

/// Nodes sort topologically, and cycles are detected.
#[test]
fn topological_order_and_cycle_detection() {
    let mut graph = Graph::new("Acyclic Graph");
    let n1 = Node::new("n1", "Const", NodeType::NumberConstant { value: 10.0 });
    let n2 = Node::new(
        "n2",
        "Math",
        NodeType::MathOperation {
            op: MathOp::Multiply,
            operand: 2.0,
        },
    );
    let n3 = Node::new(
        "n3",
        "Set Stacks",
        NodeType::SetItemStackLimit { max_stack: 100 },
    );

    graph.add_node(n1);
    graph.add_node(n2);
    graph.add_node(n3);

    graph.connect("n1", "val", "n2", "in").unwrap();
    graph.connect("n2", "out", "n3", "override_val").unwrap();

    let order = graph.topological_order().expect("valid topological order");
    let order_ids: Vec<&str> = order.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(order_ids, vec!["n1", "n2", "n3"]);

    // Introduce a cycle: n2 -> n1
    graph.nodes[0]
        .inputs
        .push(Socket::new("cycle_in", "Cycle", SocketType::Number));
    graph
        .connections
        .push(crate::visual::graph::Connection::new(
            "n2", "out", "n1", "cycle_in",
        ));

    assert!(graph.topological_order().is_err());
}

/// Incompatible sockets cannot be connected.
#[test]
fn socket_type_safety_rejects_incompatible_connections() {
    let mut graph = Graph::new("Type Check");
    let num_node = Node::new("num", "Number", NodeType::NumberConstant { value: 10.0 });
    let item_action = Node::new(
        "action",
        "Set Stacks",
        NodeType::SetItemStackLimit { max_stack: 100 },
    );

    graph.add_node(num_node);
    graph.add_node(item_action);

    // Try connecting Number socket to ItemRef socket
    let res = graph.connect("num", "val", "action", "item");
    assert!(res.is_err());
    assert!(
        res.unwrap_err()
            .to_string()
            .contains("socket type mismatch")
    );
}
