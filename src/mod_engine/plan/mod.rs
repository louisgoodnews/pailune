//! Maps staged mod files onto their destination inside the game directory.

mod build;
mod files;
mod paths;
mod types;

pub use build::build;
pub use build::installer;
pub use build::mod_ops;
pub use files::deployable_files;
use paths::destination;
pub use paths::resolve_case;
pub use types::LinkOp;
pub use types::LinkPlan;
pub use types::ModFile;

pub use super::placement::{
    PazFormat, Placement, is_archive_dir, placement, text_target, virtual_path,
};
