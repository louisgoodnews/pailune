//! Tests of the index parser against the worked example in `docs/paz-format.md`.

mod layouts;
pub(crate) mod trie;
mod varint;

use super::types::PazInfo;

use super::*;

/// `0013/0.pamt`, transcribed from `docs/paz-format.md` §5.4.
fn sample() -> Vec<u8> {
    let hex = concat!(
        "f3d9ba0e0100000032020e61000000008245715e5024100018000000ffffffff",
        "08616973637269707400000000062f62696e5f5f26000000ffffffff0b616963",
        "686172742e706169ffffffff117061746866696e647461626c652e7061690200",
        "0000dc45ade9000000000000000000000000c4826ad30d000000000000000200",
        "000002000000000000000000000081f60f00bd5c3600000002001000000090f6",
        "0f00b62d00008723030000000200",
    );
    let clean: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    (0..clean.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn parses_the_documented_example() {
    let pamt = parse("0013", &sample()).unwrap();
    assert_eq!(
        pamt.pazs,
        vec![PazInfo {
            index: 0,
            crc: 0x5E71_4582,
            size: 0x10_2450
        }]
    );
    let rec = pamt.files["aiscript/bin__/pathfindtable.pai"];
    assert_eq!(
        (rec.offset, rec.stored_size, rec.orig_size, rec.flags),
        (0x0F_F690, 11_702, 205_703, 2)
    );
    assert_eq!(pamt.files.len(), 2);
}
