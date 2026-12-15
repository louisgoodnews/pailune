//! Read-only operations straight from the database, so they also work
//! while the window is open.

mod dispatch;
mod health;
mod history;
mod layouts;
mod overview;

pub use dispatch::run;
use history::backups;
use history::log;
use overview::list;
use overview::profiles;
use overview::status;
