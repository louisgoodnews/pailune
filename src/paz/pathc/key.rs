//! The hash that keys a virtual path in the texture table.

use crate::paz::hash::pa_hash;

/// Key of a virtual path.
pub fn key(vpath: &str) -> u32 {
    pa_hash(format!("/{}", vpath.to_lowercase()).as_bytes())
}
