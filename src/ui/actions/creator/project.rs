//! Save and Open for Visual Creator projects, kept in the `projects` folder.

use crate::error::{IoContext, Result};
use crate::ui::{Confirm, Level, PailuneApp, StatusLine};
use crate::visual::project::{
    ensure_outside_staging, load_project, project_folder_name, save_project,
};
use std::fs;
use std::path::Path;

impl PailuneApp {
    /// Saves the graph to `projects/<title>/graph.json` and marks it as saved.
    ///
    /// The folder is named from the graph title, so saving again under the same
    /// title replaces that project's graph. Staged mods are never written to.
    pub(super) fn save_creator_project(&mut self) -> Result<StatusLine> {
        let dir = self
            .paths
            .projects
            .join(project_folder_name(&self.creator.graph.title));
        let graph_path = save_project(&dir, &self.paths.staging, &self.creator.graph)?;
        self.creator.saved_graph = Some(self.creator.graph.clone());
        Ok(StatusLine::new(
            Level::Success,
            format!("Saved project to {}", graph_path.display()),
        ))
    }

    /// Asks for a project folder, then opens it, or asks first when the graph has unsaved changes.
    ///
    /// Returns `None` when the dialog is cancelled. The folder is checked against
    /// the staging folder before any confirmation is shown.
    pub(super) fn pick_creator_project(&mut self) -> Result<Option<StatusLine>> {
        fs::create_dir_all(&self.paths.projects).at(&self.paths.projects)?;
        let picked = rfd::FileDialog::new()
            .set_directory(&self.paths.projects)
            .pick_folder();
        let Some(dir) = picked else {
            return Ok(None);
        };
        ensure_outside_staging(&dir, &self.paths.staging)?;
        if self.creator.has_unsaved_changes() {
            self.confirm = Some(Confirm::OpenProject(dir));
            return Ok(Some(StatusLine::new(
                Level::Info,
                "Confirm replacing the unsaved graph",
            )));
        }
        self.load_creator_project(&dir).map(Some)
    }

    /// Replaces the Creator graph with the project saved in `dir`.
    ///
    /// Fails, and leaves the current graph in place, when the folder is inside
    /// staging or holds no valid `graph.json`.
    pub(super) fn load_creator_project(&mut self, dir: &Path) -> Result<StatusLine> {
        self.confirm = None;
        let graph = load_project(dir, &self.paths.staging)?;
        self.creator.saved_graph = Some(graph.clone());
        self.creator.graph = graph;
        self.creator.selected_node = None;
        self.creator.dragging_node = None;
        self.creator.connecting_socket = None;
        Ok(StatusLine::new(
            Level::Success,
            format!("Opened project {}", dir.display()),
        ))
    }
}
