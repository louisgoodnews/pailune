//! Checks that every shipped table layout decodes every record of the installed game.

use super::game_dir;
use crate::paz::{extract, pamt};
use std::fs;

/// Every shipped table layout decodes every record of the installed game.
#[test]
#[ignore = "reads the local game installation"]
fn shipped_table_layouts_match_the_game() {
    let dir = game_dir().join("0008");
    let index = pamt::parse("0008", &fs::read(dir.join("0.pamt")).unwrap()).unwrap();
    let layouts = crate::tables::tests::layouts();
    let mut failures = Vec::new();
    layouts.tables.iter().for_each(|(name, table)| {
        let path = format!("gamedata/binarystaticinfo__/bin/{name}.staticinfobody");
        let head = path.replace("body", "header");
        let read = |p: &str| extract::extract(&dir, p, &index.files[p]).unwrap();
        if let Err(err) = crate::tables::verify(table, &read(&head), &read(&path)) {
            failures.push(err.to_string());
        }
    });
    println!(
        "{} layouts checked, {} failed",
        layouts.tables.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}
