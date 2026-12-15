//! Tests for the `symlink` module.

use crate::error::Result;
use crate::symlink::journal::Journal;
use crate::symlink::{FileStamp, LinkRecord};
use std::path::Path;

mod copies;

mod crash;

/// A journal that persists nothing (tests).
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct NullJournal;

impl Journal for NullJournal {
    fn link_planned(&self, _: &LinkRecord) -> Result<()> {
        Ok(())
    }
    fn link_stamped(&self, _: &Path, _: &FileStamp) -> Result<()> {
        Ok(())
    }
    fn link_reverted(&self, _: &Path) -> Result<()> {
        Ok(())
    }
    fn dir_planned(&self, _: &Path) -> Result<()> {
        Ok(())
    }
    fn dirs_cleared(&self) -> Result<()> {
        Ok(())
    }
}
