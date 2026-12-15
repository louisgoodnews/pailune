//! The launch routes: through Steam, Proton, a native binary, or a URL.

use super::super::{LaunchMethod, LaunchSpec, ProtonSetup};
use super::GAME_PROCESS;
use super::launch;
use super::spawn;
use crate::error::{PailuneError, Result};
use crate::steam::SteamInfo;
use std::path::PathBuf;
use std::process::Command;

/// The Steam URL that launches `app_id`.
pub fn launch_url(app_id: u32) -> String {
    format!("steam://rungameid/{app_id}")
}

/// `steam://run/<id>//<args>/` passes arguments even through the URL handler.
pub(super) fn run_url(app_id: u32, args: &[String]) -> String {
    match args {
        [] => launch_url(app_id),
        args => {
            let joined = args
                .join(" ")
                .replace('%', "%25")
                .replace(' ', "%20")
                .replace('/', "%2F");
            format!("steam://run/{app_id}//{joined}/")
        }
    }
}

/// Through the Steam client: `steam -applaunch`, else the URL handler.
pub(super) fn via_steam(info: &SteamInfo, spec: &LaunchSpec) -> Result<LaunchMethod> {
    let mut steam = crate::platform::steam_command();
    steam
        .arg("-applaunch")
        .arg(info.app_id.to_string())
        .args(&spec.args);
    let xdg = crate::platform::open_command(run_url(info.app_id, &spec.args).as_ref());
    spawn(steam)
        .map(|()| LaunchMethod::SteamCli)
        .or_else(|_| spawn(xdg).map(|()| LaunchMethod::XdgOpen))
        .map_err(|e| PailuneError::Invalid(format!("could not start Steam: {e}")))
}

/// Directly through Proton (inside its Steam Linux Runtime, as Steam does),
/// with the extra environment and wrapper commands from `spec`.
pub(super) fn via_proton(
    info: &SteamInfo,
    setup: &ProtonSetup,
    spec: &LaunchSpec,
) -> Result<LaunchMethod> {
    let app_id = info.app_id.to_string();
    let library = info
        .game_dir
        .ancestors()
        .nth(3)
        .map(PathBuf::from)
        .unwrap_or_default();
    let argv: Vec<String> = spec
        .wrapper
        .iter()
        .cloned()
        .chain(setup.command.iter().cloned())
        .chain(std::iter::once(
            info.bin64_dir.join(GAME_PROCESS).display().to_string(),
        ))
        .chain(spec.args.iter().cloned())
        .collect();
    let Some((program, rest)) = argv.split_first() else {
        return Err(PailuneError::Invalid("empty launch command".into()));
    };
    let mut command = Command::new(program);
    command
        .args(rest)
        .current_dir(&info.bin64_dir)
        .env("STEAM_COMPAT_DATA_PATH", &setup.compat_data)
        .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", &setup.steam_dir)
        .env("STEAM_COMPAT_INSTALL_PATH", &info.game_dir)
        .env("STEAM_COMPAT_LIBRARY_PATHS", &library)
        .env("STEAM_COMPAT_APP_ID", &app_id)
        .env("SteamAppId", &app_id)
        .env("SteamGameId", &app_id)
        .envs(spec.env.iter().map(|(k, v)| (k, v)));
    tracing::info!(?argv, "launching through Proton directly");
    spawn(command)
        .map(|()| LaunchMethod::ProtonDirect)
        .map_err(|e| PailuneError::Invalid(format!("could not start {program}: {e}")))
}

/// Directly, where the game runs natively (Windows), with the extra
/// environment and wrapper commands from `spec`.
pub(super) fn via_native(info: &SteamInfo, spec: &LaunchSpec) -> Result<LaunchMethod> {
    let exe = info.bin64_dir.join(GAME_PROCESS).display().to_string();
    let argv: Vec<String> = spec
        .wrapper
        .iter()
        .cloned()
        .chain(std::iter::once(exe))
        .chain(spec.args.iter().cloned())
        .collect();
    let Some((program, rest)) = argv.split_first() else {
        return Err(PailuneError::Invalid("empty launch command".into()));
    };
    let mut command = Command::new(program);
    command
        .args(rest)
        .current_dir(&info.bin64_dir)
        .env("SteamAppId", info.app_id.to_string())
        .envs(spec.env.iter().map(|(k, v)| (k, v)));
    spawn(command)
        .map(|()| LaunchMethod::Direct)
        .map_err(|e| PailuneError::Invalid(format!("could not start {program}: {e}")))
}
