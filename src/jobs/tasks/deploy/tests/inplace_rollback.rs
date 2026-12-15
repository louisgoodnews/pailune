//! Tests for the confirmation guard of the in-place rollback job.

use crate::jobs::tasks::deploy::inplace_rollback::require_confirmed;

/// The job refuses to run without confirmation and runs once it is confirmed.
#[test]
fn rollback_job_refuses_without_confirmation() {
    assert!(require_confirmed(false).is_err());
    assert!(require_confirmed(true).is_ok());
}
