//! In-memory `wantedinfo` tables and intent builders for the `new_record` tests.

use crate::tables::format3::Intent;
use crate::tables::records;
use serde_json::{Value, json};

/// `wantedinfo` in the installed form: names in the index, body record `key | ordinal | payload`.
/// Two records, "Ore" (0x0601) and "Gem" (0x0602); the payload is bool, i64 price, bool.
pub(super) fn installed_wanted() -> (Vec<u8>, Vec<u8>) {
    let payload =
        |blocked: u8, price: i64| [&[blocked][..], &price.to_le_bytes()[..], &[1u8][..]].concat();
    let rows = [
        (0x0601u16, "Ore", payload(0, 1500)),
        (0x0602u16, "Gem", payload(1, 2000)),
    ];
    let mut header = vec![2u8, 0];
    let mut body = Vec::new();
    for (ordinal, (key, name, data)) in rows.iter().enumerate() {
        let start = body.len() as u32;
        let size = (2 + 4 + data.len()) as u32;
        header.extend_from_slice(&key.to_le_bytes());
        header.extend_from_slice(&(name.len() as u32).to_le_bytes());
        header.extend_from_slice(name.as_bytes());
        header.extend_from_slice(&start.to_le_bytes());
        header.extend_from_slice(&size.to_le_bytes());
        body.extend_from_slice(&key.to_le_bytes());
        body.extend_from_slice(&(ordinal as u32).to_le_bytes());
        body.extend_from_slice(data);
    }
    (header, body)
}

/// A `new_record` intent copying template key `template` as `new_key` named `name`.
pub(super) fn new_record(template: u64, new_key: u64, name: &str, patches: Value) -> Intent {
    Intent {
        entry: None,
        key: None,
        field: None,
        op: "new_record".into(),
        new: json!({
            "template_key": template,
            "new_key": new_key,
            "new_name": name,
            "patches": patches,
        }),
        old: None,
        matches: None,
    }
}

/// A `set` intent on the record with `key`.
pub(super) fn set(key: u64, field: &str, new: Value) -> Intent {
    Intent {
        entry: None,
        key: Some(key),
        field: Some(field.into()),
        op: "set".into(),
        new,
        old: None,
        matches: None,
    }
}

/// The price of the record at `index` of the table, read from its payload.
pub(super) fn price_of(header: &[u8], body: &[u8], index: usize) -> i64 {
    let found = records(header, body).unwrap();
    let payload = &body[found[index].payload..found[index].end];
    i64::from_le_bytes(payload[1..9].try_into().unwrap())
}
