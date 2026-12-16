//! The target of an XML patch: the identity target and what it selects.

use super::super::dom::Element;

/// How a patch names its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    XPath(String),
    /// `#value`: an `id`/`Id`/`ID` attribute.
    Id(String),
    /// `.value`: one of the words of a `class` attribute.
    Class(String),
    /// An element with this tag whose identity attribute equals `key`.
    Find {
        tag: String,
        key: String,
    },
}

impl Target {
    /// Reads `at="#id"`, `at=".cls"` or an XPath.
    pub fn parse(at: &str) -> Self {
        match (at.strip_prefix('#'), at.strip_prefix('.')) {
            (Some(id), _) => Target::Id(id.to_string()),
            (_, Some(class)) if !class.starts_with('/') && !class.starts_with('.') => {
                Target::Class(class.to_string())
            }
            _ => Target::XPath(at.to_string()),
        }
    }
}

/// Identity attributes, strongest first (merge and `find`/`key`).
pub const IDENTITY: [&str; 6] = ["Key", "Name", "Id", "key", "name", "id"];

/// The identity attribute of an element: the first of [`IDENTITY`], else
/// any `*_key`/`*_id`/`*_name` attribute.
pub fn identity(element: &Element) -> Option<(&str, &str)> {
    let suffixed = |a: &&super::super::dom::Attr| {
        let lower = a.name.to_lowercase();
        ["_key", "_id", "_name"].iter().any(|s| lower.ends_with(s))
    };
    IDENTITY
        .iter()
        .find_map(|name| element.attrs.iter().find(|a| a.name == *name))
        .or_else(|| element.attrs.iter().find(suffixed))
        .map(|a| (a.name.as_str(), a.value.as_str()))
}
