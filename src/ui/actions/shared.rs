//! Helpers that the action modules share: registry updates, journal writes and file opening.

use crate::db;
use crate::error::Result;
use crate::logging::{Event, journal};
use crate::mod_engine::model::Registry;
use crate::ui::PailuneApp;

impl PailuneApp {
    /// Atomically changes the registry and marks the deployment stale.
    pub(in crate::ui) fn update_registry(
        &mut self,
        f: impl FnOnce(&Registry) -> Result<Registry>,
    ) -> Result<()> {
        self.registry = db::mods::update(&mut self.conn, f)?;
        self.request_conflicts();
        Ok(())
    }

    /// The chosen variant of a staged mod.
    pub(in crate::ui) fn variant_of(&self, name: &str) -> Option<String> {
        self.registry
            .mods
            .iter()
            .find(|m| m.name == name)
            .and_then(|m| m.variant.clone())
    }

    /// Writes an event to the journal from the UI thread.
    pub(in crate::ui) fn journal(&self, event: Event) {
        journal::record(&self.conn, &self.paths.mod_logs, &event);
    }

    /// Opens a file or folder with the desktop's default application.
    pub(in crate::ui) fn open_path(&self, path: &std::path::Path) -> Result<()> {
        let command = crate::platform::open_command(path.as_os_str());
        crate::launch::run::spawn(command).map_err(|e| {
            crate::error::PailuneError::Invalid(format!("could not open {}: {e}", path.display()))
        })
    }
}
