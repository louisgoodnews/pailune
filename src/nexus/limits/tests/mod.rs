/// Serialises tests that touch the process-wide budget.
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

use super::*;

#[test]
fn tracks_the_budget_from_headers() {
    let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut headers = ureq::http::HeaderMap::new();
    headers.insert("x-rl-hourly-remaining", "120".parse().unwrap());
    headers.insert("x-rl-daily-remaining", "9000".parse().unwrap());
    record(&headers);
    assert_eq!(
        current(),
        Limits {
            hourly: Some(120),
            daily: Some(9000)
        }
    );
    assert!(allow().is_ok());
    headers.insert("x-rl-hourly-remaining", "3".parse().unwrap());
    record(&headers);
    assert!(allow().unwrap_err().contains("hourly"));
    headers.insert("x-rl-hourly-remaining", "500".parse().unwrap());
    record(&headers);
    assert!(allow().is_ok());
}
