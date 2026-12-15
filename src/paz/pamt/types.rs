//! The records of a group index: the `.paz` files it lists and where each file
//! lives inside them.

use std::collections::HashMap;

/// One `.paz` data file of the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PazInfo {
    pub index: u32,
    pub crc: u32,
    pub size: u32,
}

/// Where one file lives and how it is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileRecord {
    pub paz_index: u16,
    pub offset: u32,
    pub stored_size: u32,
    pub orig_size: u32,
    pub flags: u16,
}

/// A parsed index: virtual path (lowercase, `/`-separated) → record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pamt {
    pub crc: u32,
    pub unknown: u32,
    pub pazs: Vec<PazInfo>,
    pub files: HashMap<String, FileRecord>,
}
