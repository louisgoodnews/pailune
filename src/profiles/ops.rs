//! Pure transformations on [`ProfileBook`]s and registries.

use super::{LoadOutcome, Profile, ProfileBook, ProfileSlot};
use crate::error::{PailuneError, Result};
use crate::mod_engine::model::{ModEntry, Registry};

/// Captures the registry's current selection and order as a profile.
pub fn capture(name: &str, registry: &Registry, launch_options: &str) -> Profile {
    Profile {
        name: name.trim().to_string(),
        launch_options: launch_options.to_string(),
        slots: registry
            .mods
            .iter()
            .map(|m| ProfileSlot {
                name: m.name.clone(),
                enabled: m.enabled,
            })
            .collect(),
    }
}

/// Finds a profile by name.
pub fn find<'a>(book: &'a ProfileBook, name: &str) -> Result<&'a Profile> {
    book.profiles
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| PailuneError::Invalid(format!("no profile named '{name}'")))
}

/// Reorders and re-flags `registry` according to `profile`.
///
/// Mods in the profile come first in profile order; staged mods the profile
/// does not know are appended disabled. Unknown profile entries are reported.
pub fn apply(profile: &Profile, registry: &Registry) -> (Registry, LoadOutcome) {
    let lookup = |name: &str| registry.mods.iter().find(|m| m.name == name);
    let listed = profile.slots.iter().filter_map(|slot| {
        lookup(&slot.name).map(|m| ModEntry {
            enabled: slot.enabled,
            ..m.clone()
        })
    });
    let unlisted = registry
        .mods
        .iter()
        .filter(|m| profile.slots.iter().all(|s| s.name != m.name))
        .map(|m| ModEntry {
            enabled: false,
            ..m.clone()
        });
    let missing = profile
        .slots
        .iter()
        .filter(|s| lookup(&s.name).is_none())
        .map(|s| s.name.clone())
        .collect();
    (
        Registry {
            mods: listed.chain(unlisted).collect(),
        },
        LoadOutcome { missing },
    )
}

#[cfg(test)]
pub(crate) mod tests;
