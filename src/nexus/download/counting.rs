//! Copies a download while reporting how many bytes have passed through.

use super::Progress;
use std::io::{self, Read, Write};

/// Progress is reported at most once per this many bytes, and once more at end of input.
const REPORT_EVERY: u64 = 256 * 1024;

/// Copies `reader` into `writer` and reports progress through `progress`.
///
/// `start` counts the bytes already on disk, and `total` is the full size when it is known.
/// Returns the number of bytes copied by this call.
pub(super) fn copy_counted<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    start: u64,
    total: Option<u64>,
    progress: Progress,
) -> io::Result<u64> {
    let mut buf = [0u8; 8 * 1024];
    let (mut done, mut reported) = (start, start);
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        };
        writer.write_all(&buf[..n])?;
        done += n as u64;
        if done - reported >= REPORT_EVERY || n == 0 {
            reported = done;
            progress(done, total);
        }
        if n == 0 {
            return Ok(done - start);
        }
    }
}
