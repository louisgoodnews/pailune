//! Dry-run verification of JSON mods against installed game files.
//!
//! Checks format-2 byte patches and format-3 field intents against the actual
//! game files before Apply:
//! - Records and fields exist in the target table
//! - Original bytes match the bytes installed on disk
//! - Table modifications preserve their byte length
//! - Changes do not overlap each other within the same file

mod patch;
mod replace;
mod types;

use patch::Claims;
use patch::Target;
pub use patch::check_patch_data;
use patch::overlaps;
use replace::check_insert;
use replace::check_replace;
pub use types::DryRunStatus;
pub use types::ModDryRun;
pub use types::PatchDryRun;
pub use types::RebaseSuggestion;

use super::JsonMod;
use crate::formats::source::TableSource;
use std::path::Path;

/// Counts the verified and the failed statuses; skipped ones count as neither.
fn tally<'a>(statuses: impl Iterator<Item = &'a DryRunStatus>) -> (usize, usize) {
    statuses.fold((0, 0), |(passed, failed), status| match status {
        DryRunStatus::Verified => (passed + 1, failed),
        DryRunStatus::Failed(_) => (passed, failed + 1),
        DryRunStatus::Skipped(_) => (passed, failed),
    })
}

/// Verifies a JSON mod against the game installation on disk. `tables` supplies
/// the game's data tables (see [`TableSource`]).
pub fn check_mod(game_dir: &Path, json_mod: &JsonMod, tables: &dyn TableSource) -> ModDryRun {
    let mut patches = Vec::with_capacity(json_mod.patches.len());
    let mut total = 0;
    let mut passed = 0;
    let mut failed = 0;

    for patch in &json_mod.patches {
        total += patch.changes.len() + patch.fields.len();

        let norm_file = patch.game_file.replace('\\', "/");
        let stem = norm_file
            .rsplit('/')
            .next()
            .unwrap_or(&norm_file)
            .split('.')
            .next()
            .unwrap_or("");

        // Check if table in archive group 0008
        let patch_res = if let Ok((header, body)) = tables.read_table_raw(game_dir, stem) {
            check_patch_data(patch, Some(&header), &body, true, tables)
        } else if let Ok(data) = std::fs::read(game_dir.join(&patch.game_file)) {
            check_patch_data(patch, None, &data, false, tables)
        } else {
            PatchDryRun {
                file_name: patch.game_file.clone(),
                file_found: false,
                changes: vec![
                    DryRunStatus::Skipped(
                        "Game file not found in archives or game folder".into()
                    );
                    patch.changes.len()
                ],
                intents: vec![
                    DryRunStatus::Skipped(
                        "Game file not found in archives or game folder".into()
                    );
                    patch.fields.len()
                ],
                rebases: std::collections::HashMap::new(),
            }
        };

        let (ok, bad) = tally(patch_res.changes.iter().chain(&patch_res.intents));
        passed += ok;
        failed += bad;

        patches.push(patch_res);
    }

    ModDryRun {
        patches,
        total,
        passed,
        failed,
    }
}

#[cfg(test)]
pub(crate) mod tests;
