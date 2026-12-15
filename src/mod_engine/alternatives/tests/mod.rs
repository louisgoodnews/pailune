//! Unit tests for the `alternatives` module.

use super::*;

/// Stacks.
fn stacks(factor: u64) -> String {
    format!(
        r#"{{"modinfo": {{"title": "Stacks {factor}X"}}, "format": 3, "target": "iteminfo.pabgb",
          "intents": [{{"entry": "Arrow", "key": 50001, "field": "max_stack_count", "new": {}}}]}}"#,
        100 * factor
    )
}

/// Overlapping json files are alternatives in natural order.
#[test]
fn overlapping_json_files_are_alternatives_in_natural_order() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    [10, 2, 5].iter().for_each(|f| {
        std::fs::write(root.join(format!("stacks_{f}x.field.json")), stacks(*f)).unwrap();
    });
    // Changes another place: deployed alongside whichever is chosen.
    let other = r#"{"patches": [{"game_file": "skill.pabgb", "changes": [
        {"offset": 4, "original": "00", "patched": "01"}]}]}"#;
    std::fs::write(root.join("extra.json"), other).unwrap();
    let found = alternatives(root);
    let names: Vec<_> = found
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("stacks_2x.field.json", "Stacks 2X"),
            ("stacks_5x.field.json", "Stacks 5X"),
            ("stacks_10x.field.json", "Stacks 10X")
        ]
    );
    std::fs::remove_file(root.join("stacks_5x.field.json")).unwrap();
    std::fs::remove_file(root.join("stacks_10x.field.json")).unwrap();
    assert!(alternatives(root).is_empty(), "one file is no choice");
}

mod e2e;
