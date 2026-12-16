//! The shipped table layouts, and lookup of a layout by table name.

use super::schema::{Layouts, Table};
use std::sync::OnceLock;

/// The derived layouts shipped with Pailune.
const DATA: &str = include_str!("../../data/table-layouts.json");

/// The shipped layouts.
pub fn layouts() -> &'static Layouts {
    static LAYOUTS: OnceLock<Layouts> = OnceLock::new();
    LAYOUTS.get_or_init(|| serde_json::from_str(DATA).expect("table-layouts.json is valid"))
}

/// The layout of a table by file name (`iteminfo.staticinfobody`,
/// `iteminfo.pabgb` or `iteminfo`).
pub fn table(name: &str) -> Option<&'static Table> {
    let base = name.rsplit('/').next().unwrap_or(name).to_lowercase();
    let stem = base.split('.').next().unwrap_or(&base);
    layouts().tables.get(stem)
}
