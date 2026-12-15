//! Test helpers for the Nexus API client.

use super::{Client, DEFAULT_API};

impl Client {
    /// Creates a client for `domain` (e.g. `crimsondesert`) on the public API.
    pub(crate) fn new(key: &str, domain: &str) -> Self {
        Self::with_api(key, domain, DEFAULT_API)
    }
}
