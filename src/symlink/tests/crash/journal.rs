//! A journal that stops a deploy after a set number of writes.

use crate::db::links::DbJournal;
use crate::error::{PailuneError, Result};
use crate::symlink::LinkRecord;
use crate::symlink::journal::Journal;
use std::path::Path;

/// Delegates to the database, then "dies" after `budget` journal writes —
/// either before the next write or right after it (before the filesystem
/// change it announces).
pub(super) struct Dying<'a> {
    pub(super) inner: DbJournal<'a>,
    pub(super) budget: usize,
    pub(super) after_write: bool,
}

impl Dying<'_> {
    fn spend(&mut self) -> Result<()> {
        match self.budget {
            0 => Err(PailuneError::Invalid("simulated crash".into())),
            _ => {
                self.budget -= 1;
                Ok(())
            }
        }
    }
}

impl Journal for Dying<'_> {
    fn link_planned(&mut self, record: &LinkRecord) -> Result<()> {
        if self.after_write && self.budget == 0 {
            self.inner.link_planned(record)?;
        }
        self.spend()?;
        self.inner.link_planned(record)
    }
    fn link_stamped(&mut self, target: &Path, stamp: &crate::symlink::FileStamp) -> Result<()> {
        if self.after_write && self.budget == 0 {
            self.inner.link_stamped(target, stamp)?;
        }
        self.spend()?;
        self.inner.link_stamped(target, stamp)
    }
    fn link_reverted(&mut self, target: &Path) -> Result<()> {
        self.inner.link_reverted(target)
    }
    fn dir_planned(&mut self, dir: &Path) -> Result<()> {
        if self.after_write && self.budget == 0 {
            self.inner.dir_planned(dir)?;
        }
        self.spend()?;
        self.inner.dir_planned(dir)
    }
    fn dirs_cleared(&mut self) -> Result<()> {
        self.inner.dirs_cleared()
    }
}
