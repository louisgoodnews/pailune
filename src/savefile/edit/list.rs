//! Finds a list in an object and builds the edits that delete a list item, and its shortcuts.

use super::super::{body, decode};
use super::SaveEdit;
use super::add_list_item_edits;
use super::apply;
use super::duplicate_list_item_edits;
use super::invalid;
use crate::error::Result;

/// Finds a `Value::List` in an `Object` hierarchy by its `list_at` offset.
pub(super) fn find_list_in_object(
    obj: &body::walk::Object,
    list_at: usize,
) -> Option<&body::walk::Value> {
    for (_, val) in &obj.fields {
        match val {
            val @ body::walk::Value::List { at, .. } if *at == list_at => return Some(val),
            body::walk::Value::Object(child) => {
                if let Some(found) = find_list_in_object(child, list_at) {
                    return Some(found);
                }
            }
            body::walk::Value::List { items, .. } => {
                for item in items {
                    if let Some(found) = find_list_in_object(item, list_at) {
                        return Some(found);
                    }
                }
            }
            _ => {}
        }
    }
    None
}

/// Generates the edits to delete item `item_index` from the list at `list_at`.
pub fn delete_list_item_edits(
    body: &[u8],
    list_at: usize,
    item_index: usize,
) -> Result<Vec<SaveEdit>> {
    let parsed = body::parse(body)?;
    let toc_idx = parsed
        .toc
        .iter()
        .position(|e| (e.offset as usize) <= list_at && list_at <= (e.offset + e.size) as usize)
        .ok_or_else(|| invalid("list offset outside TOC objects".into()))?;
    let obj = body::walk::object(&parsed, body, toc_idx)?;
    let list_val = find_list_in_object(&obj, list_at)
        .ok_or_else(|| invalid(format!("no list at offset {list_at}")))?;
    let body::walk::Value::List {
        count_at, items, ..
    } = list_val
    else {
        return Err(invalid("expected a list".into()));
    };
    if item_index >= items.len() {
        return Err(invalid(format!(
            "item index {item_index} out of bounds (count {})",
            items.len()
        )));
    }
    let count = items.len() as u32;
    let item = &items[item_index];
    let item_bytes = body[item.span.clone()].to_vec();
    let count_edit = SaveEdit {
        at: *count_at,
        old: count.to_le_bytes().to_vec(),
        new: (count - 1).to_le_bytes().to_vec(),
        label: format!("list count = {}", count - 1),
    };
    let item_edit = SaveEdit {
        at: item.span.start,
        old: item_bytes,
        new: Vec::new(),
        label: format!("delete item #{item_index}"),
    };
    Ok(vec![count_edit, item_edit])
}

/// Deletes item `item_index` from the list at `list_at`, returning the rewritten save file bytes.
#[allow(dead_code)]
pub fn delete_list_item(bytes: &[u8], list_at: usize, item_index: usize) -> Result<Vec<u8>> {
    let save = decode(bytes)?;
    let edits = delete_list_item_edits(&save.body, list_at, item_index)?;
    apply(bytes, &edits)
}

/// Duplicates item `item_index` in the list at `list_at`, returning the rewritten save file bytes.
#[allow(dead_code)]
pub fn duplicate_list_item(bytes: &[u8], list_at: usize, item_index: usize) -> Result<Vec<u8>> {
    let save = decode(bytes)?;
    let edits = duplicate_list_item_edits(&save.body, list_at, item_index)?;
    apply(bytes, &edits)
}

/// Appends `item_bytes` to the list at `list_at`, returning the rewritten save file bytes.
#[allow(dead_code)]
pub fn add_list_item(bytes: &[u8], list_at: usize, item_bytes: &[u8]) -> Result<Vec<u8>> {
    let save = decode(bytes)?;
    let edits = add_list_item_edits(&save.body, list_at, item_bytes)?;
    apply(bytes, &edits)
}
