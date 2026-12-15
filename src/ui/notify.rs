//! Notifications: what finished in the background (installed, applied,
//! scanned, failed …) shown as toasts and kept in a notification center for
//! the session. The Log tab stays the permanent record.

mod jobs;
#[cfg(test)]
pub(crate) mod tests;

use super::Level;
use std::time::{Duration, Instant};

/// How long a toast stays (errors stay until dismissed).
pub const TOAST_TIME: Duration = Duration::from_secs(6);

/// Toasts shown at once.
pub const TOASTS: usize = 3;

/// Notifications kept per session.
const KEEP: usize = 100;

/// One notification.
#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    pub id: u64,
    /// Unix seconds, for display.
    pub at: i64,
    /// When it arrived, for the toast timeout.
    pub arrived: Instant,
    pub level: Level,
    pub title: String,
    pub text: String,
    /// Seen in the notification center.
    pub read: bool,
    /// Its toast was closed (or timed out).
    pub dismissed: bool,
}

/// Notification center state.
#[derive(Debug, Clone, Default)]
pub struct Notifications {
    /// Oldest first.
    pub items: Vec<Notification>,
    next: u64,
    /// The center is open.
    pub open: bool,
}

/// Notification intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeAction {
    /// Open or close the center (opening marks everything read).
    ToggleCenter,
    /// Close one toast.
    Dismiss(u64),
    /// Remove every notification.
    Clear,
}

impl Notifications {
    /// Adds a notification (dropping the oldest beyond the limit). The caller
    /// reads the clocks: `at` is Unix seconds for display, `arrived` starts the toast timeout.
    pub fn push(
        mut self,
        level: Level,
        title: &str,
        text: &str,
        at: i64,
        arrived: Instant,
    ) -> Self {
        self.next += 1;
        self.items.push(Notification {
            id: self.next,
            at,
            arrived,
            level,
            title: title.to_string(),
            text: text.to_string(),
            read: self.open,
            dismissed: false,
        });
        let excess = self.items.len().saturating_sub(KEEP);
        self.items.drain(..excess);
        self
    }

    pub fn unread(&self) -> usize {
        self.items.iter().filter(|n| !n.read).count()
    }

    /// The toasts to show now, newest first.
    pub fn toasts(&self, now: Instant) -> Vec<&Notification> {
        self.items
            .iter()
            .rev()
            .filter(|n| !n.dismissed && !n.read)
            .filter(|n| n.level == Level::Error || now.duration_since(n.arrived) < TOAST_TIME)
            .take(TOASTS)
            .collect()
    }
}
