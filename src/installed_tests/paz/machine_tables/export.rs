//! Exports the installed game's decoded data tables for layout research.

use super::game_dir;
use crate::paz::{extract, pamt};
use std::fs;

/// Exports the installed game's decoded data tables into
/// `PYLUNE_TABLES_OUT=<dir>` for `tools/table-layouts/` (never committed).
#[test]
#[ignore = "reads the local game installation"]
fn export_tables_for_layout_research() {
    let Ok(out) = std::env::var("PYLUNE_TABLES_OUT") else {
        return;
    };
    let dir = game_dir().join("0008");
    let index = pamt::parse("0008", &fs::read(dir.join("0.pamt")).unwrap()).unwrap();
    index
        .files
        .iter()
        .filter(|(p, _)| p.contains("binarystaticinfo__/bin/") && !p.contains("/misc/"))
        .for_each(|(path, record)| {
            let data = extract::extract(&dir, path, record).unwrap();
            let name = path.rsplit('/').next().unwrap();
            fs::write(std::path::Path::new(&out).join(name), data).unwrap();
        });
}
