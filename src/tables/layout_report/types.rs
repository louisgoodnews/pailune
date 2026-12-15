//! The types of the layout report: a verdict per layout, and the report.

/// Whether one shipped layout still matches an installed table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The layout decodes every record of the installed table exactly.
    Matches,
    /// The table was read, but the layout does not decode it; the reason is given.
    Mismatch(String),
    /// The table could not be read from the installed game; the reason is given.
    Unreadable(String),
}

impl Verdict {
    /// The word the report shows for this verdict.
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Verdict::Matches => "matches",
            Verdict::Mismatch(_) => "mismatch",
            Verdict::Unreadable(_) => "unreadable",
        }
    }

    /// Why the verdict is not a match, or `None` when the layout matches.
    pub(crate) fn reason(&self) -> Option<&str> {
        match self {
            Verdict::Matches => None,
            Verdict::Mismatch(why) | Verdict::Unreadable(why) => Some(why),
        }
    }
}

/// One shipped layout and its verdict against the installed game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LayoutEntry {
    /// The table's name without extension, as in `data/table-layouts.json`.
    pub(crate) table: String,
    /// The class name the layout was derived from.
    pub(crate) class: String,
    pub(crate) verdict: Verdict,
}

/// Every shipped layout checked against one game installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LayoutReport {
    /// The game version the layouts were derived from.
    pub(crate) game_version: String,
    /// One entry per shipped layout, in name order.
    pub(crate) entries: Vec<LayoutEntry>,
}
