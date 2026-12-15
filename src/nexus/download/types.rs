//! The download job, its fetched result and the progress type.

use super::super::{NexusFile, NexusMod, NxmLink};
use super::Integrity;
use std::path::PathBuf;

/// What to download and how to stage it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadJob {
    pub mod_id: u64,
    pub file_id: u64,
    /// Present when started from an `nxm://` link (needed for free accounts).
    pub nxm: Option<NxmLink>,
    /// Existing staged mod to replace (update), if any.
    pub replace: Option<String>,
    /// Slug of the collection this file is installed for, if any.
    pub collection: Option<String>,
}

/// A downloaded archive with the metadata needed to stage it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub archive: PathBuf,
    pub info: NexusMod,
    pub file: NexusFile,
    pub integrity: Integrity,
}

/// Progress callback: `(bytes done, total bytes)`.
pub type Progress<'a> = &'a dyn Fn(u64, Option<u64>);
