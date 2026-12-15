//! Texture bytes for the overlay tests.

/// A 16×8 DXT5 texture with 3 mips whose pixel bytes are all `fill`.
pub(super) fn dds(fill: u8) -> Vec<u8> {
    let mut file = vec![0u8; 128];
    file[0..4].copy_from_slice(b"DDS ");
    file[4..8].copy_from_slice(&124u32.to_le_bytes());
    file[12..16].copy_from_slice(&8u32.to_le_bytes());
    file[16..20].copy_from_slice(&16u32.to_le_bytes());
    file[28..32].copy_from_slice(&3u32.to_le_bytes());
    file[84..88].copy_from_slice(b"DXT5");
    file.extend(vec![fill; 128 + 32 + 16]);
    file
}
