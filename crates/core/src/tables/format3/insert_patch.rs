//! Applies field sets to a copied record payload, so a new record can differ from its template in
//! the same way a `set` intent changes an existing record.

use super::change::change;
use crate::formats::change::{Anchor, Change, Edit};
use crate::formats::intent::Intent;
use crate::tables::{Record, Table};
use serde_json::Value;

/// The payload with each `(field, new)` set applied in order. The sets are resolved by the same
/// rules as `set` intents: they need a verified layout, and each must keep the field's size.
pub(super) fn patched_payload(
    layout: Result<&Table, String>,
    name: &str,
    payload: Vec<u8>,
    patches: &[(String, Value)],
) -> Result<Vec<u8>, String> {
    patches.iter().try_fold(payload, |payload, (field, new)| {
        let set = Intent {
            entry: None,
            key: None,
            field: Some(field.clone()),
            op: "set".into(),
            new: new.clone(),
            old: None,
            matches: None,
        };
        // The payload stands in for a body that holds one record at offset 0.
        let record = Record {
            start: 0,
            key: 0,
            name: name.to_string(),
            payload: 0,
            end: payload.len(),
        };
        let changes = change(&layout, &payload, &record, &set)?;
        write_changes(payload, changes)
    })
}

/// Writes the replacement bytes of each change into the payload, at its offset.
fn write_changes(mut payload: Vec<u8>, changes: Vec<Change>) -> Result<Vec<u8>, String> {
    for c in changes {
        let (Anchor::Offset(at), Edit::Replace { original, patched }) = (c.anchor, c.edit) else {
            return Err("a field set must replace bytes".into());
        };
        if original.is_some_and(|o| o.len() != patched.len()) {
            return Err("a field set must keep the size of the field".into());
        }
        let slot = payload
            .get_mut(at as usize..at as usize + patched.len())
            .ok_or("a field set lies outside the record")?;
        slot.copy_from_slice(&patched);
    }
    Ok(payload)
}
