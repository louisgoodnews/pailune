//! File extensions of the current index layout, which keeps only the stem in
//! the name trie and the extension ID in bits 8..11 of each record's flags.

/// Bit shift of the extension ID inside a record's `flags`.
pub(crate) const SHIFT: u32 = 8;

/// Mask of the extension ID after the shift.
pub(crate) const MASK: u16 = 0x0F;

/// The suffix for an extension ID. Only the table IDs are known: 8 is the
/// `.staticinfobody` and 9 the `.staticinfoheader` of a table. Other IDs get
/// a placeholder `.#N` so that their paths stay distinct; their real
/// extensions are not yet mapped.
pub(crate) fn suffix(id: u16) -> String {
    match id {
        8 => ".staticinfobody".to_string(),
        9 => ".staticinfoheader".to_string(),
        other => format!(".#{other}"),
    }
}

/// The extension ID stored in a record's `flags`.
pub(crate) fn id_of(flags: u16) -> u16 {
    (flags >> SHIFT) & MASK
}
