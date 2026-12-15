//! Tests of the shipped dropset layout: rates and counts inside a list of structs.

use super::fixtures::dropset_records;
use crate::tables::format3::{Intent, resolve};
use crate::tables::*;

#[test]
#[ignore = "dropsetinfo layout is disabled for the installed build (docs/research/table-layouts.md)"]
fn shipped_dropsetinfo_layout_resolves_and_modifies_rates_and_amounts() {
    let table =
        table("dropsetinfo").expect("dropsetinfo layout exists in shipped table-layouts.json");
    assert_eq!(table.class, "DropSetInfo");
    assert_eq!(table.key_size, 4);
    assert!(table.partial);

    let (header, body, r1_payload) = dropset_records();

    // Verify spans fit
    let spans1 = spans(table, &r1_payload).expect("r1 spans match dropsetinfo layout");
    assert_eq!(spans1.len(), 3); // _isBlocked, _headerPadding, _dropInfoList

    // Test format3 resolve with wildcards and specific indices:
    // 1. Set all drop rates to 100% (1_000_000) on DropSet_Middle_Animal_Common (batch 1 test 3)
    // 2. Set min and max drop count on entry 0 to 30 (batch 1 test 2)
    let intents = vec![
        Intent {
            entry: Some("DropSet_Middle_Animal_Common".into()),
            key: None,
            field: Some("_dropInfoList[*]._dropRate".into()),
            op: "set".into(),
            new: serde_json::json!(1_000_000),
            old: None,
            matches: None,
        },
        Intent {
            entry: Some("DropSet_Middle_Animal_Common".into()),
            key: None,
            field: Some("_dropInfoList[0]._minDropCount".into()),
            op: "set".into(),
            new: serde_json::json!(30),
            old: None,
            matches: None,
        },
        Intent {
            entry: Some("DropSet_Middle_Animal_Common".into()),
            key: None,
            field: Some("_dropInfoList[0]._maxDropCount".into()),
            op: "set".into(),
            new: serde_json::json!(30),
            old: None,
            matches: None,
        },
    ];

    let (changes, failed) = resolve("dropsetinfo.staticinfobody", &header, &body, &intents);
    assert!(failed.is_empty(), "{failed:?}");
    assert_eq!(changes.len(), 4); // 2 rates + 1 min count + 1 max count

    // Apply patch over body
    let patch = crate::patch::FilePatch {
        game_file: "dropsetinfo.staticinfobody".into(),
        signature: None,
        changes,
        fields: Vec::new(),
    };
    let mut patched_body = body.clone();
    let report = crate::patch::apply::apply_over(
        &mut patched_body,
        &patch,
        Some(&header),
        true,
        false,
        None,
    );
    assert_eq!(report.applied, 4);
    assert!(report.failed.is_empty(), "{:?}", report.failed);

    // Inspect patched record to verify values
    let all_recs = records(&header, &patched_body).unwrap();
    let inspected = browser::inspect_record("dropsetinfo", &all_recs[0], &patched_body);
    assert_eq!(inspected.name, "DropSet_Middle_Animal_Common");
    assert_eq!(inspected.fields.len(), 3);

    // _dropInfoList field is decoded into JSON
    let list_field = &inspected.fields[2];
    assert_eq!(list_field.name, "_dropInfoList");
    let parsed_json: serde_json::Value =
        serde_json::from_str(&list_field.value).expect("list:struct value decodes to valid JSON");
    assert_eq!(parsed_json.as_array().unwrap().len(), 2);

    let elem0 = &parsed_json.as_array().unwrap()[0];
    assert_eq!(elem0["_dropRate"], 1_000_000);
    assert_eq!(elem0["_minDropCount"], 30);
    assert_eq!(elem0["_maxDropCount"], 30);
    assert_eq!(elem0["_itemKey"], 5001);

    let elem1 = &parsed_json.as_array().unwrap()[1];
    assert_eq!(elem1["_dropRate"], 1_000_000);
    assert_eq!(elem1["_minDropCount"], 1);
    assert_eq!(elem1["_maxDropCount"], 3);
}
