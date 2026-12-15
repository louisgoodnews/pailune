//! Writing a file of an installed mod, and importing mods from disk.

use crate::error::{PailuneError, Result};
use crate::jobs::JobKind;
use crate::ui::{Level, PailuneApp, StatusLine};
use std::path::PathBuf;

impl PailuneApp {
    /// Writes a settings or patch file of a staged mod, and says when it takes effect.
    pub(super) fn save_mod_file(
        &mut self,
        path: PathBuf,
        text: String,
    ) -> Result<Option<StatusLine>> {
        // Only files of staged mods; deployed links point at them.
        let escapes = path
            .components()
            .any(|c| c == std::path::Component::ParentDir);
        if escapes || !path.starts_with(&self.paths.staging) {
            return Err(PailuneError::Invalid(
                "not a file of an installed mod".into(),
            ));
        }
        std::fs::write(&path, text)
            .map_err(|e| PailuneError::Invalid(format!("{}: {e}", path.display())))?;
        crate::db::links::restamp_shared(&self.conn, &path)?;
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        // Packed content (JSON patches) reaches the game only through
        // the archive group Apply rebuilds.
        let packed = crate::mod_engine::plan::placement(
            path.strip_prefix(&self.paths.staging).unwrap_or(&path),
        ) == crate::mod_engine::plan::Placement::JsonPatch;
        if packed {
            crate::db::mods::bump_revision(&self.conn)?;
        }
        let when = match (packed, cfg!(windows)) {
            (true, _) => "press Apply to rebuild the game's data",
            (false, true) => "press Apply to copy it into the game",
            (false, false) => "it applies the next time the game starts",
        };
        Ok(Some(StatusLine::new(
            Level::Success,
            format!("Saved {name} — {when}"),
        )))
    }

    /// Queues one import job per source; they run in parallel.
    pub(super) fn import(&mut self, sources: Vec<PathBuf>) -> StatusLine {
        let count = sources.len();
        sources.into_iter().for_each(|source| {
            self.submit(JobKind::Import {
                source,
                replace: None,
            });
        });
        match count {
            0 => StatusLine::new(Level::Info, "Import cancelled"),
            n => StatusLine::new(
                Level::Info,
                format!("Importing {n} mod(s) in the background…"),
            ),
        }
    }
}
