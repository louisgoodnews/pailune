//! Unit tests for the `document` module.

use serde_json::Value;

use super::*;

/// The mod.
const MOD: &str = r#"{
  "modinfo": { "title": "Stacks" },
  "patches": [ { "game_file": "gamedata/iteminfo.pabgb", "changes": [
{ "entry": "Arrow", "rel_offset": 1, "original": "64000000", "patched": "e7030000" },
{ "offset": 16, "old": "00", "new": "01" } ] } ]
}"#;

/// Edits keep the document valid and its key order.
#[test]
fn edits_keep_the_document_valid_and_its_key_order() {
    let edited = set(
        MOD,
        Slot::Patched {
            patch: 0,
            change: 1,
        },
        Value::String("02".into()),
    )
    .unwrap();
    let parsed = check(&edited).unwrap();
    assert_eq!(
        parsed.patches[0].changes[1].edit,
        super::super::Edit::Replace {
            original: Some(vec![0]),
            patched: vec![2]
        }
    );
    assert!(edited.find("modinfo") < edited.find("patches"), "{edited}");
    let missing = Slot::Patched {
        patch: 0,
        change: 9,
    };
    assert!(set(MOD, missing, Value::Null).is_err());
    assert!(check("{ \"patches\": [ }").unwrap_err().contains("line 1"));

    let format3 = r#"{"format": 3, "targets": [{"file": "wantedinfo.pabgb",
        "intents": [{"key": 1, "field": "_isBlocked", "new": false}]}]}"#;
    let slot = Slot::Intent {
        target: 0,
        intent: 0,
    };
    let edited = set(format3, slot, Value::Bool(true)).unwrap();
    assert_eq!(
        check(&edited).unwrap().patches[0].fields[0].new,
        Value::Bool(true)
    );
}

/// Byte strings read and write as numbers.
#[test]
fn byte_strings_read_and_write_as_numbers() {
    assert_eq!(number(&[0xe7, 0x03, 0, 0]), Some(999));
    assert_eq!(number(&[0xff, 0xff, 0xff, 0xff]), Some(-1));
    assert_eq!(number(&[0xff]), Some(255));
    assert_eq!(number(&[1, 2, 3]), None);
    assert_eq!(number_bytes(999, 4), Some(vec![0xe7, 0x03, 0, 0]));
    assert_eq!(number_bytes(-1, 2), Some(vec![0xff, 0xff]));
    assert_eq!(number_bytes(256, 1), None);
    assert_eq!(number_bytes(1, 3), None);
    assert_eq!(hex(&[0xe7, 0x03]), "e703");
}
