//! Profiles page state: the profile book and the drafts being typed.

use crate::profiles::ProfileBook;
use std::collections::BTreeMap;

/// Profile page state.
#[derive(Debug, Clone, Default)]
pub struct ProfilesState {
    pub book: ProfileBook,
    pub name_draft: String,
    /// Profile name → launch options being edited.
    pub option_drafts: BTreeMap<String, String>,
}
