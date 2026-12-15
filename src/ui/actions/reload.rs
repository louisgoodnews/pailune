//! Re-reading what jobs may have changed, and the recent events of the Log tab.

use crate::db;
use crate::error::Result;
use crate::ui::PailuneApp;

impl PailuneApp {
    /// Re-reads everything jobs may have changed.
    pub(in crate::ui) fn reload(&mut self) -> Result<()> {
        self.registry = db::mods::load(&self.conn)?;
        self.profiles.book = db::profiles::load(&self.conn)?;
        self.mods.trash = crate::mod_engine::trash::list(&self.paths.trash);
        self.backups = crate::app_backup::create::list(&self.paths.backups);
        self.save_backups = crate::save_backup::list(&self.paths.save_backups);
        self.save_slots = crate::save_backup::save_dir(self.info.prefix_dir.as_deref())
            .map(|dir| {
                // Finish an interrupted save restore before reading the slots.
                if let Err(err) = crate::save_backup::recover(&dir) {
                    tracing::warn!(%err, "could not recover an interrupted save restore");
                }
                crate::savefile::slots::slots(&dir)
            })
            .unwrap_or_default();
        let selected_gone = self
            .mods
            .selected
            .as_ref()
            .is_some_and(|name| self.registry.mods.iter().all(|m| &m.name != name));
        if selected_gone {
            self.mods.selected = None;
            self.mods.details = None;
            self.mods.readme = None;
        }
        // Keep the details panel in step with updates and re-imports (A-22).
        if let Some(name) = self.mods.selected.clone() {
            let details = crate::mod_engine::info::details(
                &self.paths.staging.join(&name),
                self.variant_of(&name).as_deref(),
            )?;
            self.mods.details = Some((name, details));
        }
        self.refresh_log()
    }

    /// Loads recent journal events for the Log tab.
    pub(in crate::ui) fn refresh_log(&mut self) -> Result<()> {
        let filter = self
            .mods
            .selected
            .as_deref()
            .filter(|_| self.log.only_selected);
        self.log.events = db::events::recent(&self.conn, 500, filter)?;
        Ok(())
    }
}
