//! Reads a DDS header: the fields the codec needs and the pixel layout of the
//! texture's format.

use crate::error::{PailuneError, Result};

/// Size of the classic DDS header including the `DDS ` magic.
pub(super) const HEADER: usize = 128;
/// With the DX10 extension.
const HEADER_DX10: usize = 148;

/// What the codec needs from a DDS header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DdsInfo {
    pub header_len: usize,
    pub width: u32,
    pub height: u32,
    pub mips: u32,
    /// Bytes per 4×4 block for block-compressed formats.
    pub block_bytes: Option<usize>,
    /// Bits per pixel for uncompressed formats.
    pub bits_per_pixel: Option<usize>,
    /// FourCC for legacy formats (`DXT1`…), 0 if none.
    pub four_cc: u32,
}

/// Little-endian u32 at `off` of a DDS header.
pub(super) fn u32_at(data: &[u8], off: usize) -> Result<u32> {
    data.get(off..off + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or_else(|| PailuneError::Archive("DDS header truncated".into()))
}

/// A FourCC code as the u32 stored in DDS headers.
pub(super) const fn fourcc(code: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*code)
}

/// Block size (bytes per 4×4 block) or bits per pixel of a DXGI format.
fn dxgi_layout(format: u32) -> Option<(Option<usize>, Option<usize>)> {
    match format {
        70..=72 | 79..=81 => Some((Some(8), None)),
        73..=78 | 82..=84 | 94..=99 => Some((Some(16), None)),
        2 => Some((None, Some(128))),
        10 | 11 => Some((None, Some(64))),
        24 | 26 | 27..=29 | 87..=88 | 90..=91 => Some((None, Some(32))),
        49 | 54 => Some((None, Some(16))),
        61 | 65 => Some((None, Some(8))),
        _ => None,
    }
}

/// Refuses a DX10 texture array: only single textures are supported.
fn reject_arrays(data: &[u8]) -> Result<()> {
    if u32_at(data, 140)? > 1 {
        return Err(PailuneError::Archive(
            "texture arrays are not supported".into(),
        ));
    }
    Ok(())
}

/// Parses the parts of a DDS header the codec needs.
pub fn info(data: &[u8]) -> Result<DdsInfo> {
    if data.get(0..4) != Some(b"DDS ") {
        return Err(PailuneError::Archive("not a DDS file".into()));
    }
    let (height, width, mips) = (
        u32_at(data, 12)?,
        u32_at(data, 16)?,
        u32_at(data, 28)?.max(1),
    );
    let four_cc = u32_at(data, 84)?;
    let caps2 = u32_at(data, 112)?;
    if caps2 & 0x200 != 0 {
        return Err(PailuneError::Archive("cube maps are not supported".into()));
    }
    let (header_len, layout) = match four_cc {
        c if c == fourcc(b"DX10") => {
            reject_arrays(data)?;
            (HEADER_DX10, dxgi_layout(u32_at(data, 128)?))
        }
        c if c == fourcc(b"DXT1")
            || c == fourcc(b"ATI1")
            || c == fourcc(b"BC4U")
            || c == fourcc(b"BC4S") =>
        {
            (HEADER, Some((Some(8), None)))
        }
        c if [
            b"DXT2", b"DXT3", b"DXT4", b"DXT5", b"ATI2", b"BC5U", b"BC5S",
        ]
        .iter()
        .any(|f| c == fourcc(f)) =>
        {
            (HEADER, Some((Some(16), None)))
        }
        0 => (HEADER, Some((None, Some(u32_at(data, 88)? as usize)))),
        _ => (HEADER, None),
    };
    let (block_bytes, bits_per_pixel) =
        layout.ok_or_else(|| PailuneError::Archive("unsupported DDS pixel format".into()))?;
    Ok(DdsInfo {
        header_len,
        width,
        height,
        mips,
        block_bytes,
        bits_per_pixel,
        four_cc,
    })
}
