//! Tests of the table browser: a record with a layout, and one without.

use super::*;
use crate::tables::Record;

#[test]
fn inspects_record_with_layout() {
    let mut body = Vec::new();
    let key = 0x0601u16;
    let price = 1500u64;
    body.extend_from_slice(&key.to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    let payload_start = body.len();
    body.push(0); // _isBlocked (false)
    body.extend_from_slice(&price.to_le_bytes()); // _increasePrice
    body.push(1);
    let end = body.len();

    let rec = Record {
        start: 0,
        key: key as u64,
        name: "target_01".into(),
        payload: payload_start,
        end,
    };

    let inspected = inspect_record("wantedinfo", &rec, &body);
    assert_eq!(inspected.name, "target_01");
    assert_eq!(inspected.key, 0x0601);
    assert!(!inspected.fields.is_empty());
    assert_eq!(inspected.fields[0].name, "_isBlocked");
    assert_eq!(inspected.fields[0].value, "false");
    assert_eq!(inspected.fields[1].name, "_increasePrice");
    assert_eq!(inspected.fields[1].value, "1500");
}

#[test]
fn inspects_record_without_layout_gives_raw_hex() {
    let body = vec![0xDE, 0xAD, 0xBE, 0xEF];
    let rec = Record {
        start: 0,
        key: 42,
        name: "mystery".into(),
        payload: 0,
        end: 4,
    };

    let inspected = inspect_record("unknown_table_xyz", &rec, &body);
    assert_eq!(inspected.key, 42);
    assert!(inspected.fields.is_empty());
    assert_eq!(inspected.raw_hex, "deadbeef");
}
