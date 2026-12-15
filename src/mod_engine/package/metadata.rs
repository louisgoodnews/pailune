//! The metadata and result of a packaged mod, and how its version is bumped.

use std::path::PathBuf;

/// Metadata for packaging a mod.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PackageMetadata {
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub bump_version: bool,
}

/// Result summary of packaging a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageResult {
    pub archive_path: PathBuf,
    pub file_count: usize,
    pub total_bytes: u64,
}

/// Helper to bump a numeric or semantic version string (e.g. "1.0" -> "1.1", "1.0.2" -> "1.0.3").
pub fn bump_version_string(version: &str) -> String {
    let trimmed = version.trim();
    if trimmed.is_empty() {
        return "1.0".to_string();
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if let Some(num) = parts.last().and_then(|l| l.parse::<u64>().ok()) {
        let mut bumped = parts[..parts.len() - 1].to_vec();
        let next = (num + 1).to_string();
        bumped.push(&next);
        return bumped.join(".");
    }
    format!("{trimmed}.1")
}
