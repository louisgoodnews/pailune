//! Checks a download against its MD5 and its expected integrity.

use super::super::api::Client;
use super::DownloadJob;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::io::{self};
use std::path::Path;

/// How a download's content was checked against Nexus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Integrity {
    /// The MD5 is registered for exactly this file.
    Verified,
    /// Nexus does not know the MD5 (yet); size matched.
    Unverified,
}

/// Feeds written bytes into an MD5 hasher.
struct Md5Writer(md5::Md5);

impl io::Write for Md5Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        md5::Digest::update(&mut self.0, buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// MD5 of a file as lowercase hex.
fn md5_hex(path: &Path) -> Result<String> {
    use md5::Digest;
    let mut writer = Md5Writer(md5::Md5::new());
    io::copy(&mut fs::File::open(path).at(path)?, &mut writer).at(path)?;
    Ok(writer
        .0
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Asks Nexus which file has this content; a hit for another file fails.
pub(super) fn verify(client: &Client, archive: &Path, job: &DownloadJob) -> Result<Integrity> {
    let hits = client.md5_search(&md5_hex(archive)?)?;
    match (hits.is_empty(), hits.contains(&(job.mod_id, job.file_id))) {
        (true, _) => Ok(Integrity::Unverified),
        (false, true) => Ok(Integrity::Verified),
        (false, false) => Err(PailuneError::Invalid(format!(
            "downloaded content belongs to a different Nexus file than {}/{}",
            job.mod_id, job.file_id
        ))),
    }
}
