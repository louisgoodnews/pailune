//! Reads a visual graph back from a project folder.

use super::PROJECT_GRAPH_FILE;
use crate::error::{PailuneError, Result};
use crate::visual::Graph;
use std::fs;
use std::path::Path;

/// Loads the graph saved in `project_dir`.
///
/// Fails when `graph.json` is missing, unreadable or not a valid graph.
pub fn load_project(project_dir: &Path) -> Result<Graph> {
    let graph_path = project_dir.join(PROJECT_GRAPH_FILE);
    let text = fs::read_to_string(&graph_path).map_err(|e| {
        PailuneError::Invalid(format!("failed to read {}: {e}", graph_path.display()))
    })?;
    Ok(serde_json::from_str(&text)?)
}
