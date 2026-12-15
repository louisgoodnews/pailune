//! Rescanning the staging folder for mods that were added outside Pailune.

use crate::error::Result;
use crate::mod_engine::registry;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Merges the staging folder into the registry and reports what changed.
    pub(super) fn rescan(&mut self) -> Result<Option<StatusLine>> {
        let now = crate::db::now();
        let staging = self.paths.staging.clone();
        let scan = registry::scan(&staging)?;
        let before: Vec<String> = self.registry.mods.iter().map(|m| m.name.clone()).collect();
        self.update_registry(|r| Ok(registry::merge(r, &scan, now)))?;
        let mods = &self.registry.mods;
        let added = mods.iter().filter(|m| !before.contains(&m.name)).count();
        let gone = before
            .iter()
            .filter(|b| !mods.iter().any(|m| &m.name == *b))
            .count();
        let text = format!(
            "{} mod(s) in staging — {added} new, {gone} gone",
            mods.len()
        );
        self.notices = std::mem::take(&mut self.notices).push(
            Level::Info,
            "Scan complete",
            &text,
            crate::db::now(),
            std::time::Instant::now(),
        );
        Ok(Some(StatusLine::new(Level::Info, text)))
    }
}
