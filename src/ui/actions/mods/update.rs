//! Changing an installed mod: its variant, and its update from Nexus or a file.

use super::MOD_FILES;
use crate::error::{PailuneError, Result};
use crate::jobs::JobKind;
use crate::mod_engine::registry;
use crate::ui::{Level, PailuneApp, StatusLine, Tab};

impl PailuneApp {
    /// Chooses the variant of a multi-variant mod and selects it.
    pub(super) fn set_variant(
        &mut self,
        name: String,
        variant: String,
    ) -> Result<Option<StatusLine>> {
        self.update_registry(|r| Ok(registry::with_variant(r, &name, Some(variant.clone()))))?;
        self.select(name.clone())?;
        let what = match variant.starts_with(crate::fomod::PREFIX) {
            true => "installer options changed".to_string(),
            false => format!("option \"{variant}\""),
        };
        Ok(Some(StatusLine::new(
            Level::Info,
            format!("{name}: {what} — press Apply"),
        )))
    }

    /// Nexus mods open their file list; others ask for a replacement file.
    pub(super) fn update_mod(&mut self, name: String) -> Result<StatusLine> {
        let entry = self
            .registry
            .mods
            .iter()
            .find(|m| m.name == name)
            .cloned()
            .ok_or_else(|| PailuneError::Invalid(format!("no mod named '{name}'")))?;
        match entry.nexus {
            Some(origin) => {
                self.tab = Tab::Nexus;
                self.nexus.mod_id_draft = origin.mod_id.to_string();
                self.nexus.replace_target = Some(name.clone());
                self.submit(JobKind::FetchMod(origin.mod_id));
                Ok(StatusLine::new(
                    Level::Info,
                    format!("Pick the new file for '{name}'"),
                ))
            }
            None => {
                let picked = rfd::FileDialog::new()
                    .set_title(format!("Replacement for {name}"))
                    .add_filter("Mods", &MOD_FILES)
                    .pick_file();
                Ok(match picked {
                    Some(source) => {
                        self.submit(JobKind::Import {
                            source,
                            replace: Some(name.clone()),
                        });
                        StatusLine::new(Level::Info, format!("Updating '{name}'…"))
                    }
                    None => StatusLine::new(Level::Info, "Update cancelled"),
                })
            }
        }
    }
}
