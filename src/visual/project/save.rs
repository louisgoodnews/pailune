//! Writes a visual graph into a project folder as `graph.json`.

use super::PROJECT_GRAPH_FILE;
use super::guard::ensure_outside_staging;
use crate::error::{PailuneError, Result};
use crate::visual::Graph;
use std::fs;
use std::path::{Path, PathBuf};

/// Saves `graph` as `graph.json` inside `project_dir`, creating the folder if needed.
///
/// Returns the path of the written file. Fails when `project_dir` is inside
/// `staging_root`, or when the folder or file cannot be written.
pub fn save_project(project_dir: &Path, staging_root: &Path, graph: &Graph) -> Result<PathBuf> {
    ensure_outside_staging(project_dir, staging_root)?;
    fs::create_dir_all(project_dir).map_err(|e| {
        PailuneError::Invalid(format!(
            "could not create project folder {}: {e}",
            project_dir.display()
        ))
    })?;
    let graph_path = project_dir.join(PROJECT_GRAPH_FILE);
    let text = serde_json::to_string_pretty(graph)?;
    fs::write(&graph_path, text).map_err(|e| {
        PailuneError::Invalid(format!("failed to write {}: {e}", graph_path.display()))
    })?;
    Ok(graph_path)
}
