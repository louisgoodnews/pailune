//! The Nexus client: its type, its debug output and its constructors and request helpers.

use super::super::{FileList, NexusMod, NexusUser};
use super::APP_NAME;
use super::APP_VERSION;
use super::agent;
use super::explain;
use crate::error::{PailuneError, Result};
use serde::de::DeserializeOwned;
use std::time::Duration;

/// The public Nexus Mods API.
pub const DEFAULT_API: &str = "https://api.nexusmods.com";
/// GraphQL query for a collection revision and its mod files.
pub(super) const COLLECTION_QUERY: &str = "query Rev($slug: String!, $domain: String, $revision: Int) { \
    collectionRevision(slug: $slug, domainName: $domain, revision: $revision) { revisionNumber \
    collection { name slug } modFiles { fileId optional file { modId name version sizeInBytes \
    mod { name } } } } }";

/// Credentials and connection settings. Holds no mutable state.
#[derive(Clone)]
pub struct Client {
    /// API calls: small responses, bounded overall.
    pub(super) agent: ureq::Agent,
    /// Archive downloads: no overall limit (large files take minutes), but a
    /// stalled connection still fails.
    pub(super) downloads: ureq::Agent,
    pub(super) key: String,
    pub(super) domain: String,
    /// API root, e.g. `https://api.nexusmods.com` (overridable for tests).
    pub(super) api: String,
}

/// Never prints the API key.
impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("domain", &self.domain)
            .field("key", &"<redacted>")
            .finish()
    }
}

impl Client {
    /// Creates a client for `domain` (e.g. `crimsondesert`) on the public API.
    #[cfg(test)]
    pub fn new(key: &str, domain: &str) -> Self {
        Self::with_api(key, domain, DEFAULT_API)
    }

    /// A client for a different API root (`[nexus] api_url`, tests).
    pub fn with_api(key: &str, domain: &str, api: &str) -> Self {
        Self {
            agent: agent(Some(Duration::from_secs(30)), None),
            downloads: agent(None, Some(Duration::from_secs(60))),
            key: key.trim().to_string(),
            domain: domain.trim().to_lowercase(),
            api: api.trim_end_matches('/').to_string(),
        }
    }

    /// Performs an authenticated GET and decodes the JSON body.
    pub(super) fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        super::super::limits::allow().map_err(PailuneError::Invalid)?;
        let mut response = self
            .agent
            .get(format!("{}/v1{path}", self.api))
            .header("apikey", &self.key)
            .header("Application-Name", APP_NAME)
            .header("Application-Version", APP_VERSION)
            .call()
            .map_err(explain)?;
        super::super::limits::record(response.headers());
        response.body_mut().read_json().map_err(explain)
    }

    /// Checks the API key and returns the account.
    pub fn validate(&self) -> Result<NexusUser> {
        self.get_json("/users/validate.json")
    }

    /// Fetches a mod page.
    pub fn mod_info(&self, mod_id: u64) -> Result<NexusMod> {
        self.get_json(&format!("/games/{}/mods/{mod_id}.json", self.domain))
    }

    /// Lists a mod's files.
    pub fn files(&self, mod_id: u64) -> Result<FileList> {
        self.get_json(&format!("/games/{}/mods/{mod_id}/files.json", self.domain))
    }
}
