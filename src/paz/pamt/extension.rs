//! File extensions of the current index layout, which keeps only the stem in
//! the name trie and the extension ID in bits 8..11 of each record's flags.
//!
//! The ID is local to a pack group: the same ID names a DDS texture in one
//! group and a table header in another. A mapping is therefore keyed by the
//! group and the ID.

/// Bit shift of the extension ID inside a record's `flags`.
pub(crate) const SHIFT: u32 = 8;

/// Mask of the extension ID after the shift.
pub(crate) const MASK: u16 = 0x0F;

/// Verified `(group, ID, suffix)` rows on the installed game. Rows marked
/// "decrypt" were checked by decrypting sampled entries with the candidate
/// name (stem plus suffix) and requiring exact LZ4 sizes; see
/// `docs/paz-format.md` §5.2.1 for the counts and the other pairs.
const VERIFIED: &[(&str, u16, &str)] = &[
    ("0000", 3, ".pami"),
    ("0000", 6, ".xml"),
    ("0000", 9, ".dds"),
    ("0001", 4, ".xml"),
    ("0003", 1, ".material"),
    ("0003", 2, ".xml"),
    ("0003", 3, ".technique"),
    ("0007", 1, ".xml"),
    ("0007", 7, ".pami"),
    ("0008", 1, ".xml"),
    ("0008", 8, ".staticinfobody"),
    ("0008", 9, ".staticinfoheader"),
    ("0009", 7, ".dds"),
    ("0009", 13, ".xml"),
    ("0010", 8, ".xml"),
    ("0011", 1, ".xml"),
    ("0011", 7, ".spline"),
    ("0012", 1, ".xml"),
    ("0012", 3, ".dds"),
    ("0012", 4, ".ani"),
    ("0014", 2, ".uianiminit"),
    ("0015", 5, ".pami"),
];

/// The suffix for an extension ID in pack group `group` (its folder name).
/// A verified row gives its suffix. Any other pair gets a placeholder `.#N`
/// so that paths stay distinct; its real extension is not yet mapped.
pub(crate) fn suffix(group: &str, id: u16) -> String {
    VERIFIED
        .iter()
        .find(|(row_group, row_id, _)| *row_group == group && *row_id == id)
        .map_or_else(|| format!(".#{id}"), |(_, _, suffix)| (*suffix).to_string())
}

/// The extension ID stored in a record's `flags`.
pub(crate) fn id_of(flags: u16) -> u16 {
    (flags >> SHIFT) & MASK
}

#[cfg(test)]
pub(crate) mod tests;
