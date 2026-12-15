//! Dry run of a compiled Creator mod against the installed game, before Apply.
//!
//! Reuses the JSON mod dry run: the staged `.field.json` files are parsed and
//! checked with [`check_mod`]. Only reads: the staged files and the game files.

use crate::error::IoContext;
use crate::error::Result;
use crate::patch::dry_run::{DryRunStatus, ModDryRun, check_mod};
use crate::patch::{JsonMod, parse::parse};
use std::fs;
use std::path::{Path, PathBuf};

/// Result of checking a staged Creator mod: totals and one line per change.
#[derive(Debug, Default)]
pub struct Check {
    pub dry: ModDryRun,
    pub lines: Vec<String>,
}

/// Checks every staged `*.field.json` in `mod_dir` against the game in `game_dir`.
pub fn check_staged(mod_dir: &Path, game_dir: &Path) -> Result<Check> {
    let mut check = Check::default();
    for path in field_files(mod_dir)? {
        let text = fs::read_to_string(&path).at(&path)?;
        let json = parse(&text)?;
        let dry = check_mod(game_dir, &json, &crate::tables::GameTables);
        check.lines.extend(describe(&json, &dry));
        check.dry.total += dry.total;
        check.dry.passed += dry.passed;
        check.dry.failed += dry.failed;
        check.dry.patches.extend(dry.patches);
    }
    Ok(check)
}

/// The reason Apply is blocked, when any change is refused; `None` when none is.
pub fn refusal(dry: &ModDryRun) -> Option<String> {
    let reasons: Vec<String> = dry
        .patches
        .iter()
        .flat_map(|p| {
            p.changes
                .iter()
                .chain(p.intents.iter())
                .filter_map(move |s| match s {
                    DryRunStatus::Failed(reason) => Some(format!("{}: {reason}", p.file_name)),
                    _ => None,
                })
        })
        .collect();
    (!reasons.is_empty()).then(|| format!("{} refused: {}", reasons.len(), reasons.join("; ")))
}

/// Sorted list of the `.field.json` files directly inside a staged mod folder.
fn field_files(mod_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(mod_dir).at(mod_dir)? {
        let path = entry.at(mod_dir)?.path();
        if path.to_string_lossy().ends_with(".field.json") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// One line per change of a parsed mod: its file, its label and the check result.
fn describe(json: &JsonMod, dry: &ModDryRun) -> Vec<String> {
    json.patches
        .iter()
        .zip(&dry.patches)
        .flat_map(|(patch, res)| {
            let changes = patch
                .changes
                .iter()
                .map(|c| c.label.clone())
                .zip(&res.changes);
            let intents = patch.fields.iter().map(intent_label).zip(&res.intents);
            changes.chain(intents).map(move |(name, status)| {
                format!("{} · {name}: {}", patch.game_file, verdict(status))
            })
        })
        .collect()
}

/// Name of a field intent, as the mod author wrote it.
fn intent_label(intent: &crate::tables::format3::Intent) -> String {
    let entry = intent.entry.as_deref().unwrap_or("?");
    let field = intent.field.as_deref().unwrap_or("record");
    format!("{} {entry}.{field}", intent.op)
}

/// Short text of a check result.
fn verdict(status: &DryRunStatus) -> String {
    match status {
        DryRunStatus::Verified => "ok".into(),
        DryRunStatus::Failed(reason) => format!("refused ({reason})"),
        DryRunStatus::Skipped(reason) => format!("not checked ({reason})"),
    }
}

#[cfg(test)]
mod tests;
