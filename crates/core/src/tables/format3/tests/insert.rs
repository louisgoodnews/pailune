//! Tests of `new_record` intents: a new record is a copy of a template, applied before the other
//! intents of the file.

use super::fixtures::{installed_wanted, new_record, price_of, set};
use crate::patch::FilePatch;
use crate::patch::apply::apply_over;
use crate::tables::format3::{insert_records, resolve};
use crate::tables::records;
use serde_json::json;

/// Without patches the new record is a byte copy of its template, appended with its own key and name.
#[test]
fn a_new_record_without_patches_copies_its_template() {
    let (header, body) = installed_wanted();
    let intents = [new_record(0x0601, 0x0603, "Axe", json!([]))];
    let out = insert_records("wantedinfo.pabgb", Some(header), body, &intents);
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    assert_eq!(out.count, 1);
    let header = out.header.unwrap();
    let found = records(&header, &out.body).unwrap();
    assert_eq!(found.len(), 3);
    assert_eq!((found[2].name.as_str(), found[2].key), ("Axe", 0x0603));
    assert_eq!(
        &out.body[found[2].payload..found[2].end],
        &out.body[found[0].payload..found[0].end]
    );
}

/// Patches set fields of the copy only, as `set` intents would, and the template keeps its value.
#[test]
fn patches_change_the_copy_and_not_the_template() {
    let (header, body) = installed_wanted();
    let patches = json!([{"field": "increase_price", "new": 9999}]);
    let out = insert_records(
        "wantedinfo.pabgb",
        Some(header),
        body,
        &[new_record(0x0601, 0x0603, "Axe", patches)],
    );
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    let header = out.header.unwrap();
    assert_eq!(price_of(&header, &out.body, 2), 9999);
    assert_eq!(price_of(&header, &out.body, 0), 1500);
}

/// A set on the new record, placed after its `new_record`, resolves against the table with the record.
#[test]
fn a_set_after_the_insert_reaches_the_new_record() {
    let (header, body) = installed_wanted();
    let intents = [
        new_record(0x0601, 0x0603, "Axe", json!([])),
        set(0x0603, "increase_price", json!(5)),
    ];
    let out = insert_records("wantedinfo.pabgb", Some(header), body, &intents);
    let header = out.header.unwrap();
    let mut body = out.body;
    let (changes, failed) = resolve("wantedinfo.pabgb", &header, &body, &intents);
    assert!(failed.is_empty(), "{failed:?}");
    let patch = FilePatch {
        game_file: "wantedinfo.staticinfobody".into(),
        signature: None,
        changes,
        fields: Vec::new(),
    };
    let report = apply_over(
        &mut body,
        &patch,
        Some(header.as_slice()),
        true,
        false,
        None,
    );
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(report.applied, 1);
    assert_eq!(price_of(&header, &body, 2), 5);
}

/// A refused new record leaves the table as it was and says why.
#[test]
fn a_refused_new_record_leaves_the_table_as_it_was() {
    let (header, body) = installed_wanted();
    let before = body.clone();
    let intents = [
        new_record(0x0999, 0x0603, "Axe", json!([])),
        new_record(
            0x0601,
            0x0604,
            "Bow",
            json!([{"field": "no_such_field", "new": 1}]),
        ),
        new_record(0x0601, 0x0605, "Gem", json!([])),
    ];
    let out = insert_records("wantedinfo.pabgb", Some(header.clone()), body, &intents);
    assert_eq!(out.count, 0);
    assert_eq!(out.body, before);
    assert_eq!(out.failed.len(), 3, "{:?}", out.failed);
    assert!(out.failed[0].contains("not found"), "{:?}", out.failed);
    assert!(out.failed[1].contains("no such field"), "{:?}", out.failed);
    assert!(out.failed[2].contains("already exists"), "{:?}", out.failed);
    assert_eq!(out.header, Some(header));
}

/// New records need a data table, and a spec without a new key is refused.
#[test]
fn new_records_need_a_table_and_a_new_key() {
    let (header, body) = installed_wanted();
    let no_table = insert_records(
        "wantedinfo.pabgb",
        None,
        body.clone(),
        &[new_record(0x0601, 0x0603, "Axe", json!([]))],
    );
    assert!(
        no_table.failed[0].contains("data table"),
        "{:?}",
        no_table.failed
    );
    let mut spec = new_record(0x0601, 0x0603, "Axe", json!([]));
    spec.new.as_object_mut().unwrap().remove("new_key");
    let no_key = insert_records("wantedinfo.pabgb", Some(header), body, &[spec]);
    assert!(no_key.failed[0].contains("new_key"), "{:?}", no_key.failed);
}
