//! Builds the edits that duplicate a list item and add one to a list.

use super::super::body;
use super::SaveEdit;
use super::find_list_in_object;
use super::invalid;
use crate::error::Result;

/// Generates the edits to duplicate item `item_index` in the list at `list_at`.
pub fn duplicate_list_item_edits(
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
        new: (count + 1).to_le_bytes().to_vec(),
        label: format!("list count = {}", count + 1),
    };
    let item_edit = SaveEdit {
        at: item.span.end,
        old: Vec::new(),
        new: item_bytes,
        label: format!("duplicate item #{item_index}"),
    };
    Ok(vec![count_edit, item_edit])
}

/// Generates the edits to append an item with `item_bytes` to the list at `list_at`.
#[allow(dead_code)]
pub fn add_list_item_edits(
    body: &[u8],
    list_at: usize,
    item_bytes: &[u8],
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
    let count = items.len() as u32;
    let insert_pos = match items.last() {
        Some(last) => last.span.end,
        None => count_at + 4 + 13,
    };
    let count_edit = SaveEdit {
        at: *count_at,
        old: count.to_le_bytes().to_vec(),
        new: (count + 1).to_le_bytes().to_vec(),
        label: format!("list count = {}", count + 1),
    };
    let item_edit = SaveEdit {
        at: insert_pos,
        old: Vec::new(),
        new: item_bytes.to_vec(),
        label: format!("add item #{count}"),
    };
    Ok(vec![count_edit, item_edit])
}
