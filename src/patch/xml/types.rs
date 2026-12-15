//! The operation and outcome types of an XML patch.

use super::edit::Action;
use super::select::Target;

/// One operation of a patch file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Op {
    pub target: Target,
    pub action: Action,
}

/// Outcome of applying a patch or merge file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub text: String,
    pub applied: usize,
    /// Operations whose target matched nothing.
    pub missed: Vec<String>,
}
