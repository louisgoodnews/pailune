//! The draft of one JSON file being edited: the text it started from, the text now, and its view state.

/// An edit in progress: the file text it started from, the text now, and
/// whether the raw JSON is shown instead of the table.
#[derive(Clone, Default)]
pub(super) struct Draft {
    /// The file text the draft last agreed with, used to detect unsaved edits.
    pub(super) base: String,
    /// The text as currently edited.
    pub(super) text: String,
    /// True when the raw JSON is shown instead of the change table.
    pub(super) raw: bool,
    /// The text that was last checked against the game files.
    pub(super) checked_text: String,
    /// The dry-run result for `checked_text`, when the game files are found.
    pub(super) dry_run: Option<crate::patch::dry_run::ModDryRun>,
}
