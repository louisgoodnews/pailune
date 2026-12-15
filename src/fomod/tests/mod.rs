//! Tests for the FOMOD installer: parsing, resolving and the failure cases.

mod errors;
mod fixtures;
mod resolve;

pub use fixtures::XML;
use fixtures::dests;
pub use fixtures::write_mod;

use super::*;
