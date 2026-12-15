//! The value and object types of a decoded save body, and the depth limit for nesting.

use crate::error::PailuneError;

/// Deepest nesting of embedded objects accepted.
pub(super) const MAX_DEPTH: usize = 64;

/// A decoded field value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A fixed-size value and its offset in the body (for editing in place).
    Scalar {
        at: usize,
        bytes: Vec<u8>,
    },
    /// Counted items (kinds 1 and 3), raw.
    Items {
        at: usize,
        count_at: usize,
        count: u32,
        element_size: usize,
        data: Vec<u8>,
    },
    Object(Box<Object>),
    List {
        at: usize,
        count_at: usize,
        items: Vec<Object>,
    },
}

/// A decoded object: its type, present fields `(field index, value)`, byte span and size trailer.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub class: u32,
    pub fields: Vec<(usize, Value)>,
    pub span: std::ops::Range<usize>,
    pub payload_start: usize,
    pub size_at: Option<usize>,
}

/// The error for a save body that does not decode, naming what was bad.
pub(super) fn bad(what: &str) -> PailuneError {
    PailuneError::Invalid(format!("save object: {what}"))
}
