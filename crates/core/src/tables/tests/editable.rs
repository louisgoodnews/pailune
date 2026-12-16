//! Tests of the editable gate: which fields mods may set by name.

use super::set;
use crate::tables::format3::resolve;
use crate::tables::*;

/// One record table of `key_size` bytes per key, holding `payload` as its only record.
fn one_record(key_size: usize, key: u32, payload: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut header = vec![2, 0];
    let mut body = Vec::new();
    header.extend_from_slice(&key.to_le_bytes()[..key_size]);
    header.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(&key.to_le_bytes()[..key_size]);
    body.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(payload);
    // A second record so the header holds two entries, as in the real tables.
    let second = key.wrapping_add(1);
    header.extend_from_slice(&second.to_le_bytes()[..key_size]);
    header.extend_from_slice(&(body.len() as u32).to_le_bytes());
    body.extend_from_slice(&second.to_le_bytes()[..key_size]);
    body.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(payload);
    (header, body)
}

#[test]
fn inferred_fixed_fields_are_refused_by_name() {
    // crafttoolgroupinfo: _isBlocked, _craftToolType, _ignoreReduceMaterialCountBuff, two lists.
    let payload = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let (header, body) = one_record(2, 0x0701, &payload);
    let (changes, failed) = resolve(
        "crafttoolgroupinfo.pabgb",
        &header,
        &body,
        &[set(0x0701, "_craftToolType", serde_json::json!(2))],
    );
    assert!(changes.is_empty(), "{changes:?}");
    assert!(failed[0].contains("not proven yet"), "{failed:?}");

    // npcactivitygroupinfo: _isBlocked, _useContentsOnly, _selfConditionInfo (fixed:4), _totalRate, one list.
    let payload = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let (header, body) = one_record(4, 0x0801, &payload);
    let (changes, failed) = resolve(
        "npcactivitygroupinfo.pabgb",
        &header,
        &body,
        &[set(0x0801, "_selfConditionInfo", serde_json::json!(7))],
    );
    assert!(changes.is_empty(), "{changes:?}");
    assert!(failed[0].contains("not proven yet"), "{failed:?}");
}

#[test]
fn name_uncertain_lists_are_refused_by_name() {
    let payload = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let (header, body) = one_record(2, 0x0701, &payload);
    let intents = [
        set(0x0701, "_craftToolInfoList", serde_json::json!([])),
        set(0x0701, "_materialInventoryInfoList", serde_json::json!([])),
    ];
    let (changes, failed) = resolve("crafttoolgroupinfo.pabgb", &header, &body, &intents);
    assert!(changes.is_empty(), "{changes:?}");
    assert_eq!(failed.len(), 2, "{failed:?}");
    assert!(
        failed.iter().all(|f| f.contains("not proven yet")),
        "{failed:?}"
    );
}

#[test]
fn every_name_uncertain_list_of_charactergroupinfo_is_refused() {
    let table = table("charactergroupinfo").expect("charactergroupinfo layout");
    let uncertain: Vec<_> = table
        .fields
        .iter()
        .filter(|f| f.shape.starts_with("list") && !f.name_certain)
        .collect();
    // Five list:4, two list:2 and three list:1 fields.
    assert_eq!(uncertain.len(), 10);
    for field in uncertain {
        assert!(
            !field.editable(table.has_unique_shape(field)),
            "{} must be refused by name",
            field.name
        );
    }
}

#[test]
fn a_name_uncertain_list_with_a_unique_shape_stays_editable() {
    // dyecolorgroupinfo has one list:22, so its shape alone names it.
    let table = table("dyecolorgroupinfo").expect("dyecolorgroupinfo layout");
    let field = table
        .fields
        .iter()
        .find(|f| f.name == "_dyeColorDataList")
        .expect("list field");
    assert!(!field.name_certain);
    assert!(field.editable(table.has_unique_shape(field)));
}
