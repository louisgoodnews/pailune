//! Project generator and mod packaging pipeline for the Pailune Modding SDK.
//!
//! Scaffolds standalone ASI (Rust/C++) and JSON (Format 3) projects with
//! build configs, bundled libraries, entry points, and documentation.

mod asi;
mod asi_copy;
mod asicpp;
mod copy;
mod export;
mod json;
mod scaffold;
mod stage;
mod tpl_asi_docs;
mod tpl_asi_lib;
mod tpl_cpp;
mod tpl_cpp_docs;
mod tpl_json;
mod types;

use asi::scaffold_asi;
use asi_copy::copy_asi_files;
use asicpp::scaffold_asicpp;
use copy::copy_project_files;
pub use export::export_project;
use json::scaffold_json;
pub use scaffold::scaffold_project;
use stage::stage_bundle;
use tpl_asi_docs::asi_cargo_toml;
use tpl_asi_docs::asi_config_ini;
use tpl_asi_docs::asi_dev_doc;
use tpl_asi_docs::asi_readme;
use tpl_asi_lib::asi_lib_rs;
use tpl_cpp::asicpp_cpp_code;
use tpl_cpp::asicpp_makefile;
use tpl_cpp_docs::asicpp_config_ini;
use tpl_cpp_docs::asicpp_dev_doc;
use tpl_cpp_docs::asicpp_readme;
use tpl_json::json_dev_doc;
use tpl_json::json_readme;
pub use types::ProjectConfig;
pub use types::ProjectType;
pub use types::ScaffoldReport;
