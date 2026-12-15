//! Nexus page state: the key, the browsed mod, collections and incoming download requests.

use crate::nexus::collection::Collection;
use crate::nexus::{FileSummary, NexusFile, NexusMod, NexusUser, NxmLink};
use std::collections::BTreeMap;

/// Nexus page state.
#[derive(Debug, Clone, Default)]
pub struct NexusState {
    pub key_draft: String,
    pub mod_id_draft: String,
    pub user: Option<NexusUser>,
    /// Mod page currently shown, with its files.
    pub browsing: Option<(NexusMod, Vec<NexusFile>)>,
    /// Staged mod that the next download from `browsing` replaces.
    pub replace_target: Option<String>,
    /// Staged mod name → newer version available on Nexus.
    pub updates: BTreeMap<String, String>,
    pub handler_registered: bool,
    /// `nxm://` downloads waiting for the user's confirmation.
    pub incoming: Vec<Incoming>,
    /// Collection slug or URL being typed.
    pub collection_draft: String,
    /// A fetched collection under review, with the user's member choices.
    pub preview: Option<Collection>,
    /// Installed collections (from the database).
    pub collections: Vec<Collection>,
}

/// An `nxm://` download request from the browser, not yet confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    pub link: NxmLink,
    /// Names looked up from Nexus; `None` while the lookup runs.
    pub summary: Option<FileSummary>,
}
