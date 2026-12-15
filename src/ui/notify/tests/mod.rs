//! Tests for the toast timeout, the notification center and the job titles.

use super::jobs::job_title;
use super::*;
use crate::jobs::JobKind;

#[test]
fn toasts_time_out_except_errors_and_the_center_marks_read() {
    let mut notes = Notifications::default();
    notes = (0..5).fold(notes, |n, i| {
        n.push(
            Level::Success,
            "Mod installed",
            &format!("mod {i}"),
            0,
            Instant::now(),
        )
    });
    let now = Instant::now();
    let shown: Vec<&str> = notes.toasts(now).iter().map(|n| n.text.as_str()).collect();
    assert_eq!(
        shown,
        ["mod 4", "mod 3", "mod 2"],
        "newest first, three at once"
    );
    let later = now + TOAST_TIME + Duration::from_secs(1);
    assert!(notes.toasts(later).is_empty(), "timed out");
    notes = notes.push(Level::Error, "Something failed", "boom", 0, Instant::now());
    let later = Instant::now() + TOAST_TIME * 10;
    assert_eq!(notes.toasts(later).len(), 1, "errors stay");
    assert_eq!(notes.unread(), 6);
    notes = (0..KEEP).fold(notes, |n, _| {
        n.push(Level::Info, "x", "y", 0, Instant::now())
    });
    assert_eq!(notes.items.len(), KEEP);
    assert!(job_title(&JobKind::AnalyzeConflicts(1), true).is_none());
    assert_eq!(job_title(&JobKind::Apply, false), Some("Something failed"));
}
