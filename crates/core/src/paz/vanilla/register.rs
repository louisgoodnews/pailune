//! Registers the overlay groups in front of the vanilla group table.

use crate::paz::papgt::{GroupEntry, Papgt};

/// Language mask of added groups: what DMM and JMM register their groups
/// with (`docs/research/dmm-analysis.md`), not the vanilla groups' `0x7FFF`.
pub const OVERLAY_LANG: u16 = 0x3FFF;

/// The vanilla table with `overlays` registered in front (highest priority
/// first), as DMM does: index 0 onwards, so their names also come first in
/// the string table.
pub fn register(vanilla: &Papgt, overlays: &[(String, u32)]) -> Papgt {
    let lang_mask = OVERLAY_LANG;
    let added = overlays.iter().map(|(name, crc)| GroupEntry {
        is_optional: false,
        lang_mask,
        name: name.clone(),
        pamt_crc: *crc,
    });
    Papgt {
        groups: added.chain(vanilla.groups.iter().cloned()).collect(),
        ..vanilla.clone()
    }
}
