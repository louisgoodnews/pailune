//! Verdicts of the layout report: a layout matches only when it decodes the installed table exactly.

use crate::error::PailuneError;
use crate::tables::layout_report::check::{judge, report};
use crate::tables::layout_report::types::Verdict;
use crate::tables::tests::{layouts, wanted};

/// The shipped layout of the `wantedinfo` table used by the fixture.
fn wanted_layout() -> &'static crate::tables::Table {
    crate::tables::table("wantedinfo.pabgb").expect("wantedinfo layout")
}

#[test]
fn matching_table_gets_a_matching_verdict() {
    let (header, body) = wanted();
    assert_eq!(judge(wanted_layout(), &header, &body), Verdict::Matches);
}

#[test]
fn truncated_body_is_a_mismatch_not_a_match() {
    let (header, mut body) = wanted();
    body.pop();
    let verdict = judge(wanted_layout(), &header, &body);
    assert!(matches!(verdict, Verdict::Mismatch(_)), "{verdict:?}");
}

#[test]
fn unreadable_index_is_a_mismatch_not_a_match() {
    let (_, body) = wanted();
    let verdict = judge(wanted_layout(), &[], &body);
    assert!(matches!(verdict, Verdict::Mismatch(_)), "{verdict:?}");
}

#[test]
fn report_lists_every_layout_and_marks_only_the_readable_match() {
    let (header, body) = wanted();
    let report = report(|stem| match stem {
        "wantedinfo" => Ok((header.clone(), body.clone())),
        _ => Err(PailuneError::Invalid(format!("{stem} not in the archive"))),
    });
    assert_eq!(report.entries.len(), layouts().tables.len());
    assert_eq!(report.game_version, layouts().game_version);
    let entry = |name: &str| {
        report
            .entries
            .iter()
            .find(|e| e.table == name)
            .unwrap_or_else(|| panic!("no entry for {name}"))
    };
    assert_eq!(entry("wantedinfo").verdict, Verdict::Matches);
    assert!(
        report
            .entries
            .iter()
            .filter(|e| e.table != "wantedinfo")
            .all(|e| matches!(e.verdict, Verdict::Unreadable(_)))
    );
}

#[test]
fn report_does_not_call_a_changed_table_a_match() {
    let (header, mut body) = wanted();
    body.pop();
    let report = report(|stem| match stem {
        "wantedinfo" => Ok((header.clone(), body.clone())),
        _ => Err(PailuneError::Invalid(format!("{stem} not in the archive"))),
    });
    let wanted_entry = report
        .entries
        .iter()
        .find(|e| e.table == "wantedinfo")
        .expect("wantedinfo entry");
    assert_eq!(wanted_entry.verdict.label(), "mismatch");
    assert!(wanted_entry.verdict.reason().is_some());
}

#[test]
fn matches_has_no_reason_and_the_others_do() {
    assert_eq!(Verdict::Matches.reason(), None);
    assert_eq!(Verdict::Matches.label(), "matches");
    assert_eq!(Verdict::Mismatch("x".into()).reason(), Some("x"));
    assert_eq!(Verdict::Unreadable("y".into()).label(), "unreadable");
}
