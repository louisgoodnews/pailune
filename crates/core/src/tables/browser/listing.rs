//! Lists the tables available in the game's 0008 archive group.

use super::types::TableSummary;
use crate::error::{PailuneError, Result};
use crate::paz::pamt;
use crate::tables::table as lookup_layout;
use std::fs;
use std::path::Path;

/// Lists all table names available in the game's 0008 archive group.
pub fn list_tables(game_dir: &Path) -> Result<Vec<TableSummary>> {
    let group_dir = game_dir.join("0008");
    let pamt_path = group_dir.join("0.pamt");
    let pamt_bytes = fs::read(&pamt_path)
        .map_err(|e| PailuneError::Invalid(format!("could not read 0.pamt: {e}")))?;
    let index = pamt::parse("0008", &pamt_bytes)?;

    let mut names = Vec::new();
    for path in index.files.keys() {
        if let Some(stem) = path
            .strip_prefix("gamedata/binarystaticinfo__/bin/")
            .and_then(|p| p.strip_suffix(".staticinfobody"))
        {
            names.push(stem.to_string());
        }
    }
    names.sort();
    let summaries = names
        .into_iter()
        .map(|stem| {
            let layout = lookup_layout(&stem);
            let has_layout = layout.is_some();
            let verified_fields = layout.map(|l| l.fields.len()).unwrap_or(0);
            TableSummary {
                stem,
                has_layout,
                verified_fields,
            }
        })
        .collect();
    Ok(summaries)
}
