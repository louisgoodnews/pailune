//! Adding a field or byte change from the Data Browser to a staged JSON mod.

use super::document::load_mod_document;
use super::field::set_field_intent;
use super::raw::raw_change;
use crate::error::{PailuneError, Result};
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Adds a field or byte change directly from the Data Browser to a staged JSON mod.
    #[allow(clippy::too_many_arguments)]
    pub fn add_browser_change_to_mod(
        &mut self,
        mod_name: &str,
        table_stem: &str,
        record_name: &str,
        record_key: u64,
        field_name: Option<&str>,
        new_value: &str,
        is_raw: bool,
        rel_offset: usize,
        original_hex: &str,
    ) -> Result<Option<StatusLine>> {
        let clean = crate::mod_engine::install::sanitize_name(mod_name);
        if clean.is_empty() {
            return Err(PailuneError::Invalid("Mod name cannot be empty".into()));
        }
        let mod_dir = self.paths.staging.join(&clean);
        std::fs::create_dir_all(&mod_dir)
            .map_err(|e| PailuneError::Invalid(format!("Could not create mod directory: {e}")))?;
        let (file_path, mut doc) = load_mod_document(&mod_dir, &clean)?;
        let game_file = format!("gamedata/binarystaticinfo__/bin/{table_stem}.staticinfobody");
        if !is_raw && let Some(field) = field_name {
            set_field_intent(
                &mut doc,
                &game_file,
                record_key,
                record_name,
                field,
                new_value,
            )?;
        } else {
            raw_change(
                &mut doc,
                &game_file,
                record_key,
                record_name,
                rel_offset,
                original_hex,
                new_value,
            )?;
        }
        let json_text = crate::patch::document::pretty(&doc);
        std::fs::write(&file_path, json_text)
            .map_err(|e| PailuneError::Invalid(format!("Could not write mod file: {e}")))?;

        let now = crate::db::now();
        let staging = self.paths.staging.clone();
        let scan = crate::mod_engine::registry::scan(&staging)?;
        self.update_registry(|r| Ok(crate::mod_engine::registry::merge(r, &scan, now)))?;
        let _ = crate::db::mods::record_install(&self.conn, &clean, "modified", None, now);
        self.select(clean.clone())?;

        let label = if is_raw {
            format!("raw bytes @+{rel_offset}")
        } else {
            field_name.unwrap_or("field").to_string()
        };

        self.notices = std::mem::take(&mut self.notices).push(
            Level::Success,
            "Change added to mod",
            &format!("Added change on {record_name} ({label}) to mod '{clean}'"),
            crate::db::now(),
            std::time::Instant::now(),
        );

        Ok(Some(StatusLine::new(
            Level::Success,
            format!("Added change on {record_name} to mod '{clean}'"),
        )))
    }
}
