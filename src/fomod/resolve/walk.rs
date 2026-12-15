//! Walks an installer's files with a selection, keeping the picks, flags and visible steps.

use super::super::{Config, GroupKind, PluginKind, Selection};
use super::Flags;
use super::defaults;
use super::holds;
use super::kind_of;

/// Result of walking the installer with a selection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Walk {
    /// `(step, group, plugin)` indices that count.
    pub picks: Vec<(usize, usize, usize)>,
    /// Flags after the last step.
    pub flags: Flags,
    /// Indices of the steps shown to the user.
    pub visible: Vec<usize>,
}

/// The plugins that count, step by step. Groups the selection says nothing
/// about get defaults; required plugins are always in, unusable ones never.
pub fn walk(config: &Config, selection: Option<&Selection>) -> Walk {
    let mut flags = Flags::new();
    let mut out = Vec::new();
    let mut visible = Vec::new();
    for (si, step) in config.steps.iter().enumerate() {
        if !step.visible.as_ref().is_none_or(|c| holds(c, &flags)) {
            continue;
        }
        visible.push(si);
        for (gi, group) in step.groups.iter().enumerate() {
            let chosen_by_user: Vec<usize> = (0..group.plugins.len())
                .filter(|pi| {
                    let names = (&*step.name, &*group.name, &*group.plugins[*pi].name);
                    selection.is_some_and(|s| s.has((si, gi, *pi), names))
                })
                .collect();
            let mut chosen = match (selection, chosen_by_user.is_empty(), group.kind) {
                (Some(_), false, _) | (Some(_), true, GroupKind::AtMostOne | GroupKind::Any) => {
                    chosen_by_user
                }
                _ => defaults(group.kind, &group.plugins, &flags),
            };
            let required: Vec<usize> = (0..group.plugins.len())
                .filter(|pi| kind_of(&group.plugins[*pi], &flags) == PluginKind::Required)
                .filter(|pi| !chosen.contains(pi))
                .collect();
            chosen.extend(required);
            chosen.retain(|pi| kind_of(&group.plugins[*pi], &flags) != PluginKind::NotUsable);
            chosen.sort_unstable();
            for pi in chosen {
                group.plugins[pi].flags.iter().for_each(|(k, v)| {
                    flags.insert(k.clone(), v.clone());
                });
                out.push((si, gi, pi));
            }
        }
    }
    Walk {
        picks: out,
        flags,
        visible,
    }
}
