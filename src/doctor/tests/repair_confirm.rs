//! The confirmation gate and the dry run: nothing changes until the user confirms.

use super::repair::{Reverted, orphan_with_original};
use super::{Install, install, manifest};
use crate::doctor::{confirm, plan, repair, scan};
use crate::symlink::Manifest;
use std::fs;

/// A fake install with one orphan link recorded in the returned manifest.
#[cfg(unix)]
fn with_orphan() -> (Install, Manifest) {
    let fx = install();
    let orphan = orphan_with_original(&fx.info.game_dir);
    let links = manifest(vec![orphan]);
    (fx, links)
}

#[cfg(unix)]
#[test]
fn dry_run_lists_the_unlink_and_changes_nothing() {
    let (fx, links) = with_orphan();
    let steps = plan(&scan(&fx.info, &links));
    assert!(steps.iter().any(|step| step.starts_with("unlink ")));
    let target = &links.links[0].target;
    assert!(
        fs::symlink_metadata(target)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read_to_string(target.with_extension("dll.bak")).unwrap(),
        "original"
    );
    assert_eq!(links.links.len(), 1);
}

#[cfg(unix)]
#[test]
fn repair_without_confirmation_is_refused_and_changes_nothing() {
    let (fx, links) = with_orphan();
    let findings = scan(&fx.info, &links);
    assert!(!findings.is_empty());
    let refused = confirm(false).expect_err("no --yes means no repair");
    assert!(refused.to_string().contains("--yes"));
    let target = &links.links[0].target;
    assert!(
        fs::symlink_metadata(target)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(links.links.len(), 1);
}

#[cfg(unix)]
#[test]
fn confirmed_repair_unlinks_the_orphan_found_by_scan() {
    let (fx, mut links) = with_orphan();
    let target = links.links[0].target.clone();
    let findings = scan(&fx.info, &links);
    let token = confirm(true).expect("--yes confirms");
    let mut journal = Reverted::default();
    let outcome = repair(&fx.info, &mut links, &mut journal, &findings, token).unwrap();
    assert_eq!(outcome.links.linked, 1);
    assert!(links.links.is_empty());
    assert_eq!(fs::read_to_string(&target).unwrap(), "original");
    assert_eq!(*journal.0.borrow(), vec![target]);
}
