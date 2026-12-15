//! Spawning the game and checking whether it runs.

mod launch;
mod routes;

use launch::GAME_PROCESS;
pub use launch::game_process;
pub use launch::launch;
pub use launch::spawn;
pub use launch::verify_files;
pub use routes::launch_url;
use routes::run_url;
use routes::via_native;
use routes::via_proton;
use routes::via_steam;

#[cfg(test)]
mod tests;
