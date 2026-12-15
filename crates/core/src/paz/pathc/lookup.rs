//! Finds the template record and chunk sizes registered for a virtual path.

use super::key::key;
use super::types::Pathc;

impl Pathc {
    /// The full path stored at `offset` in the collision blob.
    pub(super) fn blob_path(&self, offset: u32) -> &[u8] {
        let rest = self.blob.get(offset as usize..).unwrap_or_default();
        &rest[..rest.iter().position(|b| *b == 0).unwrap_or(rest.len())]
    }

    /// Template record and chunk sizes currently registered for `vpath`.
    pub fn lookup(&self, vpath: &str) -> Option<(&[u8], [u32; 4])> {
        let i = self.hashes.binary_search(&key(vpath)).ok()?;
        let entry = self.map[i];
        let (record, m) = match entry.selector >> 16 {
            0xFFFF => (entry.selector & 0xFFFF, entry.m),
            _ => {
                let path = format!("/{}", vpath.to_lowercase());
                let (start, end) = ((entry.selector >> 16) & 0xFF, entry.selector >> 24);
                let c = self
                    .collisions
                    .get(start as usize..end as usize)?
                    .iter()
                    .find(|c| self.blob_path(c.path_offset) == path.as_bytes())?;
                (c.record, c.m)
            }
        };
        self.records.get(record as usize).map(|r| (r.as_slice(), m))
    }
}
