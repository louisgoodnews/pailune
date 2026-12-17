//! Unit tests for inserting one record into an installed-form table.

use super::installed_fixture;
use crate::formats::table::{NewRecord, insert_record, parse_index};

/// The fixture with a record "Bow" (key 11, payload 6 7 8 9) inserted at `position`.
fn insert_bow(position: usize) -> Result<(Vec<u8>, Vec<u8>), String> {
    let (header, body) = installed_fixture();
    let record = NewRecord {
        position,
        key: 11,
        name: "Bow",
        payload: &[6, 7, 8, 9],
    };
    insert_record(&header, &body, record)
}

/// Appending writes the record after the last one, with the count and the index row updated.
#[test]
fn appends_a_record_after_the_last_one() {
    let (header, body) = insert_bow(2).unwrap();
    let index = parse_index(&header, &body).unwrap();
    assert_eq!(index.offsets, vec![0, 9, 17]);
    assert_eq!(index.count_width, 2);
    assert_eq!(&header[..2], &3u16.to_le_bytes());
    assert_eq!(&body[17..19], &11u16.to_le_bytes());
    assert_eq!(&body[19..23], &2u32.to_le_bytes());
    assert_eq!(&body[23..], &[6u8, 7, 8, 9]);
}

/// Inserting before a record moves it and counts its ordinal up, and the index keeps the sizes.
#[test]
fn inserts_in_the_middle_and_renumbers_later_ordinals() {
    let (header, body) = insert_bow(1).unwrap();
    let index = parse_index(&header, &body).unwrap();
    assert_eq!(index.offsets, vec![0, 9, 19]);
    assert_eq!(index.rows[0].size, 9);
    assert_eq!(index.rows[1].name, "Bow");
    assert_eq!(index.rows[1].size, 10);
    assert_eq!(index.rows[2].name, "Shield");
    assert_eq!(index.rows[2].size, 8);
    assert_eq!(&body[9..11], &11u16.to_le_bytes());
    assert_eq!(&body[11..15], &1u32.to_le_bytes());
    assert_eq!(&body[19..21], &9u16.to_le_bytes());
    assert_eq!(&body[21..25], &2u32.to_le_bytes());
}

/// Inserting before the first record shifts every record and gives the new one ordinal 0.
#[test]
fn inserts_before_the_first_record() {
    let (header, body) = insert_bow(0).unwrap();
    let index = parse_index(&header, &body).unwrap();
    assert_eq!(index.offsets, vec![0, 10, 19]);
    assert_eq!(&body[0..2], &11u16.to_le_bytes());
    assert_eq!(&body[2..6], &0u32.to_le_bytes());
    assert_eq!(&body[10..12], &7u16.to_le_bytes());
    assert_eq!(&body[12..16], &1u32.to_le_bytes());
    assert_eq!(&body[19..21], &9u16.to_le_bytes());
    assert_eq!(&body[21..25], &2u32.to_le_bytes());
}

/// A record name or key that is already in the table is refused.
#[test]
fn refuses_a_duplicate_name_or_key() {
    let (header, body) = installed_fixture();
    let by_name = NewRecord {
        position: 2,
        key: 11,
        name: "Sword",
        payload: &[1],
    };
    assert!(insert_record(&header, &body, by_name).is_err());
    let by_key = NewRecord {
        position: 2,
        key: 9,
        name: "Bow",
        payload: &[1],
    };
    assert!(insert_record(&header, &body, by_key).is_err());
}

/// A position past the last record, and a key too wide for the key size, are refused.
#[test]
fn refuses_a_bad_position_and_a_key_that_does_not_fit() {
    let (header, body) = installed_fixture();
    let past_end = NewRecord {
        position: 3,
        key: 11,
        name: "Bow",
        payload: &[1],
    };
    assert!(insert_record(&header, &body, past_end).is_err());
    let too_wide = NewRecord {
        position: 2,
        key: 0x1_0000,
        name: "Bow",
        payload: &[1],
    };
    assert!(insert_record(&header, &body, too_wide).is_err());
}

/// Only the installed form takes an insert: a legacy table is refused.
#[test]
fn refuses_the_legacy_form() {
    // One record, 4-byte key, offset 0; the body record is key | u32 name_len | name | payload.
    let header = [
        &1u16.to_le_bytes()[..],
        &7u32.to_le_bytes()[..],
        &0u32.to_le_bytes()[..],
    ]
    .concat();
    let body = [
        &7u32.to_le_bytes()[..],
        &2u32.to_le_bytes()[..],
        &b"Sw"[..],
        &[1u8, 2][..],
    ]
    .concat();
    let parsed = parse_index(&header, &body).unwrap();
    assert_eq!(parsed.form, crate::formats::table::IndexForm::Legacy);
    let legacy = NewRecord {
        position: 1,
        key: 11,
        name: "Bow",
        payload: &[1],
    };
    assert!(insert_record(&header, &body, legacy).is_err());
}
