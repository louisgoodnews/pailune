//! In-memory tables and records that the format-3 tests build.

use crate::tables::*;

/// The `CustomGearInfo` table: a `_isBlocked` bool, then a list of prefab
/// structs that each hold an id and a list of tags.
pub(super) fn custom_gear_table() -> Table {
    // Construct a table with a list of structs:
    // Record layout:
    // _isBlocked: bool (fixed:1)
    // prefabs: list:struct
    //   subfield 0: name (fixed:4, e.g. id hash)
    //   subfield 1: tags (list:4)
    let tag_field = Field {
        name: "tags".into(),
        shape: "list:4".into(),
        meaning: "int".into(),
        offset: "proven".into(),
        name_certain: true,
        subfields: Vec::new(),
    };
    let id_field = Field {
        name: "id".into(),
        shape: "fixed:4".into(),
        meaning: "int".into(),
        offset: "proven".into(),
        name_certain: true,
        subfields: Vec::new(),
    };
    let prefabs_field = Field {
        name: "prefabs".into(),
        shape: "list:struct".into(),
        meaning: "list".into(),
        offset: "proven".into(),
        name_certain: true,
        subfields: vec![id_field, tag_field],
    };
    let blocked_field = Field {
        name: "_isBlocked".into(),
        shape: "fixed:1".into(),
        meaning: "bool".into(),
        offset: "proven".into(),
        name_certain: true,
        subfields: Vec::new(),
    };

    let table = Table {
        class: "CustomGearInfo".into(),
        key_size: 4,
        records: 2,
        partial: false,
        fields: vec![blocked_field, prefabs_field],
    };
    table
}

/// The `DropSet` records: two sets of drop entries, as the shipped layout
/// describes them. Returns the header, the body and the first payload.
pub(super) fn dropset_records() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    // Build Entry helper (64 bytes)
    let make_entry = |item_key: u32, rate: u32, min_count: u64, max_count: u64| {
        let mut entry = Vec::with_capacity(64);
        entry.push(1u8); // _entryType
        entry.extend_from_slice(&item_key.to_le_bytes()); // _itemKey (4 bytes)
        entry.extend_from_slice(&[0u8; 21]); // _pad1 (21 bytes)
        entry.extend_from_slice(&rate.to_le_bytes()); // _dropRate (4 bytes)
        entry.extend_from_slice(&[0u8; 12]); // _pad2 (12 bytes)
        entry.extend_from_slice(&min_count.to_le_bytes()); // _minDropCount (8 bytes)
        entry.extend_from_slice(&max_count.to_le_bytes()); // _maxDropCount (8 bytes)
        entry.extend_from_slice(&0xffffu16.to_le_bytes()); // _pad3 (2 bytes)
        entry.extend_from_slice(&item_key.to_le_bytes()); // _itemKeyRef (4 bytes)
        assert_eq!(entry.len(), 64);
        entry
    };

    // Build Record 1 (key 1001, name "DropSet_Middle_Animal_Common")
    let mut r1_payload = Vec::new();
    r1_payload.push(0u8); // _isBlocked
    r1_payload.extend_from_slice(&[0u8; 13]); // _headerPadding (13 bytes)
    r1_payload.extend_from_slice(&2u32.to_le_bytes()); // _dropInfoList count = 2
    r1_payload.extend_from_slice(&make_entry(5001, 100_000, 1, 2)); // Entry 0 (item 5001, 10% rate, 1..2)
    r1_payload.extend_from_slice(&make_entry(5002, 50_000, 1, 3)); // Entry 1 (item 5002, 5% rate, 1..3)

    // Build Record 2 (key 1002, name "DropSet_Pot_01")
    let mut r2_payload = Vec::new();
    r2_payload.push(0u8);
    r2_payload.extend_from_slice(&[0u8; 13]);
    r2_payload.extend_from_slice(&1u32.to_le_bytes()); // count = 1
    r2_payload.extend_from_slice(&make_entry(5003, 150_000, 1, 1));

    let mut body = Vec::new();
    let mut header = vec![2u16.to_le_bytes()[0], 2u16.to_le_bytes()[1]]; // 2 records

    // Record 1 in body
    header.extend_from_slice(&1001u32.to_le_bytes());
    header.extend_from_slice(&(body.len() as u32).to_le_bytes());
    body.extend_from_slice(&1001u32.to_le_bytes());
    let r1_name = b"DropSet_Middle_Animal_Common";
    body.extend_from_slice(&(r1_name.len() as u32).to_le_bytes());
    body.extend_from_slice(r1_name);
    body.extend_from_slice(&r1_payload);

    // Record 2 in body
    header.extend_from_slice(&1002u32.to_le_bytes());
    let r2_start = body.len() as u32;
    header.extend_from_slice(&r2_start.to_le_bytes());
    body.extend_from_slice(&1002u32.to_le_bytes());
    let r2_name = b"DropSet_Pot_01";
    body.extend_from_slice(&(r2_name.len() as u32).to_le_bytes());
    body.extend_from_slice(r2_name);
    body.extend_from_slice(&r2_payload);
    (header, body, r1_payload)
}
