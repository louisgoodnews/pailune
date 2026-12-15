//! Creator projects: a visual graph saved as `graph.json` in its own folder.
//!
//! A project folder is kept apart from the staging folder, so saving a graph
//! can never overwrite an installed or staged mod.

mod guard;
mod load;
mod naming;
mod save;

#[cfg(test)]
mod tests;

pub use guard::ensure_outside_staging;
pub use load::load_project;
pub use naming::project_folder_name;
pub use save::save_project;

/// File name of the graph inside a project folder.
pub const PROJECT_GRAPH_FILE: &str = "graph.json";
