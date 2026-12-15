//! Moves mods within the load order, and maps names onto it.

use super::super::model::{ModEntry, MoveTo, Registry};

/// Maps the entry called `name` through `f`, leaving the others untouched.
pub(super) fn map_named(
    registry: &Registry,
    name: &str,
    f: impl Fn(&ModEntry) -> ModEntry,
) -> Registry {
    Registry {
        mods: registry
            .mods
            .iter()
            .map(|m| if m.name == name { f(m) } else { m.clone() })
            .collect(),
    }
}

/// Moves one mod within the load order.
pub fn moved(registry: &Registry, name: &str, to: MoveTo) -> Registry {
    let Some(from) = registry.mods.iter().position(|m| m.name == name) else {
        return registry.clone();
    };
    let last = registry.mods.len() - 1;
    let target = match to {
        MoveTo::Top => 0,
        MoveTo::Up => from.saturating_sub(1),
        MoveTo::Down => (from + 1).min(last),
        MoveTo::Bottom => last,
        // 1-based, as shown in the list; out-of-range numbers clamp to the ends.
        MoveTo::Position(number) => number.saturating_sub(1).min(last),
    };
    let mut mods = registry.mods.clone();
    let entry = mods.remove(from);
    mods.insert(target, entry);
    Registry { mods }
}

/// Places the named mods (as far as staged) together in the given order,
/// starting where the first of them was, and enables them. Used for the
/// curator's load order of a collection.
pub fn arranged(registry: &Registry, names: &[String]) -> Registry {
    let listed = |m: &&ModEntry| names.contains(&m.name);
    let start = registry
        .mods
        .iter()
        .position(|m| names.contains(&m.name))
        .unwrap_or(registry.mods.len());
    let group = names
        .iter()
        .filter_map(|n| registry.mods.iter().find(|m| &m.name == n))
        .map(|m| ModEntry {
            enabled: true,
            ..m.clone()
        });
    let rest: Vec<ModEntry> = registry
        .mods
        .iter()
        .filter(|m| !listed(m))
        .cloned()
        .collect();
    let before = registry.mods[..start]
        .iter()
        .filter(|m| !names.contains(&m.name))
        .count();
    let mods = rest[..before]
        .iter()
        .cloned()
        .chain(group)
        .chain(rest[before..].iter().cloned())
        .collect();
    Registry { mods }
}
