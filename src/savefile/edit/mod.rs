//! Changing values of a save in place (B-07 step 3). Only fixed-size values
//! change, so nothing in the body moves: offsets and the table of contents
//! stay valid. Every change checks the bytes it replaces; the new file is
//! decoded again and compared before anyone writes it.

mod apply;
mod list;
mod list_edits;
mod parse;

pub use apply::apply;
#[cfg(test)]
pub use list::add_list_item;
#[cfg(test)]
pub use list::delete_list_item;
pub use list::delete_list_item_edits;
#[cfg(test)]
pub use list::duplicate_list_item;
use list::find_list_in_object;
pub use list_edits::add_list_item_edits;
pub use list_edits::duplicate_list_item_edits;
use parse::invalid;
use parse::nonce;
pub use parse::parse_value;

#[cfg(test)]
use super::{body, decode, encode};

/// One change: the value at `at` in the body becomes `new`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveEdit {
    pub at: usize,
    /// What must be there now (from the viewer).
    pub old: Vec<u8>,
    pub new: Vec<u8>,
    /// For messages: `field = value`.
    pub label: String,
}

#[cfg(test)]
pub(crate) mod tests;
