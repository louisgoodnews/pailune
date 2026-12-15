//! Building Pailune's group and the rebuilt `0.papgt` in the data folder.

#[allow(clippy::module_inception)]
mod build;
mod pack;
mod source;

pub use build::build_from;
use pack::free_names;
use pack::is_texture;
use pack::pack;
use pack::prebuilt_crc;
use pack::write_file;
use source::snapshot;
pub(crate) use source::vanilla_papgt;
