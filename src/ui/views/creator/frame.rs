//! Per-frame state gathered while the canvas draws nodes, applied once the node pass ends.

use eframe::egui::Pos2;
use std::collections::HashMap;

/// Socket positions and pending edits collected during one canvas frame.
#[derive(Default)]
pub(super) struct FrameState {
    /// Screen position of each input socket, keyed by (node id, socket id).
    pub(super) input_sockets: HashMap<(String, String), Pos2>,
    /// Screen position of each output socket, keyed by (node id, socket id).
    pub(super) output_sockets: HashMap<(String, String), Pos2>,
    /// Nodes whose delete button was clicked this frame.
    pub(super) nodes_to_delete: Vec<String>,
    /// Wires to add, as (from node, from socket, to node, to socket).
    pub(super) connections_to_add: Vec<(String, String, String, String)>,
    /// True when a wire was completed or cancelled at an input socket this frame.
    pub(super) clear_connecting: bool,
    /// A wire started from an output socket this frame, as (node id, socket id, is output).
    pub(super) new_connecting: Option<(String, String, bool)>,
}
