use eyrax_vault::{
    sync_http::{DownloadError, SyncClient},
    Error, Vault,
};

#[test]
fn rejects_non_https_and_ambiguous_origins() {
    for origin in [
        "http://example.invalid",
        "https://a@host",
        "https://host/path",
        "https://host/?query",
    ] {
        assert!(matches!(
            SyncClient::new(origin),
            Err(DownloadError::Origin)
        ));
    }
    assert!(SyncClient::new("https://host:8443").is_ok());
}

#[test]
fn protects_unsynchronized_local_changes_before_network_access() {
    let client = SyncClient::new("https://example.invalid").unwrap();
    let mut vault = Vault::demo(b"synthetic-test-master").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("remote.eyrax");
    vault.add_synthetic().unwrap();
    assert!(matches!(
        client.pull(
            &mut vault,
            "synthetic-token",
            &[1; 32],
            [2; 16],
            1,
            &destination
        ),
        Err(DownloadError::Vault(Error::Stale))
    ));
    assert_eq!(vault.entries().count(), 2);
    assert!(!destination.exists());
}
