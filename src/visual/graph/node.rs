//! A graph node and its sockets, and the id generator nodes use.

use super::NodeCategory;
use super::NodeType;
use super::Socket;
use super::SocketType;
use crate::error::Result;
use serde::{Deserialize, Serialize};

/// A node placed on the visual canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub title: String,
    pub category: NodeCategory,
    pub node_type: NodeType,
    /// Canvas position `[x, y]` for GUI persistence.
    pub pos: [f32; 2],
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}

impl Node {
    pub fn new(id: impl Into<String>, title: impl Into<String>, node_type: NodeType) -> Self {
        let id = id.into();
        let title = title.into();
        let (category, inputs, outputs) = Self::default_sockets(&node_type);
        Self {
            id,
            title,
            category,
            node_type,
            pos: [100.0, 100.0],
            inputs,
            outputs,
        }
    }

    /// Positions the node on the visual canvas.
    pub fn with_pos(mut self, x: f32, y: f32) -> Self {
        self.pos = [x, y];
        self
    }

    /// Default input and output socket configurations for a node type.
    pub(super) fn default_sockets(
        node_type: &NodeType,
    ) -> (NodeCategory, Vec<Socket>, Vec<Socket>) {
        match node_type {
            NodeType::ItemSource { .. } => (
                NodeCategory::Source,
                Vec::new(),
                vec![Socket::new("item", "Item Ref", SocketType::ItemRef)],
            ),
            NodeType::DropSetSource { .. } => (
                NodeCategory::Source,
                Vec::new(),
                vec![Socket::new("drop", "Drop Table", SocketType::DropTableRef)],
            ),
            NodeType::WantedPriceSource { .. } => (
                NodeCategory::Source,
                Vec::new(),
                vec![Socket::new("record", "Wanted Record", SocketType::Text)],
            ),
            NodeType::NumberConstant { .. } => (
                NodeCategory::Source,
                Vec::new(),
                vec![Socket::new("val", "Value", SocketType::Number)],
            ),
            NodeType::MathOperation { .. } => (
                NodeCategory::Operator,
                vec![Socket::new("in", "Input", SocketType::Number)],
                vec![Socket::new("out", "Result", SocketType::Number)],
            ),
            NodeType::SetItemStackLimit { .. } => (
                NodeCategory::Action,
                vec![
                    Socket::new("item", "Item Ref", SocketType::ItemRef),
                    Socket::new("override_val", "Stack Size", SocketType::Number),
                ],
                vec![Socket::new("action", "Rule", SocketType::Text)],
            ),
            NodeType::SetDropRate { .. } => (
                NodeCategory::Action,
                vec![
                    Socket::new("drop", "Drop Table", SocketType::DropTableRef),
                    Socket::new("rate", "Rate %", SocketType::Number),
                ],
                vec![Socket::new("action", "Rule", SocketType::Text)],
            ),
            NodeType::SetDropQuantity { .. } => (
                NodeCategory::Action,
                vec![
                    Socket::new("drop", "Drop Table", SocketType::DropTableRef),
                    Socket::new("min", "Min Count", SocketType::Number),
                    Socket::new("max", "Max Count", SocketType::Number),
                ],
                vec![Socket::new("action", "Rule", SocketType::Text)],
            ),
            NodeType::SetBountyPrice { .. } => (
                NodeCategory::Action,
                vec![
                    Socket::new("record", "Wanted Record", SocketType::Text),
                    Socket::new("price", "Reward Price", SocketType::Number),
                ],
                vec![Socket::new("action", "Rule", SocketType::Text)],
            ),
            NodeType::ModTarget { .. } => (
                NodeCategory::Target,
                vec![Socket::new("rules", "Rules", SocketType::Text)],
                Vec::new(),
            ),
        }
    }
}

/// Simple pseudorandom ID generator without external UUID dependencies.
pub(super) fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("graph_{nanos:x}")
}
