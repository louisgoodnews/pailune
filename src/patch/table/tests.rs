//! Unit tests for the `table` module.

use super::*;

/// Tiles the index and anchors names.
#[test]
fn tiles_the_index_and_anchors_names() {
    // Two records with 4-byte keys: "Sword" and "Shield".
    let record = |key: u32, name: &str, payload: &[u8]| {
        [
            &key.to_le_bytes()[..],
            &(name.len() as u32).to_le_bytes(),
            name.as_bytes(),
            payload,
        ]
        .concat()
    };
    let a = record(7, "Sword", &[0, 1, 2, 3]);
    let b = record(9, "Shield", &[0, 9, 9, 9]);
    let body = [a.clone(), b].concat();
    let header = [
        &2u16.to_le_bytes()[..],
        &7u32.to_le_bytes(),
        &0u32.to_le_bytes(),
        &9u32.to_le_bytes(),
        &(a.len() as u32).to_le_bytes(),
    ]
    .concat();
    let index = parse_index(&header).unwrap();
    assert_eq!(index.key_size, 4);
    let anchors = index.name_anchors(&body);
    assert_eq!(anchors["Sword"], 4 + 4 + 5);
    assert_eq!(body[anchors["Shield"] + 1], 9);
    assert_eq!(parse_index(&[1, 2, 3]), None);

    // Test rewrite_index with length change on record 7
    let rewritten = rewrite_index(&header, &[(10, -2)]).unwrap();
    let new_idx = parse_index(&rewritten).unwrap();
    assert_eq!(new_idx.offsets[0], 0);
    assert_eq!(new_idx.offsets[1], (a.len() - 2) as u32);
}
