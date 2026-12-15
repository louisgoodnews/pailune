//! Adds or replaces the texture entry of a virtual path in the table.

use super::key::key;
use super::types::{MapEntry, Pathc};
use crate::error::{PailuneError, Result};

/// Direct selectors carry `0xFFFF` in the high half.
pub(super) const DIRECT: u32 = 0xFFFF_0000;

impl Pathc {
    /// Adds or replaces the entry for `vpath` (§6.3).
    pub fn upsert(&mut self, vpath: &str, template: &[u8], m: [u32; 4]) -> Result<()> {
        if template.len() != self.record_size as usize {
            return Err(PailuneError::Archive(
                "texture template has the wrong size".into(),
            ));
        }
        let record = match self.records.iter().position(|r| r == template) {
            Some(i) => i,
            None => {
                self.records.push(template.to_vec());
                self.records.len() - 1
            }
        } as u32;
        if record > 0xFFFF {
            return Err(PailuneError::Archive("too many texture templates".into()));
        }
        match self.hashes.binary_search(&key(vpath)) {
            Ok(i) if self.map[i].selector >> 16 == 0xFFFF => {
                self.map[i] = MapEntry {
                    selector: DIRECT | record,
                    m,
                }
            }
            Ok(i) => {
                let path = format!("/{}", vpath.to_lowercase());
                let (start, end) = (
                    (self.map[i].selector >> 16) & 0xFF,
                    self.map[i].selector >> 24,
                );
                let found = (start..end).find(|j| {
                    self.blob_path(self.collisions[*j as usize].path_offset) == path.as_bytes()
                });
                let j = found.ok_or_else(|| {
                    PailuneError::Archive(format!("{vpath}: hash collides with another texture"))
                })?;
                let c = &mut self.collisions[j as usize];
                (c.record, c.m) = (record, m);
            }
            Err(i) => {
                self.hashes.insert(i, key(vpath));
                self.map.insert(
                    i,
                    MapEntry {
                        selector: DIRECT | record,
                        m,
                    },
                );
            }
        }
        Ok(())
    }
}
