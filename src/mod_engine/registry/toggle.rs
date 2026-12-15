//! Enables, disables and changes the variant of registered mods.

use super::super::model::{ModEntry, Registry};
use super::map_named;

/// Sets the enabled flag of one mod.
pub fn with_enabled(registry: &Registry, name: &str, enabled: bool) -> Registry {
    map_named(registry, name, |m| ModEntry {
        enabled,
        ..m.clone()
    })
}

/// Enables or disables every mod.
pub fn with_all(registry: &Registry, enabled: bool) -> Registry {
    Registry {
        mods: registry
            .mods
            .iter()
            .map(|m| ModEntry {
                enabled,
                ..m.clone()
            })
            .collect(),
    }
}

/// Chooses the option folder of a multi-variant mod.
pub fn with_variant(registry: &Registry, name: &str, variant: Option<String>) -> Registry {
    map_named(registry, name, |m| ModEntry {
        variant: variant.clone(),
        ..m.clone()
    })
}

/// The registry without the mod called `name`.
pub fn without(registry: &Registry, name: &str) -> Registry {
    Registry {
        mods: registry
            .mods
            .iter()
            .filter(|m| m.name != name)
            .cloned()
            .collect(),
    }
}
