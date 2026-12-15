//! Starts the game: picks the launch route and checks the files before it starts.

use super::super::{GameProcess, LaunchMethod, LaunchSpec, ProtonSetup};
use super::via_native;
use super::via_proton;
use super::via_steam;
use crate::error::{PailuneError, Result};
use crate::steam::SteamInfo;
use std::process::{Command, Stdio};

/// Executable name the game runs as under Proton.
pub(super) const GAME_PROCESS: &str = "CrimsonDesert.exe";

/// Spawns a command fully detached from Pailune's stdio.
///
/// A thread reaps the child when it exits, so no zombie processes pile up.
pub fn spawn(mut command: Command) -> std::io::Result<()> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || drop(child.wait()));
    Ok(())
}

/// Asks Steam to verify (repair) the game files (`steam://validate/<id>`).
pub fn verify_files(app_id: u32) -> Result<()> {
    let url = format!("steam://validate/{app_id}");
    let mut steam = crate::platform::steam_command();
    steam.arg(&url);
    let xdg = crate::platform::open_command(url.as_ref());
    spawn(steam)
        .or_else(|_| spawn(xdg))
        .map_err(|e| PailuneError::Invalid(format!("could not start Steam: {e}")))
}

/// Starts the game, choosing the method the launch options require:
/// environment variables or wrappers need a direct Proton launch, since
/// `steam -applaunch` can only pass game arguments.
pub fn launch(
    info: &SteamInfo,
    setup: Option<&ProtonSetup>,
    spec: &LaunchSpec,
) -> Result<LaunchMethod> {
    let direct = !spec.env.is_empty() || !spec.wrapper.is_empty();
    match (direct, setup) {
        (false, _) => via_steam(info, spec),
        (true, _) if !crate::platform::USES_PROTON => via_native(info, spec),
        (true, Some(setup)) => via_proton(info, setup, spec),
        (true, None) => Err(PailuneError::Invalid(
            "launch options need a direct Proton launch, but no Proton installation was found \
             for this game — start it once from Steam first"
                .into(),
        )),
    }
}

/// Whether the game is running. Tests never see the real game, so they
/// pass while the developer plays.
pub fn game_process() -> GameProcess {
    match !cfg!(test) && crate::platform::game_running(GAME_PROCESS) {
        true => GameProcess::Running,
        false => GameProcess::Stopped,
    }
}
