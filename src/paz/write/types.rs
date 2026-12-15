//! The file and group types of a pack group: one encoded file to place, and
//! the finished `0.paz` and `0.pamt`.

/// One encoded file to place in the group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packed {
    /// Lowercase virtual path, e.g. `ui/xml/gamemain/play/view.html`.
    pub vpath: String,
    pub stored: Vec<u8>,
    pub orig_size: u32,
    pub flags: u16,
}

/// The finished group files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub paz: Vec<u8>,
    pub pamt: Vec<u8>,
    /// `pa_hash(pamt[12..])`, registered in `0.papgt`.
    pub pamt_crc: u32,
}
