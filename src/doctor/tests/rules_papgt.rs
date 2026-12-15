//! Pure rules for the `0.papgt` table, snapshot age and repairability.

use crate::backup::MetaBackup;
use crate::doctor::Finding;
use crate::doctor::rules::{papgt_problems, snapshot_finding};
use crate::paz::papgt::{GroupEntry, Papgt};
use std::path::Path;

fn group(name: &str, is_optional: bool, crc: u32) -> GroupEntry {
    GroupEntry {
        is_optional,
        lang_mask: 0,
        name: name.into(),
        pamt_crc: crc,
    }
}

#[test]
fn papgt_agrees_when_every_index_matches() {
    let table = Papgt {
        format: Default::default(),
        unknown0: 0,
        unknown1: 0,
        groups: vec![group("0000", false, 7)],
    };
    assert!(papgt_problems(&table, |_| Some(7)).is_empty());
}

#[test]
fn papgt_disagrees_with_a_differing_index() {
    let table = Papgt {
        format: Default::default(),
        unknown0: 0,
        unknown1: 0,
        groups: vec![group("0000", false, 7)],
    };
    let problems = papgt_problems(&table, |_| Some(8));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("0000"));
}

#[test]
fn papgt_requires_present_groups_but_not_optional_ones() {
    let table = Papgt {
        format: Default::default(),
        unknown0: 0,
        unknown1: 0,
        groups: vec![group("0000", false, 7), group("0001", true, 9)],
    };
    let problems = papgt_problems(&table, |_| None);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("0000"));
}

#[test]
fn outdated_snapshot_is_stale_and_others_are_not() {
    let bak = Path::new("meta/0.papgt.bak");
    assert!(snapshot_finding(MetaBackup::Outdated, bak).is_some());
    assert_eq!(snapshot_finding(MetaBackup::Current, bak), None);
    assert_eq!(snapshot_finding(MetaBackup::Missing, bak), None);
}

#[test]
fn only_orphans_and_papgt_are_repairable() {
    let orphan = Finding::OrphanLink {
        target: "a".into(),
        source: "b".into(),
    };
    let papgt = Finding::PapgtMismatch {
        problems: Vec::new(),
    };
    let dangling = Finding::DanglingLink { target: "c".into() };
    let stale = Finding::StaleBak {
        path: "d".into(),
        reason: String::new(),
    };
    assert!(orphan.repairable() && papgt.repairable());
    assert!(!dangling.repairable() && !stale.repairable());
}
