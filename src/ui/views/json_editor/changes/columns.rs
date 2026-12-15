//! Column widths of the change table, and the text that says where a change applies.

use crate::patch::Anchor;

/// Column widths: what and where, original, new.
pub(super) const WIDTHS: [f32; 3] = [170.0, 110.0, 120.0];

/// Where a change applies, as the mod author wrote it.
pub(super) fn anchor(anchor: &Anchor) -> String {
    match anchor {
        Anchor::Entry { name, rel_offset } => format!("{name} +{rel_offset}"),
        Anchor::Offset(offset) => format!("@0x{offset:x}"),
    }
}
