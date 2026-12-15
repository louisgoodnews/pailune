//! Test helpers and tests for the `overlay::patches` module.

//! Byte-patch JSON mods end to end: shared item-table fixtures and the tests.

/// The game file holding the item table body.
pub(crate) const BODY: &str = "gamedata/binarystaticinfo__/bin/iteminfo.staticinfobody";
/// The game file holding the item table header.
pub(crate) const HEADER: &str = "gamedata/binarystaticinfo__/bin/iteminfo.staticinfoheader";

/// A two-record item table: "Potion" (stack 0x05) and "Arrow" (stack 0x10).
pub(crate) fn item_table() -> (Vec<u8>, Vec<u8>) {
    let record = |key: u32, name: &str, stack: u8| {
        [
            &key.to_le_bytes()[..],
            &(name.len() as u32).to_le_bytes(),
            name.as_bytes(),
            &[0, stack, 0, 0, 0],
        ]
        .concat()
    };
    let (a, b) = (record(1, "Potion", 0x05), record(2, "Arrow", 0x10));
    let header = [
        &2u16.to_le_bytes()[..],
        &1u32.to_le_bytes(),
        &0u32.to_le_bytes(),
        &2u32.to_le_bytes(),
        &(a.len() as u32).to_le_bytes(),
    ]
    .concat();
    ([a, b].concat(), header)
}

/// Maps bytes to text one byte per character, so binary data survives as a string.
pub(crate) fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|b| *b as char).collect()
}

mod apply;
mod css;
