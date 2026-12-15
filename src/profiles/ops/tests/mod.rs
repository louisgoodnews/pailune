use super::*;
use crate::mod_engine::model::ModKind;

fn entry(name: &str, enabled: bool) -> ModEntry {
    ModEntry {
        name: name.into(),
        kind: ModKind::Asi,
        enabled,
        file_count: 1,
        paz_files: 0,
        installed_at: 0,
        source: String::new(),
        nexus: None,
        variant: None,
    }
}

#[test]
fn round_trip_reorders_and_reports_missing() {
    let reg = Registry {
        mods: vec![entry("a", true), entry("b", false), entry("c", true)],
    };
    let mut profile = capture("Main", &reg, "");
    profile.slots.reverse();
    profile.slots.push(ProfileSlot {
        name: "gone".into(),
        enabled: true,
    });
    let book = ProfileBook {
        profiles: vec![profile],
        active: None,
    };
    let (next, outcome) = apply(find(&book, "Main").unwrap(), &reg);
    let order: Vec<_> = next
        .mods
        .iter()
        .map(|m| (m.name.as_str(), m.enabled))
        .collect();
    assert_eq!(order, [("c", true), ("b", false), ("a", true)]);
    assert_eq!(outcome.missing, ["gone"]);
    assert!(find(&book, "Other").is_err());
}

mod export_tests;
