//! Read-only checks of the table reader against the installed game.

use crate::patch::table;
use crate::paz::{extract, pamt};
use std::fs;

/// Reads the installed `iteminfo` table and checks its key size and record count.
#[test]
#[ignore = "reads the local game installation"]
fn reads_the_item_table() {
    let game = crate::steam::library::find_game(crate::config::CRIMSON_DESERT_APP_ID)
        .expect("game installed");
    let group = game.join("0008");
    let index = pamt::parse("0008", &fs::read(group.join("0.pamt")).unwrap()).unwrap();
    let base = "gamedata/binarystaticinfo__/bin/iteminfo";
    let read = |ext: &str| {
        let vpath = format!("{base}.{ext}");
        extract::extract(&group, &vpath, &index.files[&vpath]).unwrap()
    };
    let (header, body) = (read("staticinfoheader"), read("staticinfobody"));
    let table = table::parse_index(&header, &body).expect("index tiles");
    let anchors = table.name_anchors(&body);
    println!(
        "key size {}, {} records, {} names, e.g. {:?}",
        table.key_size,
        table.offsets.len(),
        anchors.len(),
        anchors.keys().take(3).collect::<Vec<_>>()
    );
    // The installed build has 7,073 iteminfo records (7,068 was the count before the
    // game files changed on 2026-12-17; 6,816 was the 2.3.2 count).
    assert_eq!((table.key_size, table.offsets.len()), (4, 7073));
    assert!(
        anchors.len() > 6000,
        "nearly every record has a readable name"
    );
    assert!(
        anchors
            .keys()
            .all(|n| !n.is_empty() && n.chars().all(|c| !c.is_control()))
    );
}
