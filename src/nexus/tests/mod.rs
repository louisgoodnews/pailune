//! Test helpers and tests for the `nexus` module.

//! Nexus flows against a local mock of the API: download, install,
//! update check and rate-limit tracking — no real network.

mod downloads;
mod mock;
