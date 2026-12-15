//! Dry run: checking mod intents and changes against the game's data before
//! they are applied.

/// Dry run verifies a valid intent and reports an unknown field as failed.
#[test]
fn dry_run_verifies_intents_and_detects_errors() {
    use crate::patch::FilePatch;
    use crate::patch::dry_run::{DryRunStatus, check_patch_data};
    use crate::tables::format3::Intent;

    let key = 0x0601u16;
    let price = 1500u64;

    // Body: key (u16) | u32 name_len | name | payload
    let name = "target_01";
    let mut payload = Vec::new();
    payload.push(0); // _isBlocked (false)
    payload.extend_from_slice(&price.to_le_bytes()); // _increasePrice
    payload.push(1);

    let body = [
        &key.to_le_bytes()[..],
        &(name.len() as u32).to_le_bytes(),
        name.as_bytes(),
        &payload,
    ]
    .concat();

    // WantedInfo header index: 1 record, key_size = 2, offset = 0
    let header = [
        &1u16.to_le_bytes()[..],
        &key.to_le_bytes(),
        &0u32.to_le_bytes(),
    ]
    .concat();

    let valid_patch = FilePatch {
        game_file: "gamedata/binarystaticinfo__/bin/wantedinfo.staticinfobody".into(),
        signature: None,
        changes: Vec::new(),
        fields: vec![Intent {
            entry: Some("target_01".into()),
            key: Some(key as u64),
            field: Some("_increasePrice".into()),
            op: "set".into(),
            new: serde_json::json!(9999),
            old: None,
            matches: None,
        }],
    };

    let res = check_patch_data(
        &valid_patch,
        Some(&header),
        &body,
        true,
        &crate::tables::GameTables,
    );
    assert_eq!(res.intents.len(), 1);
    assert_eq!(res.intents[0], DryRunStatus::Verified);

    let invalid_patch = FilePatch {
        game_file: "gamedata/binarystaticinfo__/bin/wantedinfo.staticinfobody".into(),
        signature: None,
        changes: Vec::new(),
        fields: vec![Intent {
            entry: Some("target_01".into()),
            key: Some(key as u64),
            field: Some("_nonExistentField".into()),
            op: "set".into(),
            new: serde_json::json!(123),
            old: None,
            matches: None,
        }],
    };

    let res_err = check_patch_data(
        &invalid_patch,
        Some(&header),
        &body,
        true,
        &crate::tables::GameTables,
    );
    assert_eq!(res_err.intents.len(), 1);
    assert!(matches!(res_err.intents[0], DryRunStatus::Failed(_)));
}
