//! Judges each shipped layout against installed tables, and builds the report.

use super::types::{LayoutEntry, LayoutReport, Verdict};
use crate::error::Result;
use crate::tables::registry::layouts;
use crate::tables::{Table, verify};
use std::path::Path;

/// The verdict of one layout against one installed table. It matches only when
/// the layout decodes every record exactly, as [`verify`] requires; any other
/// failure, including an unreadable index, is a mismatch.
pub(crate) fn judge(table: &Table, header: &[u8], body: &[u8]) -> Verdict {
    match verify(table, header, body) {
        Ok(()) => Verdict::Matches,
        Err(err) => Verdict::Mismatch(err.to_string()),
    }
}

/// The report over every shipped layout. `source` gives the header and body of
/// a table by name; a table it cannot supply is reported as unreadable.
pub(crate) fn report(source: impl Fn(&str) -> Result<(Vec<u8>, Vec<u8>)>) -> LayoutReport {
    let entries = layouts()
        .tables
        .iter()
        .map(|(stem, table)| LayoutEntry {
            table: stem.clone(),
            class: table.class.clone(),
            verdict: match source(stem) {
                Ok((header, body)) => judge(table, &header, &body),
                Err(err) => Verdict::Unreadable(err.to_string()),
            },
        })
        .collect();
    LayoutReport {
        game_version: layouts().game_version.clone(),
        entries,
    }
}

/// The report for the game installed in `game_dir`, reading each table from
/// archive group 0008. Read-only: nothing is written.
pub(crate) fn game_report(game_dir: &Path) -> LayoutReport {
    report(|stem| crate::tables::browser::read_table_raw(game_dir, stem))
}
