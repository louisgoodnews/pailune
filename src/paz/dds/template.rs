//! The `0.pathc` template record of a texture, and the format class stamped
//! into it for brand-new textures.

use super::TEMPLATE_SIZE;
use super::header::{DdsInfo, fourcc};

/// The `0.pathc` template record for a stored header: padded to 148 bytes,
/// `reserved1` zeroed, format class kept.
pub fn template(stored_header: &[u8]) -> [u8; TEMPLATE_SIZE] {
    let mut record = [0u8; TEMPLATE_SIZE];
    let n = stored_header.len().min(TEMPLATE_SIZE);
    record[..n].copy_from_slice(&stored_header[..n]);
    record[32..76].fill(0);
    record
}

/// Format class for brand-new textures (observed classes per format).
pub fn default_class(dds: &DdsInfo) -> u32 {
    match (dds.four_cc, dds.block_bytes) {
        (c, _) if c == fourcc(b"DXT1") => 12,
        (c, _) if c == fourcc(b"DXT3") || c == fourcc(b"DXT5") => 15,
        (c, _)
            if [b"ATI1", b"ATI2", b"BC4U", b"BC5U"]
                .iter()
                .any(|f| c == fourcc(f)) =>
        {
            4
        }
        _ => 15,
    }
}
