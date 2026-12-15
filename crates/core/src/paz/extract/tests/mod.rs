use super::*;

#[test]
fn decodes_encrypted_lz4_entries() {
    let original = b"<root><item stack=\"999\"/></root>".repeat(20);
    let mut stored = lz4_flex::block::compress(&original);
    crypto::apply("ui/test.xml", &mut stored).unwrap();
    let record = FileRecord {
        paz_index: 0,
        offset: 0,
        stored_size: stored.len() as u32,
        orig_size: original.len() as u32,
        flags: 0x32,
    };
    assert_eq!(decode("ui/test.xml", &record, stored).unwrap(), original);
}
