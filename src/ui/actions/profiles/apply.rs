//! Saving, loading and deleting profiles against the mod registry.

use crate::db;
use crate::error::{PailuneError, Result};
use crate::profiles::ops;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Saves the current selection as a profile (overwriting keeps its options).
    pub(super) fn save_profile(&mut self, name: &str) -> Result<StatusLine> {
        if name.is_empty() {
            return Err(PailuneError::Invalid(
                "profile name must not be empty".into(),
            ));
        }
        // Overwriting keeps the profile's launch options.
        let options = self
            .find(name)
            .map(|p| p.launch_options)
            .unwrap_or_default();
        db::profiles::save(
            &mut self.conn,
            &ops::capture(name, &self.registry, &options),
        )?;
        db::profiles::set_active(&self.conn, Some(name))?;
        self.profiles.name_draft.clear();
        self.log_profile(&format!("saved profile '{name}'"));
        Ok(StatusLine::new(
            Level::Success,
            format!("Profile '{name}' saved"),
        ))
    }

    /// Applies a profile to the mod list.
    pub(super) fn load_profile(&mut self, name: &str) -> Result<StatusLine> {
        let profile = self.find(name)?;
        let (_, outcome) = ops::apply(&profile, &self.registry);
        self.update_registry(|r| Ok(ops::apply(&profile, r).0))?;
        db::profiles::set_active(&self.conn, Some(name))?;
        // A pending mod list belonged to the setup that was just replaced.
        self.mods.list_import = None;
        self.log_profile(&format!("loaded profile '{name}'"));
        Ok(match outcome.missing.as_slice() {
            [] => StatusLine::new(
                Level::Success,
                format!("Profile '{name}' loaded — press Apply"),
            ),
            missing => StatusLine::new(
                Level::Warning,
                format!(
                    "Profile '{name}' loaded; not staged anymore: {}",
                    missing.join(", ")
                ),
            ),
        })
    }
}
