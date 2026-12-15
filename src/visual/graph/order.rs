//! Orders a graph's nodes and validates the graph.

use super::Graph;
use super::Node;
use super::NodeCategory;
use crate::error::{PailuneError, Result};
use std::collections::{HashMap, HashSet, VecDeque};

impl Graph {
    /// Evaluates topological order of nodes for execution.
    pub fn topological_order(&self) -> Result<Vec<&Node>> {
        let mut in_degrees: HashMap<&str, usize> =
            self.nodes.iter().map(|n| (n.id.as_str(), 0)).collect();
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();

        for c in &self.connections {
            if in_degrees.contains_key(c.to_node.as_str())
                && in_degrees.contains_key(c.from_node.as_str())
            {
                *in_degrees.get_mut(c.to_node.as_str()).unwrap() += 1;
                adj.entry(c.from_node.as_str())
                    .or_default()
                    .push(c.to_node.as_str());
            }
        }

        let mut queue: VecDeque<&str> = in_degrees
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(&id, _)| id)
            .collect();

        let mut order = Vec::with_capacity(self.nodes.len());
        while let Some(curr_id) = queue.pop_front() {
            let node = self.find_node(curr_id).unwrap();
            order.push(node);

            let released = adj
                .get(curr_id)
                .into_iter()
                .flatten()
                .copied()
                .filter(|&neighbor| release(&mut in_degrees, neighbor));
            queue.extend(released);
        }

        if order.len() != self.nodes.len() {
            return Err(PailuneError::Invalid("graph contains cycles".into()));
        }

        Ok(order)
    }

    /// Validates the graph and returns any errors or warnings.
    pub fn validate(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        let node_ids: HashSet<&str> = self.nodes.iter().map(|n| n.id.as_str()).collect();

        for c in &self.connections {
            if !node_ids.contains(c.from_node.as_str()) {
                warnings.push(format!(
                    "connection references unknown source '{}'",
                    c.from_node
                ));
            }
            if !node_ids.contains(c.to_node.as_str()) {
                warnings.push(format!(
                    "connection references unknown target '{}'",
                    c.to_node
                ));
            }
        }

        let has_target = self
            .nodes
            .iter()
            .any(|n| n.category == NodeCategory::Target);
        if !has_target {
            warnings.push("graph has no ModTarget node".into());
        }

        warnings
    }
}

/// Counts one incoming edge of `id` as resolved, returning true once none remain.
fn release(in_degrees: &mut HashMap<&str, usize>, id: &str) -> bool {
    let deg = in_degrees.get_mut(id).unwrap();
    *deg -= 1;
    *deg == 0
}
