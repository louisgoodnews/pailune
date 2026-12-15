//! Mod requirements: the mods a mod's `modinfo.json` says it needs, and the
//! ones missing from the mod list. A missing requirement is only a warning;
//! it never blocks deploy or apply.

use super::conflicts::ConflictReport;
use super::model::Registry;
use std::fs;
use std::path::Path;

/// Metadata file of a mod, at the mod root.
const MODINFO_FILE: &str = "modinfo.json";

/// Key of the requirements array inside `modinfo.json`.
const REQUIREMENTS_KEY: &str = "requirements";

/// The requirement names a mod declares in its `modinfo.json`, trimmed and
/// without blank or non-string entries. Empty when the file is absent (the
/// normal case for most mods), unreadable, not JSON, or has no array; a file
/// that is not JSON is logged, since the author meant to declare something.
pub fn declared(mod_root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(mod_root.join(MODINFO_FILE)) else {
        return Vec::new();
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(err) => {
            tracing::warn!(path = %mod_root.display(), %err, "modinfo.json is not valid JSON");
            return Vec::new();
        }
    };
    value
        .get(REQUIREMENTS_KEY)
        .and_then(|list| list.as_array())
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

/// The requirements that no mod in `registry` provides. A requirement is
/// provided by a mod of the same name, ignoring case; whether that mod is
/// enabled is not checked.
pub fn missing(requirements: &[String], registry: &Registry) -> Vec<String> {
    requirements
        .iter()
        .filter(|wanted| {
            !registry
                .mods
                .iter()
                .any(|m| m.name.eq_ignore_ascii_case(wanted))
        })
        .cloned()
        .collect()
}

/// Records in `report` the missing requirements of every mod that declares
/// any, reading each staged mod's `modinfo.json`. Runs in the conflict
/// analysis job, so the mod list shows the warnings without touching deploy.
pub fn add_missing(report: &mut ConflictReport, staging: &Path, registry: &Registry) {
    for entry in &registry.mods {
        let absent = missing(&declared(&staging.join(&entry.name)), registry);
        if absent.is_empty() {
            continue;
        }
        tracing::warn!(mod_name = %entry.name, missing = ?absent, "mod requirements are missing");
        report.entry(entry.name.clone()).or_default().missing = absent;
    }
}
