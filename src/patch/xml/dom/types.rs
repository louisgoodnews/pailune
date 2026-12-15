//! The DOM types of the XML patch engine: attributes and elements, with the element helpers.

use super::close;

/// An attribute with its positions in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attr {
    pub name: String,
    pub value: String,
    /// From the whitespace before the name to after the closing quote.
    pub span: (usize, usize),
    /// The value between the quotes.
    pub value_span: (usize, usize),
}

/// An element with its positions in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<Attr>,
    /// Start of `<` of the start tag.
    pub start: usize,
    /// End of the start tag (after `>`).
    pub tag_end: usize,
    /// Start of the close tag; `None` for `<a/>`.
    pub close_start: Option<usize>,
    /// End of the whole element (after the close tag).
    pub end: usize,
    pub children: Vec<Element>,
}

impl Element {
    /// The value of an attribute, if present.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.as_str())
    }

    /// The text between the tags (empty for `<a/>`).
    pub fn inner<'t>(&self, text: &'t str) -> &'t str {
        self.close_start
            .map_or("", |close| &text[self.tag_end..close])
    }
}
