//! Repairs of orphan links, through the undeploy rules and the journal.

use super::{install, manifest, record};
use crate::doctor::Finding;
use crate::doctor::repair::{Confirmed, PapgtOutcome, repair};
use crate::error::Result;
use crate::symlink::journal::Journal;
use crate::symlink::{FileStamp, LinkRecord, Manifest};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

/// A journal that remembers which links were reverted.
#[derive(Default)]
pub(super) struct Reverted(pub(super) RefCell<Vec<PathBuf>>);

impl Journal for Reverted {
    fn link_planned(&self, _: &LinkRecord) -> Result<()> {
        Ok(())
    }
    fn link_stamped(&self, _: &Path, _: &FileStamp) -> Result<()> {
        Ok(())
    }
    fn link_reverted(&self, target: &Path) -> Result<()> {
        self.0.borrow_mut().push(target.to_path_buf());
        Ok(())
    }
    fn dir_planned(&self, _: &Path) -> Result<()> {
        Ok(())
    }
    fn dirs_cleared(&self) -> Result<()> {
        Ok(())
    }
}

/// An orphan link whose original was moved to `.bak`: the link points at a
/// staged file that no longer exists. Returns the record that describes it.
#[cfg(unix)]
pub(super) fn orphan_with_original(game_dir: &Path) -> LinkRecord {
    let target = game_dir.join("bin64/winmm.dll");
    let backup = game_dir.join("bin64/winmm.dll.bak");
    fs::create_dir_all(game_dir.join("bin64")).unwrap();
    fs::write(&backup, "original").unwrap();
    let source = game_dir.join("staging/winmm.dll");
    std::os::unix::fs::symlink(&source, &target).unwrap();
    record(target, source, Some(backup))
}

#[cfg(unix)]
#[test]
fn repair_unlinks_an_orphan_and_restores_its_original_through_the_journal() {
    let fx = install();
    let orphan = orphan_with_original(&fx.info.game_dir);
    let target = orphan.target.clone();
    let mut links = manifest(vec![orphan]);
    let findings = vec![Finding::OrphanLink {
        target: target.clone(),
        source: fx.info.game_dir.join("staging/winmm.dll"),
    }];
    let mut journal = Reverted::default();
    let outcome = repair(&fx.info, &mut links, &mut journal, &findings, Confirmed).unwrap();
    assert_eq!(outcome.links.linked, 1);
    assert_eq!(outcome.links.backed_up, 1);
    assert_eq!(fs::read_to_string(&target).unwrap(), "original");
    assert!(links.links.is_empty());
    assert_eq!(*journal.0.borrow(), vec![target]);
    assert_eq!(outcome.papgt, PapgtOutcome::Untouched);
}

#[cfg(unix)]
#[test]
fn repair_keeps_a_record_whose_source_is_present() {
    let fx = install();
    let orphan = orphan_with_original(&fx.info.game_dir);
    let source = orphan.source.clone();
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, "staged").unwrap();
    let target = orphan.target.clone();
    let mut links = manifest(vec![orphan]);
    let findings = vec![Finding::OrphanLink {
        target: target.clone(),
        source,
    }];
    let mut journal = Reverted::default();
    repair(&fx.info, &mut links, &mut journal, &findings, Confirmed).unwrap();
    assert_eq!(links.links.len(), 1, "a healed link must stay recorded");
    assert!(journal.0.borrow().is_empty());
}

#[test]
fn repair_ignores_findings_it_has_no_repair_for() {
    let fx = install();
    let bak = fx.info.game_dir.join("stale.dll.bak");
    fs::create_dir_all(&fx.info.game_dir).unwrap();
    fs::write(&bak, "keep me").unwrap();
    let findings = vec![Finding::StaleBak {
        path: bak.clone(),
        reason: "test".into(),
    }];
    let mut links = Manifest::default();
    let mut journal = Reverted::default();
    let outcome = repair(&fx.info, &mut links, &mut journal, &findings, Confirmed).unwrap();
    assert_eq!(fs::read_to_string(&bak).unwrap(), "keep me");
    assert_eq!(outcome.links, crate::symlink::Report::default());
    assert_eq!(outcome.papgt, PapgtOutcome::Untouched);
}
