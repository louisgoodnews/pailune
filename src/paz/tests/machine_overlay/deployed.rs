//! Read-only check of the overlay Pailune deployed into the local game, against
//! the vanilla files it shadows (`cargo test deployed_overlay -- --ignored --nocapture`).

use crate::paz::{extract, pamt, papgt};
use std::fs;

/// Compares each file of the deployed overlay with the vanilla files of the same
/// name, and prints how many bytes differ.
#[test]
#[ignore = "reads the local game installation"]
fn deployed_overlay_against_vanilla() {
    let game = crate::steam::library::find_game(crate::config::CRIMSON_DESERT_APP_ID).unwrap();
    let table = papgt::parse(&fs::read(game.join("meta/0.papgt")).unwrap()).unwrap();
    let order: Vec<_> = table.groups.iter().map(|g| g.name.clone()).collect();
    println!("papgt order: {order:?}");
    let overlay = game.join("0100");
    let Ok(bytes) = fs::read(overlay.join("0.pamt")) else {
        println!(
            "SKIPPED: no deployed overlay at {} on this machine (group 0100 is absent)",
            overlay.display()
        );
        return;
    };
    let index = pamt::parse("0100", &bytes).unwrap();
    for (path, record) in &index.files {
        println!("overlay: {path} {record:?}");
        let ours = extract::extract(&overlay, path, record).unwrap();
        let name = path.rsplit('/').next().unwrap();
        // Every vanilla group that holds a file with this name.
        for group in order.iter().filter(|g| *g != "0100") {
            compare_group(&game, group, name, &ours);
        }
    }
}

/// Compares one overlay file with the vanilla files of one group that have the same name.
fn compare_group(game: &std::path::Path, group: &str, name: &str, ours: &[u8]) {
    let dir = game.join(group);
    let Ok(bytes) = fs::read(dir.join("0.pamt")) else {
        return;
    };
    let Ok(vanilla) = pamt::parse(group, &bytes) else {
        return;
    };
    for (vpath, vrec) in vanilla.files.iter().filter(|(p, _)| p.ends_with(name)) {
        let theirs = extract::extract(&dir, vpath, vrec).unwrap();
        let diffs: Vec<usize> = (0..ours.len().min(theirs.len()))
            .filter(|i| ours[*i] != theirs[*i])
            .collect();
        println!(
            "  vanilla {group}/{vpath} {vrec:?}: len {} vs {}, {} differing bytes, first {:?}",
            theirs.len(),
            ours.len(),
            diffs.len(),
            diffs.iter().take(8).collect::<Vec<_>>()
        );
    }
}
