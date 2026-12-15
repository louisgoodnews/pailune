use super::*;

#[test]
fn decodes_compressed_pac_mesh() {
    let mut header = vec![0u8; HEADER_SIZE];
    header[0..4].copy_from_slice(b"PAR ");
    header[4..8].copy_from_slice(&0x01000903u32.to_le_bytes());

    let sec0_raw = b"SECTION_0_VERTICES_DATA_ABCDEF".repeat(5);
    let sec0_comp = lz4_flex::block::compress(&sec0_raw);

    let sec1_raw = b"SECTION_1_INDICES_DATA_123456".repeat(3);
    let sec1_comp = lz4_flex::block::compress(&sec1_raw);

    // Stamp sections in header
    // Section 0
    header[16..20].copy_from_slice(&(sec0_comp.len() as u32).to_le_bytes());
    header[20..24].copy_from_slice(&(sec0_raw.len() as u32).to_le_bytes());
    // Section 1
    header[24..28].copy_from_slice(&(sec1_comp.len() as u32).to_le_bytes());
    header[28..32].copy_from_slice(&(sec1_raw.len() as u32).to_le_bytes());

    let mut stored = header.clone();
    stored.extend_from_slice(&sec0_comp);
    stored.extend_from_slice(&sec1_comp);

    let orig_size = HEADER_SIZE + sec0_raw.len() + sec1_raw.len();
    let decoded = decode(&stored, orig_size).expect("decode pac");

    assert_eq!(decoded.len(), orig_size);
    assert_eq!(&decoded[0..4], b"PAR ");
    assert_eq!(
        &decoded[HEADER_SIZE..HEADER_SIZE + sec0_raw.len()],
        &sec0_raw[..]
    );
    assert_eq!(&decoded[HEADER_SIZE + sec0_raw.len()..], &sec1_raw[..]);

    // Verify updated header in decoded file has stored_size == orig_size
    let s0_s = u32::from_le_bytes(decoded[16..20].try_into().unwrap()) as usize;
    let s0_o = u32::from_le_bytes(decoded[20..24].try_into().unwrap()) as usize;
    assert_eq!(s0_s, s0_o);
    assert_eq!(s0_o, sec0_raw.len());
}

#[test]
fn uncompressed_pac_passes_through() {
    let plain = b"PAR \x03\x09\x00\x01data".repeat(10);
    let decoded = decode(&plain, plain.len()).unwrap();
    assert_eq!(decoded, plain);
}
