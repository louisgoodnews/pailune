//! The record split of the installed table form, moved here from `formats`
//! because `formats` must not depend on `tables`.

use crate::tables::records;

/// Installed form with two records, 2-byte keys: "Sword" and "Shield". Each
/// body record is `key | u32 ordinal | payload`; the names live in the index.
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

/// The records of the installed form take their names from the index and
/// span the payload after key and ordinal.
#[test]
fn splits_the_installed_form_into_named_records() {
    let (header, body) = installed_fixture();
    let found = records(&header, &body).unwrap();
    let names: Vec<&str> = found.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Sword", "Shield"]);
    assert_eq!((found[0].payload, found[0].end), (6, 9));
    assert_eq!((found[1].payload, found[1].end), (15, 17));
}
