//! The inventory fixture save body, with its list of items.

use crate::savefile::encode;

use crate::savefile::{HEADER, Header};

/// A save with `ItemSaveData` and an `InventorySaveData` holding a dynamic list of items.
pub(crate) fn inventory_save() -> Vec<u8> {
    let text = |s: &str| [&(s.len() as u32).to_le_bytes()[..], s.as_bytes()].concat();
    let mut body = super::super::super::body::MAGIC.to_vec();
    body.resize(0x0E, 0);
    // 2 types in schema
    body.extend([1u16, 0, 2].iter().flat_map(|v| v.to_le_bytes()));
    // Type 0: ItemSaveData
    body.extend(text("ItemSaveData"));
    body.extend(2u16.to_le_bytes());
    for (name, ty, size) in [
        ("_itemKey", "uint64", 8u16),
        ("_stackCount", "uint32", 4u16),
    ] {
        body.extend(text(name));
        body.extend(text(ty));
        body.extend(0u16.to_le_bytes());
        body.extend(size.to_le_bytes());
        body.extend(0u32.to_le_bytes());
    }
    // Type 1: InventorySaveData
    body.extend(text("InventorySaveData"));
    body.extend(2u16.to_le_bytes());
    // field 0: _name (kind 1, counted bytes, size 1)
    body.extend(text("_name"));
    body.extend(text("string"));
    body.extend(1u16.to_le_bytes());
    body.extend(1u16.to_le_bytes());
    body.extend(0u32.to_le_bytes());
    // field 1: _items (kind 6, object list)
    body.extend(text("_items"));
    body.extend(text("ItemSaveData"));
    body.extend(6u16.to_le_bytes());
    body.extend(0u16.to_le_bytes());
    body.extend(0u32.to_le_bytes());

    // Construct items (embedded ItemSaveData objects)
    let make_item = |key: u64, stack: u32| {
        let mut item = Vec::new();
        item.extend(&[1u8, 0, 0b11]); // mask_len = 1, mask = [0b11]
        item.extend(0u16.to_le_bytes()); // class 0 = ItemSaveData
        item.extend(&[0u8; 13]); // 13 header bytes
        let start = item.len();
        item.extend(0u32.to_le_bytes()); // reserved
        item.extend(key.to_le_bytes());
        item.extend(stack.to_le_bytes());
        let size = (item.len() - start) as u32;
        item.extend(size.to_le_bytes());
        item
    };

    let item1 = make_item(1, 50); // coins
    let item2 = make_item(50001, 100); // arrows

    // Construct InventorySaveData
    let mut inv = Vec::new();
    inv.extend(&[1u8, 0, 0b11]); // mask_len = 1, mask = [0b11]
    inv.extend(0u32.to_le_bytes()); // reserved
    // field 0: _name (kind 1): count = 4, data = "Main"
    inv.extend(4u32.to_le_bytes());
    inv.extend(b"Main");
    // field 1: _items (kind 6): 0x00, count = 2, 13 bytes, item1, item2
    inv.push(0x00);
    inv.extend(2u32.to_le_bytes());
    inv.extend(&[0u8; 13]);
    inv.extend(item1);
    inv.extend(item2);

    let stream_size = inv.len() as u32;
    body.extend([0u32, 1, stream_size].iter().flat_map(|v| v.to_le_bytes()));
    let offset = body.len() as u32 + 20;
    body.extend(
        [1u32, 0, 0, offset, inv.len() as u32]
            .iter()
            .flat_map(|v| v.to_le_bytes()),
    );
    body.extend(inv);

    let mut raw = vec![0u8; HEADER];
    raw[..4].copy_from_slice(b"SAVE");
    raw[4..6].copy_from_slice(&2u16.to_le_bytes());
    let template = Header {
        version: 2,
        uncompressed: 0,
        payload: 0,
        nonce: [7; 16],
        hmac: [0; 32],
        raw,
    };
    encode(&template, &body, [7; 16]).unwrap()
}
