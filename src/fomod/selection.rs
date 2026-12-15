//! The user's saved FOMOD choices and the prefix that marks them in a variant.

use serde::{Deserialize, Serialize};

/// Prefix marking a FOMOD selection in the mod's variant field.
pub const PREFIX: &str = "fomod:";

/// The user's choices: `(step, group, plugin)` names, and their indices.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {
    pub picks: Vec<(String, String, String)>,
    /// Indices of `picks`, so plugins sharing a name stay apart. Empty in
    /// selections stored by older versions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub at: Vec<(usize, usize, usize)>,
}

impl Selection {
    /// Whether the plugin at `index` with these names is chosen. Stored
    /// indices count only while the names there still match (the installer
    /// may have changed with an update); otherwise names decide.
    pub fn has(&self, index: (usize, usize, usize), names: (&str, &str, &str)) -> bool {
        let same =
            |(s, g, p): &(String, String, String)| (s.as_str(), g.as_str(), p.as_str()) == names;
        match self.at.len() == self.picks.len() && !self.at.is_empty() {
            true => self
                .at
                .iter()
                .zip(&self.picks)
                .any(|(i, n)| *i == index && same(n)),
            false => self.picks.iter().any(same),
        }
    }

    /// The variant-field form: `fomod:<json>`.
    pub fn encode(&self) -> String {
        format!(
            "{PREFIX}{}",
            serde_json::to_string(self).unwrap_or_default()
        )
    }

    /// Reads a variant field; `None` when it holds no FOMOD selection.
    pub fn decode(variant: Option<&str>) -> Option<Self> {
        variant
            .and_then(|v| v.strip_prefix(PREFIX))
            .and_then(|json| serde_json::from_str(json).ok())
    }
}
