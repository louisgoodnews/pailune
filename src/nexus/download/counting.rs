//! A reader that counts the bytes read through it.

use super::Progress;
use crate::error::Result;
use std::io::{self, Read};

/// A reader that reports how many bytes passed through it.
pub(super) struct Counting<'a, R> {
    pub(super) inner: R,
    pub(super) done: u64,
    pub(super) reported: u64,
    pub(super) total: Option<u64>,
    pub(super) progress: Progress<'a>,
}

impl<R: Read> Read for Counting<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.done += n as u64;
        // Throttle UI updates to roughly every 256 KiB.
        if self.done - self.reported >= 256 * 1024 || n == 0 {
            self.reported = self.done;
            (self.progress)(self.done, self.total);
        }
        Ok(n)
    }
}
