//! Tests for the list item operations: delete, duplicate and add.

use crate::savefile::edit::list::{add_list_item, delete_list_item, duplicate_list_item};
use crate::savefile::{body, decode};

use super::inventory_save;
use crate::savefile::slots;

/// List items can be deleted, duplicated and added.
#[test]
fn list_item_operations_delete_duplicate_add() {
    let file = inventory_save();
    let decoded = decode(&file).unwrap();
    let parsed = body::parse(&decoded.body).unwrap();
    let obj = body::walk::object(&parsed, &decoded.body, 0).unwrap();
    let list_at = match &obj.fields[1].1 {
        body::walk::Value::List { at, items, .. } => {
            assert_eq!(items.len(), 2);
            *at
        }
        _ => panic!("expected list"),
    };

    // 1. Duplicate item 0 (coins)
    let dup_file = duplicate_list_item(&file, list_at, 0).unwrap();
    let dup_decoded = decode(&dup_file).unwrap();
    let dup_parsed = body::parse(&dup_decoded.body).unwrap();
    let dup_obj = body::walk::object(&dup_parsed, &dup_decoded.body, 0).unwrap();
    match &dup_obj.fields[1].1 {
        body::walk::Value::List { items, .. } => {
            assert_eq!(items.len(), 3, "item duplicated, count now 3");
        }
        _ => panic!("expected list"),
    }

    // 2. Delete item 1 from the 3-item save
    let del_file = delete_list_item(&dup_file, list_at, 1).unwrap();
    let del_decoded = decode(&del_file).unwrap();
    let del_parsed = body::parse(&del_decoded.body).unwrap();
    let del_obj = body::walk::object(&del_parsed, &del_decoded.body, 0).unwrap();
    match &del_obj.fields[1].1 {
        body::walk::Value::List { items, .. } => {
            assert_eq!(items.len(), 2, "item deleted, count now 2");
        }
        _ => panic!("expected list"),
    }

    // 3. Inspect tree through slots/view to verify Node labels and ListItem/ListInfo
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("save.save"), &dup_file).unwrap();
    let tree = slots::inspect(dir.path()).unwrap();
    assert_eq!(tree[0].label, "InventorySaveData");
    let list_node = &tree[0].children[1];
    assert_eq!(list_node.label, "_items [3]");
    assert!(list_node.list.is_some());
    assert_eq!(list_node.children.len(), 3);
    assert_eq!(list_node.children[0].list_item.as_ref().unwrap().index, 0);
    assert_eq!(list_node.children[1].list_item.as_ref().unwrap().index, 1);
    assert_eq!(list_node.children[2].list_item.as_ref().unwrap().index, 2);

    // 4. Add new item to the list
    let new_item_bytes = {
        let mut item = Vec::new();
        item.extend(&[1u8, 0, 0b11]);
        item.extend(0u16.to_le_bytes());
        item.extend(&[0u8; 13]);
        let start = item.len();
        item.extend(0u32.to_le_bytes());
        item.extend(9999u64.to_le_bytes());
        item.extend(1u32.to_le_bytes());
        let size = (item.len() - start) as u32;
        item.extend(size.to_le_bytes());
        item
    };
    let added_file = add_list_item(&del_file, list_at, &new_item_bytes).unwrap();
    let added_decoded = decode(&added_file).unwrap();
    let added_parsed = body::parse(&added_decoded.body).unwrap();
    let added_obj = body::walk::object(&added_parsed, &added_decoded.body, 0).unwrap();
    match &added_obj.fields[1].1 {
        body::walk::Value::List { items, .. } => {
            assert_eq!(items.len(), 3, "item added, count now 3");
        }
        _ => panic!("expected list"),
    }
}
