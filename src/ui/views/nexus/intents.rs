//! Turns the buttons a Nexus section clicked into Nexus actions.

use crate::ui::{Action, NexusAction};

/// Keeps the clicked buttons' actions, wrapped as Nexus intents.
pub(super) fn pick(pairs: impl IntoIterator<Item = (bool, NexusAction)>) -> Vec<Action> {
    pairs
        .into_iter()
        .filter(|(c, _)| *c)
        .map(|(_, a)| Action::Nexus(a))
        .collect()
}
