//! Mod list export and import (B-12).

mod files;
mod missing;

use crate::error::Result;
use crate::modlist::{self, apply::apply, apply::place_new};
use crate::ui::state::ListImport;
use crate::ui::{Level, ModListAction, PailuneApp, StatusLine};

impl PailuneApp {
    /// Handles mod list intents.
    pub(super) fn modlist_action(&mut self, action: ModListAction) -> Result<Option<StatusLine>> {
        match action {
            ModListAction::Export => self.export_list(),
            ModListAction::Import => self.import_list(),
            ModListAction::DownloadMissing => self.download_missing().map(Some),
            ModListAction::OpenMissing(index) => self.open_missing(index).map(|()| None),
            ModListAction::CloseMissing => {
                self.mods.list_import = None;
                Ok(None)
            }
        }
    }

    /// Applies a list to the installed mods and remembers what is missing.
    pub fn apply_list(&mut self, list: modlist::ModList) -> Result<StatusLine> {
        // Computed inside the write transaction, from the stored list: the
        // in-memory copy may lag behind a job that just installed a mod.
        let mut outcome = None;
        self.update_registry(|r| {
            let applied = apply(&list, r);
            let next = applied.registry.clone();
            outcome = Some(applied);
            Ok(next)
        })?;
        let outcome = outcome.expect("update ran the closure");
        let missing = outcome.missing.len();
        self.mods.list_import = (missing > 0).then_some(ListImport {
            list,
            missing: outcome.missing,
        });
        let text = format!("Mod list applied to {} mod(s)", outcome.matched);
        Ok(match missing {
            0 => StatusLine::new(Level::Success, format!("{text} — press Apply")),
            n => StatusLine::new(
                Level::Warning,
                format!("{text}; {n} not installed — see the list of missing mods"),
            ),
        })
    }

    /// After an install: newly installed mods of the pending list take their
    /// place; changes made since the import are kept.
    pub(super) fn reapply_pending_list(&mut self) {
        let Some(pending) = self.mods.list_import.take() else {
            return;
        };
        let mut outcome = None;
        let updated = self.update_registry(|r| {
            let placed = place_new(&pending.list, r, &pending.missing);
            let next = placed.registry.clone();
            outcome = Some(placed);
            Ok(next)
        });
        let outcome = match (updated, outcome) {
            (Ok(_), Some(outcome)) => outcome,
            (Err(err), _) => {
                self.status = StatusLine::new(Level::Error, err.to_string());
                self.mods.list_import = Some(pending);
                return;
            }
            (Ok(_), None) => return,
        };
        if outcome.matched > 0 {
            self.status = StatusLine::new(
                Level::Success,
                format!("Placed {} mod(s) from the mod list", outcome.matched),
            );
        }
        self.mods.list_import = (!outcome.missing.is_empty()).then_some(ListImport {
            list: pending.list,
            missing: outcome.missing,
        });
    }
}
