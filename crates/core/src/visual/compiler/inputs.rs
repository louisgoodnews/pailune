//! Reads the graph's inputs: the nodes connected to a socket, and its numeric override.

use super::super::graph::{Graph, MathOp, Node, NodeType};

/// Traces connected nodes feeding into a socket.
pub(super) fn incoming_nodes<'a>(
    graph: &'a Graph,
    to_node: &str,
    to_socket: &str,
) -> Vec<&'a Node> {
    graph
        .connections
        .iter()
        .filter(|c| c.to_node == to_node && c.to_socket == to_socket)
        .filter_map(|c| graph.find_node(&c.from_node))
        .collect()
}

/// Evaluates numeric value flowing into an input socket, traversing MathOperations.
pub(super) fn resolve_numeric_input(graph: &Graph, node: &Node, socket_id: &str) -> Option<f64> {
    let conn = graph
        .connections
        .iter()
        .find(|c| c.to_node == node.id && c.to_socket == socket_id)?;

    let src = graph.find_node(&conn.from_node)?;
    match &src.node_type {
        NodeType::NumberConstant { value } => Some(*value),
        NodeType::MathOperation { op, operand } => {
            let base = resolve_numeric_input(graph, src, "in").unwrap_or(1.0);
            Some(match op {
                MathOp::Multiply => base * operand,
                MathOp::Add => base + operand,
                MathOp::Subtract => base - operand,
                MathOp::ClampMin => base.max(*operand),
                MathOp::ClampMax => base.min(*operand),
            })
        }
        _ => None,
    }
}
