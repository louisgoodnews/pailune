//! In-app build runner and staging pipeline for native ASI mod projects (B-17).
//!
//! Compiles native Rust `cdylib` or C++ MinGW projects targeting Windows x64
//! (`x86_64-pc-windows-gnu`) from Linux, and stages the output into Pailune.

#[allow(clippy::module_inception)]
mod build;
mod cpp;
mod detect;
mod rust;
mod stage;

pub use build::build_project;
use cpp::build_cpp_asi;
pub use detect::BuildReport;
pub use detect::detect_project_type;
use detect::project_name_from_dir;
use detect::read_cargo_pkg_name;
use detect::read_modinfo_name;
use rust::build_rust_asi;
pub use stage::stage_built_project;
