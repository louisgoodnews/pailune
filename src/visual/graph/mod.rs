//! Core data structures for Pailune's visual node-based mod creator.
//!
//! Visual mod graphs represent logic and parameter mutations as nodes and
//! connections. The graph serializes to `graph.json` inside a staged mod
//! folder and compiles to verified format-3 table patches and descriptors.

mod connection;
#[allow(clippy::module_inception)]
mod graph;
mod node;
mod node_types;
mod order;
mod socket;

pub use connection::Connection;
pub use graph::Graph;
pub use node::Node;
use node::uuid_simple;
pub use node_types::ItemMatchMode;
pub use node_types::MathOp;
pub use node_types::NodeCategory;
pub use node_types::NodeType;
pub use socket::Socket;
pub use socket::SocketType;
