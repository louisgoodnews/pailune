//! Summarises a deploy for the job output.

use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity};
use crate::symlink::Report;
use rusqlite::Connection;

/// Turns a report into a message, logging any warnings.
pub(super) fn summarise(
    ctx: &JobContext,
    conn: &Connection,
    kind: EventKind,
    verb: &str,
    report: &Report,
) -> String {
    report
        .warnings
        .iter()
        .for_each(|w| ctx.journal(conn, Event::new(Severity::Warn, kind, None, w.clone())));
    let text = format!(
        "{verb}: {} link(s), {} backup(s) touched",
        report.linked, report.backed_up
    );
    match report.warnings.len() {
        0 => text,
        n => format!("{text}; {n} warning(s), see the Log tab"),
    }
}
