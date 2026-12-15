//! The graph itself: its state and the edits and queries that build it.

use super::Connection;
use super::Node;
use super::uuid_simple;
use crate::error::{PailuneError, Result};
use serde::{Deserialize, Serialize};

/// Complete node graph representing a visual mod project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub id: String,
    pub title: String,
    #[serde(default = "default_version")]
    pub version: String,
    pub nodes: Vec<Node>,
    pub connections: Vec<Connection>,
}

/// The version a new graph is saved with.
fn default_version() -> String {
    "1.0.0".into()
}

impl Graph {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: uuid_simple(),
            title: title.into(),
            version: default_version(),
            nodes: Vec::new(),
            connections: Vec::new(),
        }
    }

    /// Adds a node to the graph and returns its ID.
    pub fn add_node(&mut self, node: Node) -> String {
        let id = node.id.clone();
        self.nodes.push(node);
        id
    }

    /// Removes a node and any connections attached to it.
    pub fn remove_node(&mut self, node_id: &str) {
        self.nodes.retain(|n| n.id != node_id);
        self.connections
            .retain(|c| c.from_node != node_id && c.to_node != node_id);
    }

    /// Adds a connection between two sockets with type safety check.
    pub fn connect(
        &mut self,
        from_node: &str,
        from_socket: &str,
        to_node: &str,
        to_socket: &str,
    ) -> Result<()> {
        let src_node = self
            .find_node(from_node)
            .ok_or_else(|| PailuneError::Invalid(format!("source node '{from_node}' not found")))?;
        let src_sock = src_node
            .outputs
            .iter()
            .find(|s| s.id == from_socket)
            .ok_or_else(|| {
                PailuneError::Invalid(format!("output socket '{from_socket}' not found"))
            })?;

        let dst_node = self
            .find_node(to_node)
            .ok_or_else(|| PailuneError::Invalid(format!("dest node '{to_node}' not found")))?;
        let dst_sock = dst_node
            .inputs
            .iter()
            .find(|s| s.id == to_socket)
            .ok_or_else(|| {
                PailuneError::Invalid(format!("input socket '{to_socket}' not found"))
            })?;

        if src_sock.socket_type != dst_sock.socket_type {
            return Err(PailuneError::Invalid(format!(
                "socket type mismatch: cannot connect {:?} to {:?}",
                src_sock.socket_type, dst_sock.socket_type
            )));
        }

        // Remove existing connection to destination socket if present (single-input)
        self.connections
            .retain(|c| !(c.to_node == to_node && c.to_socket == to_socket));

        self.connections
            .push(Connection::new(from_node, from_socket, to_node, to_socket));
        Ok(())
    }

    pub fn disconnect(
        &mut self,
        from_node: &str,
        from_socket: &str,
        to_node: &str,
        to_socket: &str,
    ) {
        self.connections.retain(|c| {
            !(c.from_node == from_node
                && c.from_socket == from_socket
                && c.to_node == to_node
                && c.to_socket == to_socket)
        });
    }

    pub fn find_node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn find_node_mut(&mut self, id: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }
}
