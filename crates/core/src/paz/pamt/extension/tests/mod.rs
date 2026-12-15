//! Synthetic checks of the per-group extension table and the flag decoder.

use super::*;

#[test]
fn the_verified_group_maps_ids_8_and_9_to_the_staticinfo_pair() {
    assert_eq!(suffix("0008", 8), ".staticinfobody");
    assert_eq!(suffix("0008", 9), ".staticinfoheader");
}

#[test]
fn the_same_id_in_another_group_is_not_a_staticinfo_file() {
    // Group 0000 uses ID 9 for DDS textures, so it must not become a header.
    assert_eq!(suffix("0000", 9), ".dds");
    assert_eq!(suffix("0014", 9), ".#9");
}

#[test]
fn unverified_pairs_stay_placeholders() {
    assert_eq!(suffix("0008", 10), ".#10");
    assert_eq!(suffix("", 8), ".#8");
}

#[test]
fn the_id_is_bits_eight_to_eleven_of_the_flags() {
    // 0x0302: LZ4 with ChaCha20 (bits 0..7 untouched), ID 3.
    assert_eq!(id_of(0x0302), 3);
    // Bit 12 and above are not part of the ID.
    assert_eq!(id_of(0x1200), 2);
    assert_eq!(id_of(0xF0FF), 0);
    assert_eq!(id_of(0x0F00), 15);
}
