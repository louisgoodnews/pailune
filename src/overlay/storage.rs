//! How packed files are stored in Pailune's archive group.

/// The flags a packed file is stored with. Compression type 1 ("partial")
/// is written for textures only; other files using it in the game (`.pac`
/// meshes) are stored plain, as the game itself stores some meshes
/// (`docs/paz-format.md` §7.4). Table indexes are stored uncompressed, as
/// DMM does. Encryption is kept.
pub fn storage_flags(vpath: &str, inherited: u16) -> u16 {
    let header = [".staticinfoheader", ".pabgh", ".paseqc"]
        .iter()
        .any(|ext| vpath.ends_with(ext));
    match (vpath.ends_with(".dds"), header, inherited & 0x0F) {
        (false, _, 1) | (_, true, _) => inherited & !0x0F,
        _ => inherited,
    }
}

#[cfg(test)]
pub(crate) mod tests;
