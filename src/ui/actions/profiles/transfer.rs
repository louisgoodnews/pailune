//! Exporting a profile to a JSON file and importing one from a file.

use crate::db;
use crate::error::Result;
use crate::profiles::Profile;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Writes a profile to a JSON file chosen by the user.
    pub(super) fn export_profile(&mut self, name: &str) -> Result<StatusLine> {
        let profile = self.find(name)?;
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{name}.pailune-profile.json"))
            .save_file()
        else {
            return Ok(StatusLine::new(Level::Info, "Export cancelled"));
        };
        let text = serde_json::to_string_pretty(&profile)?;
        std::fs::write(&path, text).map_err(|source| crate::error::PailuneError::Io {
            path: path.clone(),
            source,
        })?;
        Ok(StatusLine::new(
            Level::Success,
            format!("Profile '{name}' exported to {}", path.display()),
        ))
    }

    /// Reads a profile file; a name clash gets a numbered suffix.
    pub(super) fn import_profile(&mut self) -> Result<StatusLine> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Pailune profile", &["json"])
            .pick_file()
        else {
            return Ok(StatusLine::new(Level::Info, "Import cancelled"));
        };
        let text =
            std::fs::read_to_string(&path).map_err(|source| crate::error::PailuneError::Io {
                path: path.clone(),
                source,
            })?;
        let profile: Profile = serde_json::from_str(&text)?;
        let taken = |n: &str| self.profiles.book.profiles.iter().any(|p| p.name == n);
        let name = (1..)
            .map(|i| match i {
                1 => profile.name.clone(),
                i => format!("{} ({i})", profile.name),
            })
            .find(|n| !taken(n))
            .unwrap_or_default();
        db::profiles::save(
            &mut self.conn,
            &Profile {
                name: name.clone(),
                ..profile
            },
        )?;
        self.log_profile(&format!(
            "imported profile '{name}' from {}",
            path.display()
        ));
        Ok(StatusLine::new(
            Level::Success,
            format!("Profile '{name}' imported — load it to use it"),
        ))
    }
}
