//! Selecting a mod and opening its readme.

use crate::error::{PailuneError, Result};
use crate::mod_engine::info;
use crate::ui::PailuneApp;
use std::path::PathBuf;

impl PailuneApp {
    /// Selects a mod and loads its details.
    pub(crate) fn select(&mut self, name: String) -> Result<()> {
        let details = info::details(
            &self.paths.staging.join(&name),
            self.variant_of(&name).as_deref(),
        )?;
        self.mods.details = Some((name.clone(), details));
        self.mods.readme = None;
        self.mods.selected = Some(name);
        match self.log.only_selected {
            true => self.refresh_log(),
            false => Ok(()),
        }
    }

    /// Opens a readme of the selected mod.
    pub(super) fn show_readme(&mut self, rel: PathBuf) -> Result<()> {
        let name = self
            .mods
            .selected
            .clone()
            .ok_or_else(|| PailuneError::Invalid("no mod selected".into()))?;
        let text = info::read_text(&self.paths.staging.join(name).join(&rel))?;
        self.mods.readme = Some((rel, text));
        Ok(())
    }
}
