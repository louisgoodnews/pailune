//! `meta/0.paver`: game version plus checksum (read only, never written).

use super::hash::pa_hash;
use super::reader::Reader;
use crate::error::{PailuneError, Result};

/// The installed game build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
    pub checksum: u32,
}

/// Parses and verifies the version file. The major, minor and patch numbers
/// are the first three u16 values in both layouts. The last u32 is the
/// `pa_hash` of every byte before it (10-byte legacy file, 28-byte build 2.7.1
/// file; VERIFIED, see docs/paz-format.md §3). Bytes in between are opaque.
pub fn parse(data: &[u8]) -> Result<GameVersion> {
    let body = data
        .len()
        .checked_sub(4)
        .filter(|len| *len >= 6)
        .ok_or_else(|| PailuneError::Archive("truncated data: 0.paver".into()))?;
    let mut r = Reader::new(data);
    let (major, minor, patch) = (r.u16()?, r.u16()?, r.u16()?);
    let checksum = Reader::at(data, body).u32()?;
    match pa_hash(&data[..body]) == checksum {
        true => Ok(GameVersion {
            major,
            minor,
            patch,
            checksum,
        }),
        false => Err(PailuneError::Archive("0.paver checksum mismatch".into())),
    }
}

impl std::fmt::Display for GameVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
pub(crate) mod tests;
