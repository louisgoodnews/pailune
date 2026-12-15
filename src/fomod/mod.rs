//! FOMOD installers (board item A-28): `fomod/ModuleConfig.xml`, the wizard
//! format most Nexus Mods installers use. A FOMOD mod stays in staging as
//! extracted; the user's choices are stored like a variant
//! ([`Selection::encode`]) and [`resolve()`] maps the chosen files onto their
//! destinations whenever the mod is planned, analysed or deployed.
//!
//! Supported: required files, install steps with visibility conditions,
//! option groups of every type, plugin types (incl. dependency types),
//! condition flags, file/folder installs with priorities, conditional file
//! installs. Game/script-extender version conditions count as met.

mod load;
mod model;
mod parse;
pub mod resolve;
mod selection;
pub mod tests;

pub use load::config_path;
pub use load::decode_text;
pub use load::load;
pub use model::Condition;
pub use model::ConditionalInstall;
pub use model::Config;
pub use model::FileInstall;
pub use model::Group;
pub use model::GroupKind;
pub use model::Plugin;
pub use model::PluginKind;
pub use model::Step;
pub use selection::PREFIX;
pub use selection::Selection;

pub use parse::parse;
pub use resolve::resolve;
