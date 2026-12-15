//! Importing mods (folders, `.zip` archives, loose files) into staging.

mod copy;
mod import;
mod source;

use copy::copy_file;
use copy::copy_tree;
use copy::hoist_wrapper_dirs;
pub use import::import;
pub use import::import_as;
pub use import::unique_suffix;
use source::SourceKind;
use source::mod_name;
pub use source::sanitize_name;
use source::source_kind;
