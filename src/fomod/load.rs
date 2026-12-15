//! Finds, loads and decodes a FOMOD installer from the mod's folder.

use super::Config;
use super::parse::parse;
use crate::error::IoContext;
use crate::error::Result;
use std::path::{Path, PathBuf};

/// `fomod/ModuleConfig.xml` in any letter case.
pub fn config_path(mod_root: &Path) -> Option<PathBuf> {
    let find = |dir: &Path, name: &str| {
        std::fs::read_dir(dir)
            .ok()?
            .filter_map(|e| e.ok())
            .find_map(|e| {
                (e.file_name().to_string_lossy().eq_ignore_ascii_case(name)).then(|| e.path())
            })
    };
    find(mod_root, "fomod").and_then(|dir| find(&dir, "moduleconfig.xml"))
}

/// Loads the installer of a mod, if it has one.
pub fn load(mod_root: &Path) -> Result<Option<Config>> {
    let Some(path) = config_path(mod_root) else {
        return Ok(None);
    };
    let bytes = std::fs::read(&path).at(&path)?;
    parse(&decode_text(&bytes)).map(Some)
}

/// XML text from UTF-8 or UTF-16 (with byte-order mark) bytes.
pub fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |data: &[u8], le: bool| {
        let units: Vec<u16> = data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| match le {
                true => u16::from_le_bytes([c[0], c[1]]),
                false => u16::from_be_bytes([c[0], c[1]]),
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, true),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, false),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}
