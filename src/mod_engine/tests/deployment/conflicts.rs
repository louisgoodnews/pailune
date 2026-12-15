//! Conflict analysis: which mod wins and which loses a shared file.

use crate::mod_engine::tests::{enabled_registry, fixture, write};
use crate::mod_engine::{conflicts, install, registry};
use std::path::Path;

/// Conflict analysis names the winner and the loser of a shared file.
#[test]
fn conflicts_report_winners_and_losers() {
    let fx = fixture();
    write(&fx.sources.join("A/bin64/shared.asi"), "a");
    write(&fx.sources.join("B/bin64/shared.asi"), "b");
    write(&fx.sources.join("B/only_b.asi"), "b");
    install::import(&fx.sources.join("A"), &fx.staging).unwrap();
    install::import(&fx.sources.join("B"), &fx.staging).unwrap();
    let reg = enabled_registry(&fx);
    let report = conflicts::analyze(&fx.config, &fx.staging, &reg).unwrap();
    let (a, b) = (&report["A"], &report["B"]);
    assert_eq!(
        (a.wins.len(), a.loses.len(), b.wins.len(), b.loses.len()),
        (0, 1, 1, 0)
    );
    assert_eq!(a.loses[0].file, Path::new("bin64/shared.asi"));
    assert_eq!(a.loses[0].other, "B");
    let only_a = registry::with_enabled(&reg, "B", false);
    assert!(
        conflicts::analyze(&fx.config, &fx.staging, &only_a)
            .unwrap()
            .is_empty()
    );
}
