//! Visual mod creator state: the graph, the view transform and the selection.

/// Visual node-based mod creator state.
#[derive(Debug, Clone)]
pub struct CreatorState {
    pub graph: crate::visual::Graph,
    pub pan: [f32; 2],
    pub zoom: f32,
    pub selected_node: Option<String>,
    pub dragging_node: Option<String>,
    pub connecting_socket: Option<(String, String, bool)>,
    pub show_diff_preview: bool,
    pub status_feedback: Option<(String, crate::ui::Level)>,
    /// The graph as it was last saved or opened; `None` until the first save or open.
    pub saved_graph: Option<crate::visual::Graph>,
}

impl CreatorState {
    /// Returns true when the graph differs from the last saved or opened copy.
    ///
    /// A graph that was never saved or opened counts as changed.
    pub fn has_unsaved_changes(&self) -> bool {
        self.saved_graph.as_ref() != Some(&self.graph)
    }
}

impl Default for CreatorState {
    fn default() -> Self {
        Self {
            graph: crate::visual::templates::mega_stacks(999),
            pan: [0.0, 0.0],
            zoom: 1.0,
            selected_node: None,
            dragging_node: None,
            connecting_socket: None,
            show_diff_preview: true,
            status_feedback: None,
            saved_graph: None,
        }
    }
}
