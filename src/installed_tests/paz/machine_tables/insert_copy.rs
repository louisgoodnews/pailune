//! Inserts a copy of a real item record into the installed item table, in memory.
//! Read-only: the game files are read and nothing is written.

use super::game_dir;
use crate::formats::table::{NewRecord, insert_record};
use crate::paz::{extract, pamt};
use crate::tables::records;
use std::fs;

/// Copies `Pyeonjeon_Arrow` under a new key and name, and checks the table still
/// reads back with the new record at the end and every other record unchanged.
#[test]
#[ignore = "reads the local game installation"]
fn inserted_copy_of_a_real_item_reads_back() {
    let dir = game_dir().join("0008");
    let index = pamt::parse("0008", &fs::read(dir.join("0.pamt")).unwrap()).unwrap();
    let read = |p: &str| extract::extract(&dir, p, &index.files[p]).unwrap();
    let body = read("gamedata/binarystaticinfo__/bin/iteminfo.staticinfobody");
    let head = read("gamedata/binarystaticinfo__/bin/iteminfo.staticinfoheader");

    let before = records(&head, &body).unwrap();
    let source = before
        .iter()
        .find(|r| r.name == "Pyeonjeon_Arrow")
        .expect("source record present");
    let payload = body[source.payload..source.end].to_vec();
    let key = before.iter().map(|r| r.key).max().unwrap_or(0) + 1;
    let name = "Pailune_Insert_Check";

    let (new_head, new_body) = insert_record(
        &head,
        &body,
        NewRecord {
            position: before.len(),
            key,
            name,
            payload: &payload,
        },
    )
    .expect("insert accepted");

    let after = records(&new_head, &new_body).expect("table reads back");
    assert_eq!(after.len(), before.len() + 1, "one record added");
    let added = after.last().unwrap();
    assert_eq!((added.key, added.name.as_str()), (key, name));
    assert_eq!(&new_body[added.payload..added.end], payload.as_slice());

    for old in &before {
        let now = after
            .iter()
            .find(|r| r.name == old.name)
            .unwrap_or_else(|| panic!("{} lost", old.name));
        assert_eq!(
            &new_body[now.payload..now.end],
            &body[old.payload..old.end],
            "payload of {} changed",
            old.name
        );
    }
}
