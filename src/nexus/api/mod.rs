//! Blocking HTTP client for the Nexus Mods v1 API.

mod agent;
mod client;
mod requests;

use agent::APP_NAME;
use agent::APP_VERSION;
use agent::agent;
use agent::encode;
use agent::explain;
pub use client::Client;
pub use client::DEFAULT_API;

#[cfg(test)]
mod tests;
