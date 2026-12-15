//! The data types of the vanilla archives: the files a build wants, and the
//! vanilla table with the entries found for them.

use crate::paz::{pamt, papgt::Papgt};
use std::collections::{BTreeSet, HashMap};

/// Which vanilla files a build needs to know about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wanted {
    /// Exact virtual paths.
    pub paths: BTreeSet<String>,
    /// File names to find anywhere (for patches naming only a basename).
    pub names: BTreeSet<String>,
}

/// Vanilla group table plus the storage flags Pailune must reuse.
#[derive(Debug, Clone)]
pub struct Vanilla {
    pub papgt: Papgt,
    /// Wanted files: virtual path → (group name, record). First group wins.
    pub(super) located: HashMap<String, (String, pamt::FileRecord)>,
    /// Flags of the vanilla entries the overlay replaces.
    pub(super) flags: HashMap<String, u16>,
    /// Most common flags per file extension, for brand-new files.
    pub(super) by_extension: HashMap<String, u16>,
}
