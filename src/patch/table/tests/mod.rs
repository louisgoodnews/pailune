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
    let index = parse_index(&header, &body).unwrap();
    assert_eq!(index.key_size, 4);
    let anchors = index.name_anchors(&body);
    assert_eq!(anchors["Sword"], 4 + 4 + 5);
    assert_eq!(body[anchors["Shield"] + 1], 9);
    assert_eq!(parse_index(&[1, 2, 3], &[]), None);

    // Test rewrite_index with length change on record 7
    let rewritten = rewrite_index(&header, &body, &[(10, -2)]).unwrap();
    let new_idx = parse_index(&rewritten, &body).unwrap();
    assert_eq!(new_idx.offsets[0], 0);
    assert_eq!(new_idx.offsets[1], (a.len() - 2) as u32);
}

/// Installed form: names live in the index, and each body record is
/// `key | u32 ordinal | payload`. Two records, 2-byte keys: "Sword" and
/// "Shield".
fn installed_fixture() -> (Vec<u8>, Vec<u8>) {
    let record = |key: u16, ordinal: u32, payload: &[u8]| {
        [&key.to_le_bytes()[..], &ordinal.to_le_bytes(), payload].concat()
    };
    let a = record(7, 0, &[1, 2, 3]);
    let b = record(9, 1, &[4, 5]);
    let body = [a.clone(), b.clone()].concat();
    let index_row = |key: u16, name: &str, offset: u32, size: usize| {
        [
            &key.to_le_bytes()[..],
            &(name.len() as u32).to_le_bytes(),
            name.as_bytes(),
            &offset.to_le_bytes(),
            &(size as u32).to_le_bytes(),
        ]
        .concat()
    };
    let header = [
        &2u16.to_le_bytes()[..],
        &index_row(7, "Sword", 0, a.len()),
        &index_row(9, "Shield", a.len() as u32, b.len()),
    ]
    .concat();
    (header, body)
}

/// The installed form is read from the header, validated against the body.
#[test]
fn reads_the_installed_form_with_names_in_the_index() {
    let (header, body) = installed_fixture();
    let index = parse_index(&header, &body).unwrap();
    assert_eq!(index.form, IndexForm::Installed);
    assert_eq!(index.key_size, 2);
    assert_eq!(index.offsets, vec![0, 9]);
    let anchors = index.name_anchors(&body);
    // Payload starts after key (2) and ordinal (4).
    assert_eq!(anchors["Sword"], 6);
    assert_eq!(anchors["Shield"], 15);
    let records = crate::tables::records(&header, &body).unwrap();
    let names: Vec<&str> = records.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Sword", "Shield"]);
    assert_eq!((records[0].payload, records[0].end), (6, 9));
    assert_eq!((records[1].payload, records[1].end), (15, 17));
}

/// A size change rewrites the offset of later records and the size of the
/// record that grew, and the result still parses against the new body.
#[test]
fn rewrites_offsets_and_sizes_of_the_installed_form() {
    let (header, body) = installed_fixture();
    let grown = [&body[..6], &[9u8, 9][..], &body[6..]].concat();
    let rewritten = rewrite_index(&header, &body, &[(6, 2)]).unwrap();
    let index = parse_index(&rewritten, &grown).unwrap();
    assert_eq!(index.offsets, vec![0, 11]);
    assert_eq!(index.rows[0].size, 11);
    assert_eq!(index.rows[1].size, 8);
}

/// A body that does not match the index is refused rather than rewritten.
#[test]
fn refuses_to_rewrite_an_index_that_does_not_match_the_body() {
    let (header, mut body) = installed_fixture();
    body[9 + 2] = 5;
    assert_eq!(rewrite_index(&header, &body, &[(6, 2)]), None);
}
