//! Tests of the dropsetinfo table, which has no verified layout: format-3
//! edits to it are refused, and the refusal does not depend on the installed game.

use super::fixtures::dropset_records;
use crate::tables::format3::{Intent, resolve};
use crate::tables::*;

#[test]
fn dropsetinfo_without_a_verified_layout_refuses_format3_edits() {
    assert!(
        table("dropsetinfo").is_none(),
        "dropsetinfo has no verified layout (docs/research/table-layouts.md, STORY-037)"
    );

    let (header, body, _) = dropset_records();
    let intents = vec![Intent {
        entry: Some("DropSet_Middle_Animal_Common".into()),
        key: None,
        field: Some("_dropInfoList[*]._dropRate".into()),
        op: "set".into(),
        new: serde_json::json!(1_000_000),
        old: None,
        matches: None,
    }];

    let (changes, failed) = resolve("dropsetinfo.staticinfobody", &header, &body, &intents);
    assert!(changes.is_empty(), "{changes:?}");
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].contains("no verified layout"), "{failed:?}");
}
