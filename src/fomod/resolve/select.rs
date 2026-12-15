//! Default and saved selections for the groups of a FOMOD installer.

use super::super::{Config, GroupKind, Plugin, PluginKind, Selection};
use super::Flags;
use super::holds;
use super::walk;

/// A plugin's type under the current flags.
pub fn kind_of(plugin: &Plugin, flags: &Flags) -> PluginKind {
    plugin
        .kind_rules
        .iter()
        .find(|(when, _)| holds(when, flags))
        .map_or(plugin.kind, |(_, kind)| *kind)
}

/// Default picks of one group: required ones, then recommended, then the
/// first usable plugin where the group needs one.
pub(super) fn defaults(kind: GroupKind, plugins: &[Plugin], flags: &Flags) -> Vec<usize> {
    let of = |k: PluginKind| -> Vec<usize> {
        (0..plugins.len())
            .filter(|i| kind_of(&plugins[*i], flags) == k)
            .collect()
    };
    let usable = (0..plugins.len()).find(|i| kind_of(&plugins[*i], flags) != PluginKind::NotUsable);
    let (required, recommended) = (of(PluginKind::Required), of(PluginKind::Recommended));
    let chosen: Vec<usize> = match kind {
        GroupKind::All => (0..plugins.len()).collect(),
        GroupKind::ExactlyOne => required
            .first()
            .or(recommended.first())
            .copied()
            .or(usable)
            .into_iter()
            .collect(),
        GroupKind::AtMostOne => required
            .first()
            .or(recommended.first())
            .copied()
            .into_iter()
            .collect(),
        GroupKind::AtLeastOne => match [required.clone(), recommended.clone()].concat() {
            picks if picks.is_empty() => usable.into_iter().collect(),
            picks => picks,
        },
        GroupKind::Any => [required, recommended].concat(),
    };
    chosen
}

/// The choices an untouched installer makes (used until the user picks).
pub fn default_selection(config: &Config) -> Selection {
    selection_of(config, &walk(config, None).picks)
}

/// The names of the given picks, as a storable selection.
pub fn selection_of(config: &Config, picks: &[(usize, usize, usize)]) -> Selection {
    Selection {
        picks: picks
            .iter()
            .map(|(s, g, p)| {
                let step = &config.steps[*s];
                let group = &step.groups[*g];
                (
                    step.name.clone(),
                    group.name.clone(),
                    group.plugins[*p].name.clone(),
                )
            })
            .collect(),
        at: picks.to_vec(),
    }
}
