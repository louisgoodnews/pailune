//! Reads a visual graph back from a project folder.

use super::PROJECT_GRAPH_FILE;
use super::guard::ensure_outside_staging;
use crate::error::{PailuneError, Result};
use crate::visual::Graph;
use std::fs;
use std::path::Path;

/// Loads the graph saved in `project_dir`.
///
/// Fails when `project_dir` is inside `staging_root`, when `graph.json` is
/// missing or unreadable, or when it is not a valid graph. The staging check
/// comes first, so a staged mod is never read as a project.
pub fn load_project(project_dir: &Path, staging_root: &Path) -> Result<Graph> {
    ensure_outside_staging(project_dir, staging_root)?;
    let graph_path = project_dir.join(PROJECT_GRAPH_FILE);
    let text = fs::read_to_string(&graph_path).map_err(|e| {
        PailuneError::Invalid(format!("failed to read {}: {e}", graph_path.display()))
    })?;
    Ok(serde_json::from_str(&text)?)
}
