//! Builds the tree of a save object and finds its fields and list items.

use super::super::body::Body;
use super::super::body::walk::{Object, Value};
use super::Editable;
use super::ListInfo;
use super::ListItem;
use super::Node;
use super::items;
use super::scalar;

/// The tree of an object.
pub fn tree(body: &Body, object: &Object) -> Vec<Node> {
    let def = &body.types[object.class as usize];
    object
        .fields
        .iter()
        .map(|(i, value)| {
            let field = &def.fields[*i];
            let leaf = |text: String| Node {
                label: format!("{} = {text}", field.name),
                children: Vec::new(),
                edit: None,
                list_item: None,
                list: None,
            };
            match value {
                Value::Scalar { at, bytes } => Node {
                    edit: Some(Editable {
                        at: *at,
                        field: field.name.clone(),
                        type_name: field.type_name.clone(),
                        bytes: bytes.clone(),
                    }),
                    list_item: None,
                    list: None,
                    ..leaf(scalar(&field.type_name, bytes))
                },
                Value::Items { count, data, .. } => leaf(items(&field.type_name, *count, data)),
                Value::Object(child) => Node {
                    label: format!("{} ({})", field.name, body.types[child.class as usize].name),
                    children: tree(body, child),
                    edit: None,
                    list_item: None,
                    list: None,
                },
                Value::List {
                    at, items: list, ..
                } => Node {
                    label: format!("{} [{}]", field.name, list.len()),
                    children: list
                        .iter()
                        .enumerate()
                        .map(|(n, child)| Node {
                            label: format!("#{n} {}", body.types[child.class as usize].name),
                            children: tree(body, child),
                            edit: None,
                            list_item: Some(ListItem {
                                list_at: *at,
                                index: n,
                                count: list.len() as u32,
                            }),
                            list: None,
                        })
                        .collect(),
                    edit: None,
                    list_item: None,
                    list: Some(ListInfo {
                        list_at: *at,
                        count: list.len() as u32,
                        item_type: field.type_name.clone(),
                    }),
                },
            }
        })
        .collect()
}

/// The scalar value of a field by name, searching nested objects too.
pub fn find(body: &Body, object: &Object, name: &str) -> Option<String> {
    let def = &body.types[object.class as usize];
    object.fields.iter().find_map(|(i, value)| match value {
        Value::Scalar { bytes, .. } if def.fields[*i].name == name => {
            Some(scalar(&def.fields[*i].type_name, bytes))
        }
        Value::Items { count, data, .. } if def.fields[*i].name == name => {
            Some(items(&def.fields[*i].type_name, *count, data))
        }
        Value::Object(child) => find(body, child, name),
        Value::List { items: list, .. } => list.iter().find_map(|child| find(body, child, name)),
        _ => None,
    })
}

/// The stack count of the inventory item with `item_key` (1 = copper coins,
/// the pouch): the `_stackCount` next to a matching `_itemKey`.
pub fn item_count(nodes: &[Node], item_key: u64) -> Option<&Editable> {
    nodes.iter().find_map(|n| {
        let field = |name: &str| {
            n.children
                .iter()
                .find_map(|c| c.edit.as_ref().filter(|e| e.field == name))
        };
        let key = field("_itemKey").map(|e| scalar(&e.type_name, &e.bytes));
        match key == Some(item_key.to_string()) {
            true => field("_stackCount"),
            false => item_count(&n.children, item_key),
        }
    })
}
