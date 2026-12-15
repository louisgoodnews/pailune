//! Profile page actions.

mod apply;
mod transfer;

use crate::db;
use crate::error::Result;
use crate::logging::{Event, EventKind, Severity};
use crate::profiles::{Profile, ops};
use crate::ui::{Level, PailuneApp, ProfileAction, StatusLine};

impl PailuneApp {
    /// Handles profile page actions.
    pub(super) fn profile_action(&mut self, action: ProfileAction) -> Result<StatusLine> {
        let line = match action {
            ProfileAction::Save(name) => self.save_profile(name.trim())?,
            ProfileAction::Load(name) => self.load_profile(&name)?,
            ProfileAction::Delete(name) => {
                self.confirm = None;
                db::profiles::delete(&self.conn, &name)?;
                self.log_profile(&format!("deleted profile '{name}'"));
                StatusLine::new(Level::Success, format!("Profile '{name}' deleted"))
            }
            ProfileAction::Export(name) => self.export_profile(&name)?,
            ProfileAction::Import => self.import_profile()?,
            ProfileAction::SaveOptions(name) => {
                let options = self
                    .profiles
                    .option_drafts
                    .get(&name)
                    .cloned()
                    .unwrap_or_default();
                let profile = Profile {
                    launch_options: options.trim().to_string(),
                    ..self.find(&name)?
                };
                db::profiles::save(&mut self.conn, &profile)?;
                self.log_profile(&format!(
                    "launch options of '{name}' set to {:?}",
                    profile.launch_options
                ));
                StatusLine::new(Level::Success, format!("Launch options of '{name}' saved"))
            }
        };
        self.profiles.book = db::profiles::load(&self.conn)?;
        Ok(line)
    }

    /// A copy of the profile called `name`.
    fn find(&self, name: &str) -> Result<Profile> {
        ops::find(&self.profiles.book, name).cloned()
    }

    /// Journals a profile event.
    fn log_profile(&self, message: &str) {
        self.journal(Event::new(
            Severity::Info,
            EventKind::Profile,
            None,
            message,
        ));
    }
}
