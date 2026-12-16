//! Tests of the data-table layouts and of the format-3 resolver, on small
//! in-memory tables. The helpers that several test files share are here.

use crate::tables::format3::Intent;

pub(crate) use crate::tables::registry::layouts;

mod dropset;
mod editable;
mod fixtures;
mod installed_records;
mod layouts;
mod match_predicate;
mod nested;
mod partial;

/// A tiny table in the shape of `wantedinfo` (bool, i64 price, bool).
pub(super) fn wanted() -> (Vec<u8>, Vec<u8>) {
    let mut body = Vec::new();
    let mut header = vec![2, 0];
    for (key, price) in [(0x0601u16, 1500u64), (0x0602, 2000)] {
        header.extend_from_slice(&key.to_le_bytes());
        header.extend_from_slice(&(body.len() as u32).to_le_bytes());
        body.extend_from_slice(&key.to_le_bytes());
        body.extend_from_slice(&0u32.to_le_bytes());
        body.push(0);
        body.extend_from_slice(&price.to_le_bytes());
        body.push(1);
    }
    (header, body)
}

pub(super) fn set(key: u64, field: &str, new: serde_json::Value) -> Intent {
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
