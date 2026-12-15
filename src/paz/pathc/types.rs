//! The data types of the texture table: the map entries, the hash collisions
//! and the whole table.

use crate::paz::dds::TEMPLATE_SIZE;

/// One map entry: selector plus chunk sizes m1..m4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapEntry {
    pub selector: u32,
    pub m: [u32; 4],
}

/// One entry of a hash collision group, disambiguated by full path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Collision {
    pub path_offset: u32,
    pub record: u32,
    pub m: [u32; 4],
}

/// The whole table; unknown header words are preserved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pathc {
    pub unknown: [u32; 2],
    pub record_size: u32,
    pub records: Vec<Vec<u8>>,
    /// Sorted ascending, parallel to `map`.
    pub hashes: Vec<u32>,
    pub map: Vec<MapEntry>,
    pub collisions: Vec<Collision>,
    pub blob: Vec<u8>,
}

impl Pathc {
    /// A table with no entries (used when no textures are packed).
    pub fn empty() -> Self {
        Self {
            unknown: [0, 0],
            record_size: TEMPLATE_SIZE as u32,
            records: Vec::new(),
            hashes: Vec::new(),
            map: Vec::new(),
            collisions: Vec::new(),
            blob: Vec::new(),
        }
    }
}
