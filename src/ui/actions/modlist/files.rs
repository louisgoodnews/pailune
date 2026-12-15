//! Writing the mod list to a JSON file and reading one back.

use crate::error::Result;
use crate::logging::{Event, EventKind, Severity};
use crate::modlist;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    pub(super) fn export_list(&mut self) -> Result<Option<StatusLine>> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Pailune mod list", &["json"])
            .set_file_name("pailune-modlist.json")
            .save_file()
        else {
            return Ok(None);
        };
        let list = modlist::capture(
            &self.registry,
            &self.nexus.collections,
            &self.config.nexus.domain,
            crate::db::now(),
        );
        modlist::write(&path, &list)?;
        let text = format!("Exported {} mod(s) to {}", list.mods.len(), path.display());
        self.journal(Event::new(
            Severity::Info,
            EventKind::Profile,
            None,
            text.clone(),
        ));
        Ok(Some(StatusLine::new(Level::Success, text)))
    }

    pub(super) fn import_list(&mut self) -> Result<Option<StatusLine>> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Pailune mod list", &["json"])
            .pick_file()
        else {
            return Ok(None);
        };
        let list = modlist::read(&path, &self.config.nexus.domain)?;
        self.apply_list(list).map(Some)
    }
}
