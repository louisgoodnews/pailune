//! The CSS rule, mode and operation types of a patch.

/// One top-level rule: `prelude { body }` with its exact source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Rule {
    pub(super) selector: String,
    pub(super) body: String,
    pub(super) raw: String,
}

/// Mode set by the latest directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Mode {
    Merge,
    Replace,
    Add,
}

/// What a patch file asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Op {
    Rule(Mode, Rule),
    Remove(String),
}
