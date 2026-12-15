//! The text and JSON renderings of findings.

use crate::doctor::{Finding, describe, to_json};

fn sample() -> Vec<Finding> {
    vec![
        Finding::OrphanLink {
            target: "game/bin64/a.dll".into(),
            source: "staging/a.dll".into(),
        },
        Finding::StaleBak {
            path: "game/b.dll.bak".into(),
            reason: "no link record refers to it".into(),
        },
    ]
}

#[test]
fn text_has_one_line_per_finding() {
    let text = describe(&sample());
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(lines[0].starts_with("- orphan link"));
    assert!(lines[1].contains("stale backup"));
}

#[test]
fn json_names_each_kind_and_whether_it_is_repairable() {
    let value = to_json(&sample());
    let items = value.as_array().expect("an array");
    assert_eq!(items[0]["kind"], "orphan_link");
    assert_eq!(items[0]["repairable"], true);
    assert_eq!(items[1]["kind"], "stale_bak");
    assert_eq!(items[1]["repairable"], false);
}

#[test]
fn no_findings_give_an_empty_json_array() {
    assert_eq!(to_json(&[]), serde_json::json!([]));
    assert_eq!(describe(&[]), "");
}
