//! The game-update layout report: whether each shipped table layout still
//! matches the installed game build. Read-only: it never deploys or writes.
//! The matching is [`crate::tables::verify`]; this module only reports it.

mod check;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub(crate) use check::game_report;
