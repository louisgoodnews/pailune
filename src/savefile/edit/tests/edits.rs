//! Tests for in-place value edits, typed input and length-changing edits.

use crate::savefile::{body, decode};

use super::super::*;
use super::pouch_save;
use super::two_object_save;
use crate::savefile::{slots, view};

/// The editable values of a save, as the viewer lists them.
fn editables(bytes: &[u8]) -> Vec<view::Editable> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("save.save"), bytes).unwrap();
    let tree = slots::inspect(dir.path()).unwrap();
    tree[0]
        .children
        .iter()
        .filter_map(|n| n.edit.clone())
        .collect()
}

/// Values change in place and read back the same.
#[test]
fn values_change_in_place_and_read_back() {
    let file = pouch_save();
    let values = editables(&file);
    let money = values.iter().find(|v| v.field == "_money").unwrap();
    assert_eq!(view::scalar(&money.type_name, &money.bytes), "250");
    let edit = SaveEdit {
        at: money.at,
        old: money.bytes.clone(),
        new: parse_value(&money.type_name, 8, "350").unwrap(),
        label: "_money = 350".into(),
    };
    let written = apply(&file, std::slice::from_ref(&edit)).unwrap();
    let after = editables(&written);
    let money = after.iter().find(|v| v.field == "_money").unwrap();
    assert_eq!(view::scalar(&money.type_name, &money.bytes), "350");
    assert_ne!(
        decode(&written).unwrap().header.nonce,
        [3; 16],
        "fresh nonce"
    );
    // Stale view: the old bytes are no longer there.
    assert!(
        apply(&written, &[edit])
            .unwrap_err()
            .to_string()
            .contains("reopen")
    );
}

/// Typed input is checked before it is written.
#[test]
fn typed_input_is_checked() {
    assert_eq!(parse_value("bool", 1, "false").unwrap(), [0]);
    assert_eq!(parse_value("int16", 2, "-2").unwrap(), [0xfe, 0xff]);
    assert_eq!(parse_value("uint8", 1, "255").unwrap(), [255]);
    assert!(parse_value("uint8", 1, "256").is_err());
    assert!(parse_value("uint32", 4, "-1").is_err());
    assert!(parse_value("float", 4, "NaN").is_err());
    assert_eq!(
        parse_value("float", 4, "1.5").unwrap(),
        1.5f32.to_le_bytes()
    );
    assert_eq!(parse_value("Guid", 3, "0a0b0c").unwrap(), [10, 11, 12]);
    assert!(parse_value("Guid", 3, "0a0b").is_err());
}

/// A variable-length edit shifts the later objects and the table of contents.
#[test]
fn variable_length_edit_shifts_subsequent_objects_and_toc() {
    let file = two_object_save();
    let decoded = decode(&file).unwrap();
    let parsed = body::parse(&decoded.body).unwrap();
    assert_eq!(parsed.toc.len(), 2);
    let orig_offset2 = parsed.toc[1].offset;

    // In obj1: reserved (4 bytes), _money (8 bytes), then _note (4 bytes count + 4 bytes data = 8 bytes)
    // Offset of _note is offset1 + 7 (mask_len=1, mask 1B, reserved 4B) + 8 = offset1 + 15
    let at = (parsed.toc[0].offset + 15) as usize;
    let old = decoded.body[at..at + 8].to_vec();
    // Replace with count = 15, b"PreciousGoldBag" (19 bytes total, +11 bytes)
    let note_bytes = b"PreciousGoldBag";
    let mut new = (note_bytes.len() as u32).to_le_bytes().to_vec();
    new.extend(note_bytes);

    let delta = (new.len() - old.len()) as i64;

    let edit = SaveEdit {
        at,
        old,
        new,
        label: "expanded_note".into(),
    };
    let rewritten = apply(&file, &[edit]).unwrap();
    let after_decoded = decode(&rewritten).unwrap();
    let after_parsed = body::parse(&after_decoded.body).unwrap();

    assert_eq!(
        after_parsed.toc[0].size,
        (parsed.toc[0].size as i64 + delta) as u32
    );
    assert_eq!(
        after_parsed.toc[1].offset,
        (orig_offset2 as i64 + delta) as u32
    );
    assert_eq!(after_parsed.toc[1].size, parsed.toc[1].size);
    assert_eq!(
        after_parsed.stream_size,
        (parsed.stream_size as i64 + delta) as u32
    );

    // Object 1 still decodes cleanly!
    let obj1 = body::walk::object(&after_parsed, &after_decoded.body, 0).unwrap();
    assert_eq!(obj1.fields.len(), 3);
    match &obj1.fields[1].1 {
        body::walk::Value::Items { data, .. } => {
            assert_eq!(data, b"PreciousGoldBag");
        }
        _ => panic!("expected items"),
    }

    // Object 2 still decodes cleanly!
    let obj2 = body::walk::object(&after_parsed, &after_decoded.body, 1).unwrap();
    assert_eq!(obj2.fields.len(), 3);
}
