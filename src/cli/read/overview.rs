//! Read-only overviews: the instance status, the mod list and the profiles.

use super::super::ops::Report;
use crate::config::Config;
use crate::db;
use crate::error::Result;
use crate::steam::{GameStatus, locate};
use serde_json::{Value, json};

/// The status report: the instance, the mods, the links and the deployment state.
pub(super) fn status(conn: &rusqlite::Connection, config: &Config) -> Result<Report> {
    let info = locate::resolve(config);
    let registry = db::mods::load(conn)?;
    let links = db::links::load(conn)?.links.len();
    let pending = db::mods::pending(conn, &registry, links)?;
    let enabled = registry.mods.iter().filter(|m| m.enabled).count();
    let game = match locate::game_status(&info) {
        GameStatus::Ready => "found",
        GameStatus::Unrecognised => "not Crimson Desert",
        GameStatus::Missing => "missing",
    };
    let active = db::profiles::load(conn)?.active;
    let place = match info.game_dir.as_os_str().is_empty() {
        true => "no game folder set".to_string(),
        false => format!("game {game} at {}", info.game_dir.display()),
    };
    let text = format!(
        "{place}\n{enabled} of {} mod(s) enabled, {links} link(s) deployed{}{}",
        registry.mods.len(),
        if pending { ", changes not applied" } else { "" },
        active
            .as_ref()
            .map(|p| format!(", profile '{p}'"))
            .unwrap_or_default(),
    );
    Ok(Report {
        text,
        data: json!({
            "game": game, "game_dir": info.game_dir, "mods": registry.mods.len(),
            "enabled": enabled, "links": links, "pending": pending, "profile": active,
            "version": env!("CARGO_PKG_VERSION"),
        }),
    })
}

/// Lists the installed mods as a report.
pub(super) fn list(conn: &rusqlite::Connection) -> Result<Report> {
    let registry = db::mods::load(conn)?;
    let rows: Vec<Value> = registry
        .mods
        .iter()
        .enumerate()
        .map(|(i, m)| {
            json!({
                "position": i + 1, "name": m.name, "enabled": m.enabled,
                "kind": db::mods::kind_to_str(m.kind), "files": m.file_count,
                "variant": m.variant,
                "nexus": m.nexus.as_ref().map(|n| json!({"mod_id": n.mod_id, "file_id": n.file_id, "version": n.version})),
            })
        })
        .collect();
    let text = registry
        .mods
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let mark = if m.enabled { "x" } else { " " };
            format!(
                "{:>3} [{mark}] {} ({})",
                i + 1,
                m.name,
                db::mods::kind_to_str(m.kind)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(Report {
        text: if text.is_empty() {
            "No mods installed.".into()
        } else {
            text
        },
        data: Value::Array(rows),
    })
}

/// Lists the profiles and the mods each one enables.
pub(super) fn profiles(conn: &rusqlite::Connection) -> Result<Report> {
    let book = db::profiles::load(conn)?;
    let text = book
        .profiles
        .iter()
        .map(|p| {
            let active = if book.active.as_deref() == Some(&p.name) {
                " (active)"
            } else {
                ""
            };
            format!("{}{active}: {} mod(s)", p.name, p.slots.len())
        })
        .collect::<Vec<_>>()
        .join("\n");
    let data = book
        .profiles
        .iter()
        .map(|p| json!({"name": p.name, "mods": p.slots.len(), "launch_options": p.launch_options}))
        .collect();
    Ok(Report {
        text: if text.is_empty() {
            "No profiles.".into()
        } else {
            text
        },
        data: json!({"active": book.active, "profiles": Value::Array(data)}),
    })
}
