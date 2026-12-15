//! The values that describe a redirected file and the archive that holds it.

/// Where a redirected file's entry now lives in the added archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub offset: u32,
    pub stored_size: u32,
    pub orig_size: u32,
    pub flags: u16,
}

/// The added archive: its checksum and size, for the archive table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddedPaz {
    pub crc: u32,
    pub size: u32,
}
