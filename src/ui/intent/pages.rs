//! Intents of the Profiles, Nexus and first-run setup pages.

/// Profile page intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileAction {
    /// Save the current selection under this name (new or overwrite).
    Save(String),
    Load(String),
    Delete(String),
    /// Store the edited launch options of this profile.
    SaveOptions(String),
    /// Write a profile to a JSON file chosen by the user.
    Export(String),
    /// Read a profile from a JSON file.
    Import,
}

/// Nexus page intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NexusAction {
    SaveKey,
    Validate,
    Fetch,
    Download(u64),
    CheckUpdates,
    OpenPage,
    RegisterHandler,
    /// Start the confirmed incoming download at this index.
    AcceptIncoming(usize),
    /// Drop the incoming download at this index.
    RejectIncoming(usize),
    /// Look up the collection in the draft field.
    FetchCollection,
    /// Flip whether an optional member of the previewed collection is installed.
    ToggleMember(usize),
    /// Install (or update to) the previewed collection.
    InstallCollection,
    ClosePreview,
    /// Fetch the newest revision of an installed collection for review.
    UpdateCollection(String),
    /// Enable or disable every installed member.
    CollectionEnabled(String, bool),
    UninstallCollection(String),
    /// Open a member's file page on Nexus (free accounts download there).
    OpenMemberPage(u64, u64),
}

/// First-run setup dialog intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupAction {
    /// Search Steam's libraries again.
    Detect,
    /// Save the chosen folder and close the dialog if it is valid.
    Confirm,
    /// Close the dialog without a valid game folder.
    Later,
}
