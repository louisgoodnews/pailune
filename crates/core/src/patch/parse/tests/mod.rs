//! Unit tests for the `parse` module.

use crate::patch::{Anchor, Edit};

use super::*;

/// Parses the documented dialects.
#[test]
fn parses_the_documented_dialects() {
    let json = r#"{
      "format": 2, "name": "Stamina",
      "modinfo": { "title": "Stamina 50%", "allow_partial_apply": true },
      "patches": [ { "game_file": "gamedata/skill.pabgb", "changes": [
        { "entry": "Skill_CrowWing", "rel_offset": 116, "label": "[Flight] hover",
          "original": "f0d8ffff", "patched": "78ec ffff" },
        { "offset": "0x10", "type": "insert", "bytes": "deadbeef" },
        { "offset": "1A", "old": "00", "new": "01" },
        { "offset": "26", "original": "00", "patched": "02" } ] } ] }"#;
    let m = parse(json).unwrap();
    assert_eq!((m.title.as_str(), m.allow_partial), ("Stamina 50%", true));
    let c = &m.patches[0].changes;
    assert_eq!(
        c[0].anchor,
        Anchor::Entry {
            name: "Skill_CrowWing".into(),
            rel_offset: 116
        }
    );
    assert_eq!(
        c[0].edit,
        Edit::Replace {
            original: Some(vec![0xf0, 0xd8, 0xff, 0xff]),
            patched: vec![0x78, 0xec, 0xff, 0xff]
        }
    );
    assert_eq!(
        c[1].edit,
        Edit::Insert {
            bytes: vec![0xde, 0xad, 0xbe, 0xef]
        }
    );
    assert_eq!(
        (
            c[1].anchor.clone(),
            c[2].anchor.clone(),
            c[3].anchor.clone()
        ),
        (Anchor::Offset(16), Anchor::Offset(26), Anchor::Offset(26))
    );
    let fields = parse(r#"{"format":3,"targets":[{"file":"x.pabgb","intents":[{"entry":"A","field":"_n","new":5}]}]}"#).unwrap();
    assert_eq!(fields.patches[0].fields[0].field.as_deref(), Some("_n"));
    assert!(
        parse(r#"{"format":3,"intents":[]}"#)
            .unwrap_err()
            .to_string()
            .contains("without a file")
    );
}
