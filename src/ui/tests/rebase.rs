//! Format 2 rebasing: moving a change's offset when the entry it patches
//! has moved in the table.

/// A format 2 change whose entry moved is rebased to the new offset.
#[test]
fn rebase_format2_offset_after_table_move() {
    use crate::patch::dry_run::{DryRunStatus, check_patch_data};
    use crate::patch::{Anchor, Change, Edit, FilePatch};

    // Body with entry "Potion" followed by payload: 0xaa, 0xbb at offset +4 instead of +0
    let key = 10u16;
    let name = "Potion";
    let payload = vec![0x00, 0x00, 0x00, 0x00, 0xaa, 0xbb]; // bytes moved 4 bytes ahead!

    let body = [
        &key.to_le_bytes()[..],
        &(name.len() as u32).to_le_bytes(),
        name.as_bytes(),
        &payload,
    ]
    .concat();

    let header = [
        &1u16.to_le_bytes()[..],
        &key.to_le_bytes(),
        &0u32.to_le_bytes(),
    ]
    .concat();

    // Patch assumed rel_offset was 0
    let patch = FilePatch {
        game_file: "test.staticinfobody".into(),
        signature: None,
        changes: vec![Change {
            anchor: Anchor::Entry {
                name: "Potion".into(),
                rel_offset: 0,
            },
            edit: Edit::Replace {
                original: Some(vec![0xaa, 0xbb]),
                patched: vec![0x11, 0x22],
            },
            label: "potion effect".into(),
        }],
        fields: Vec::new(),
    };

    let res = check_patch_data(
        &patch,
        Some(&header),
        &body,
        true,
        &crate::tables::GameTables,
    );
    assert_eq!(res.changes.len(), 1);
    assert!(matches!(res.changes[0], DryRunStatus::Failed(_)));
    // Should detect rebase suggestion at +4
    let sug = res.rebases.get(&0).expect("rebase suggestion");
    assert_eq!(sug.entry_name, "Potion");
    assert_eq!(sug.old_offset, 0);
    assert_eq!(sug.new_offset, 4);

    // Apply rebase rewrite
    let original_json = r#"{
      "format": 2,
      "patches": [{
        "game_file": "test.staticinfobody",
        "changes": [{
          "entry": "Potion",
          "rel_offset": 0,
          "original": "aabb",
          "patched": "1122"
        }]
      }]
    }"#;

    let rebased_json =
        crate::patch::document::rebase_offset(original_json, 0, 0, sug.new_offset).unwrap();
    assert!(rebased_json.contains("\"rel_offset\": 4"));
}
