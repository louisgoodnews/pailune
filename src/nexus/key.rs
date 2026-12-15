//! Storing the Nexus API key in a file only the user can read (`0600` on Unix).

use crate::error::{IoContext, Result};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// Reads the stored API key, if any.
pub fn load(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
}

/// Writes the API key readable only by the current user; empty removes it.
pub fn save(path: &Path, key: &str) -> Result<()> {
    match key.trim() {
        "" => fs::remove_file(path)
            .or_else(|e| match e.kind() {
                std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(e),
            })
            .at(path),
        // Written to a private temp file and renamed, so the key is never
        // readable by others — even if an older key file had looser mode.
        key => {
            let tmp = path.with_extension("tmp");
            let _ = fs::remove_file(&tmp);
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            crate::platform::make_private(&mut options);
            options
                .open(&tmp)
                .and_then(|mut file| file.write_all(key.as_bytes()))
                .and_then(|()| fs::rename(&tmp, path))
                .at(path)
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
