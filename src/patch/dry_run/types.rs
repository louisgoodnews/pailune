//! The verification result types: a status per change, rebase suggestions and per-patch and per-mod results.

/// Status of an individual change or intent during dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DryRunStatus {
    /// Change verified against the game file cleanly.
    Verified,
    /// Change failed verification (with reason).
    Failed(String),
    /// Game file could not be found or verified.
    Skipped(String),
}

/// Suggestion to update a format-2 change's relative offset when original bytes moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseSuggestion {
    pub entry_name: String,
    pub old_offset: u64,
    pub new_offset: u64,
}

/// Verification results for a single game file patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchDryRun {
    pub file_name: String,
    pub file_found: bool,
    pub changes: Vec<DryRunStatus>,
    pub intents: Vec<DryRunStatus>,
    pub rebases: std::collections::HashMap<usize, RebaseSuggestion>,
}

/// Verification results for an entire JSON mod.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModDryRun {
    pub patches: Vec<PatchDryRun>,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
}
