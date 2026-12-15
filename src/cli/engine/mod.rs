//! Running changing operations headlessly: a `PailuneApp` without a window,
//! driven through the same actions and jobs as the buttons, so validation
//! and safety rules are identical.

mod actions;
mod doctor;
mod model;
mod transfer;

use actions::actions;
use actions::settle;
use doctor::doctor_repair;
pub use model::Engine;
use model::JOB_TIMEOUT;
use transfer::export;
use transfer::import;
