//! Registering Pailune as the desktop handler for `nxm://` links, and
//! forwarding links for other games to the handler it replaced.
//!
//! Linux uses freedesktop `.desktop` files and `xdg-mime`; Windows the
//! registry ([`super::winreg`]). macOS needs an app bundle and reports that
//! registration is not supported yet. The "previous handler" is a desktop
//! file name on Linux and a command line on Windows.

mod desktop;
mod exec;
mod forward;
mod registry;

pub use desktop::DESKTOP_FILE;
use desktop::MIME;
use desktop::applications_dir;
use desktop::desktop_dirs;
use desktop::desktop_entry;
pub use desktop::own_executable;
#[cfg(test)]
use desktop::pick_executable;
pub use exec::escape_exec_arg;
use exec::expand_exec;
use exec::split_exec;
pub use forward::forward;
pub use registry::is_registered;
pub use registry::register;
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
pub(crate) mod tests;
