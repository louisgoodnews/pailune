//! A Nexus API key is checked against the live API.

/// A Nexus API key that is not valid is rejected (needs the network).
#[test]
#[ignore = "talks to api.nexusmods.com"]
fn nexus_rejects_bad_key() {
    let client = crate::nexus::api::Client::new("not-a-real-key", "crimsondesert");
    let err = client.validate().unwrap_err().to_string();
    assert!(err.contains("rejected"), "{err}");
}
