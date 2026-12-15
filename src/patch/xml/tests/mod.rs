//! Tests for the XML patch engine: parsing, the JSON and XML ops, merges and refusals.

mod fixtures;
mod ops;
mod refuse;

use fixtures::NESTED;
use fixtures::TEXTURES;

use super::*;
