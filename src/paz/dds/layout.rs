//! Sizes of a DDS texture's mips and of the leading mip chunks stored in the
//! archive.

use super::header::DdsInfo;

/// Raw size in bytes of mip level `level`.
pub fn mip_size(dds: &DdsInfo, level: u32) -> usize {
    let w = (dds.width >> level).max(1) as usize;
    let h = (dds.height >> level).max(1) as usize;
    match (dds.block_bytes, dds.bits_per_pixel) {
        (Some(block), _) => w.div_ceil(4).max(1) * h.div_ceil(4).max(1) * block,
        (None, Some(bpp)) => (w * bpp).div_ceil(8) * h,
        (None, None) => 0,
    }
}

/// Number of leading mips stored as separate chunks.
pub(super) fn chunk_count(dds: &DdsInfo) -> usize {
    dds.mips.min(4) as usize
}

/// Chunk sizes `m1..m4` for a texture whose chunks are all stored raw.
pub fn raw_chunk_sizes(dds: &DdsInfo) -> [u32; 4] {
    let raw = |i: usize| mip_size(dds, i as u32) as u32;
    match dds.mips {
        // Vanilla quirk for single-mip textures: (stored, raw, 0, 0).
        1 => [raw(0), raw(0), 0, 0],
        _ => std::array::from_fn(|i| if i < chunk_count(dds) { raw(i) } else { 0 }),
    }
}
