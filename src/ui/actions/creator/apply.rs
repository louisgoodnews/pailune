//! Helpers for Creator Apply: stage the graph, check it, and say why it is blocked.

use super::check::{Check, check_staged, refusal};
use crate::error::Result;
use crate::ui::PailuneApp;
use crate::visual::compiler;

/// A graph compiled into staging and checked against the game folder.
pub(super) struct Staged {
    pub title: String,
    pub mod_name: String,
    pub check: Check,
}

impl PailuneApp {
    /// Writes the compiled mod into staging (never the game) and runs the dry run on it.
    pub(super) fn stage_and_check(&self) -> Result<Staged> {
        let compiled = compiler::compile(&self.creator.graph)?;
        let mod_dir = compiled.save_to_staging(&self.paths.staging)?;
        let check = check_staged(&mod_dir, &self.config.game.dir)?;
        Ok(Staged {
            title: compiled.title,
            mod_name: compiled.mod_name,
            check,
        })
    }
}

/// The message that blocks Apply, naming the refused changes; `None` when Apply may go on.
pub(super) fn blocked(staged: &Staged) -> Option<String> {
    refusal(&staged.check.dry)
        .map(|reason| format!("Apply blocked for '{}': {reason}", staged.title))
}
