//! Converts a standard DDS file to the partial form stored in the archive, and
//! back again.

use super::header::{info, u32_at};
use super::layout::{chunk_count, mip_size, raw_chunk_sizes};
use crate::error::{PailuneError, Result};

/// Encodes a standard DDS file for the archive with raw chunks, stamping
/// the chunk sizes and the format class. Returns the stored bytes and m1..m4.
pub fn encode_raw(data: &[u8], format_class: u32) -> Result<(Vec<u8>, [u32; 4])> {
    let dds = info(data)?;
    let m = raw_chunk_sizes(&dds);
    let mut stored = data.to_vec();
    stored[32..76].fill(0);
    m.iter()
        .enumerate()
        .for_each(|(i, v)| stored[32 + i * 4..36 + i * 4].copy_from_slice(&v.to_le_bytes()));
    stored[124..128].copy_from_slice(&format_class.to_le_bytes());
    Ok((stored, m))
}

/// Decodes a stored partial DDS back to a standard DDS file.
pub fn decode(stored: &[u8], orig_size: usize) -> Result<Vec<u8>> {
    let dds = info(stored)?;
    let m: Vec<usize> = (0..4)
        .map(|i| u32_at(stored, 32 + i * 4).map(|v| v as usize))
        .collect::<Result<_>>()?;
    let mut out = stored[..dds.header_len].to_vec();
    out[32..76].fill(0);
    let mut cursor = dds.header_len;
    (0..chunk_count(&dds)).try_for_each(|i| {
        let raw = mip_size(&dds, i as u32);
        let chunk = stored
            .get(cursor..cursor + m[i])
            .ok_or_else(|| PailuneError::Archive("DDS chunk truncated".into()))?;
        match m[i] < raw {
            true => out.extend(
                lz4_flex::block::decompress(chunk, raw)
                    .map_err(|e| PailuneError::Archive(format!("DDS LZ4: {e}")))?,
            ),
            false => out.extend(&chunk[..raw]),
        }
        cursor += m[i];
        Ok::<(), PailuneError>(())
    })?;
    out.extend(&stored[cursor.min(stored.len())..]);
    match out.len() == orig_size {
        true => Ok(out),
        false => Err(PailuneError::Archive(format!(
            "DDS decoded to {} bytes, expected {orig_size}",
            out.len()
        ))),
    }
}
