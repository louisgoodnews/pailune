//! Condition checks: the flags an installer sets, and whether a condition holds.

use super::super::Condition;
use std::collections::HashMap;

/// Condition flags set so far.
pub type Flags = HashMap<String, String>;

/// Whether `condition` holds. Game-file and version conditions count as met:
/// Pailune cannot know other managers' plugin states.
pub fn holds(condition: &Condition, flags: &Flags) -> bool {
    match condition {
        Condition::All(items) => items.iter().all(|c| holds(c, flags)),
        Condition::Any(items) => items.is_empty() || items.iter().any(|c| holds(c, flags)),
        Condition::Flag(name, value) => {
            flags.get(name).map(String::as_str).unwrap_or_default() == value
        }
        Condition::File(..) | Condition::Always => true,
    }
}
