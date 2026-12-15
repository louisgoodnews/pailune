//! Checks a download against its MD5 and its expected integrity.

use super::super::api::Client;
use super::DownloadJob;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

/// How a download's content was checked against Nexus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Integrity {
    /// The MD5 is registered for exactly this file.
    Verified,
    /// Nexus does not know the MD5 (yet); size matched.
    Unverified,
}

/// Reads the next chunk of `file` into `buf`, retrying a read that was interrupted.
fn read_chunk(file: &mut fs::File, buf: &mut [u8]) -> io::Result<usize> {
    match file.read(buf) {
        Err(err) if err.kind() == io::ErrorKind::Interrupted => read_chunk(file, buf),
        other => other,
    }
}

/// MD5 of a file as lowercase hex.
fn md5_hex(path: &Path) -> Result<String> {
    use md5::Digest;
    let mut file = fs::File::open(path).at(path)?;
    let mut hasher = md5::Md5::new();
    let mut buf = [0u8; 8 * 1024];
    loop {
        let n = read_chunk(&mut file, &mut buf).at(path)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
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
