//! Unit tests for the `cli` module.

use crate::cli::dispatch::op;
use crate::cli::ops::Op;

use super::*;
use clap::Parser;

/// Global flags work before and after the command.
#[test]
fn global_flags_work_before_and_after_the_command() {
    let parse = |args: &[&str]| Cli::try_parse_from(args).unwrap();
    let cli = parse(&["pailune", "--json", "status"]);
    assert!(cli.json && matches!(cli.command, Some(Command::Status)));
    let cli = parse(&["pailune", "clean-slate", "--yes"]);
    assert!(cli.yes && matches!(cli.command, Some(Command::CleanSlate)));
    let cli = parse(&["pailune", "move", "My Mod", "3"]);
    assert!(matches!(
        op(cli.command.unwrap(), false),
        Some(Op::Move { position: 3, .. })
    ));
    assert!(Cli::try_parse_from(["pailune", "nxm://crimsondesert/mods/1"]).is_err());
}
