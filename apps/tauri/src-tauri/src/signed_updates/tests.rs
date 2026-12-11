use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use tauri_plugin_updater::UpdaterExt;

// Public fixtures from tauri-plugin-updater 2.14.1 (MIT/Apache-2.0).
// Signed payload is literally "test"; no private key or executable is included.
const PUBLIC_KEY: &str = "untrusted comment: minisign public key: A49EF4746FA6E6D7\nRWTX5qZvdPSepDGWg2bz8n6ArQnBMwgQK1geVosorcbLzcunD+KJ+cYe";
const SIGNATURE: &str = "untrusted comment: signature from tauri secret key\nRUTX5qZvdPSepPF2zsjvP/L/TQtBLRnWRvaq+4omK1UEugtQp/USrGiI1v762sDy3id3aor7bRC9ETyeot6lMHHrWoZ5hjUM1Qc=\ntrusted comment: timestamp:1791649051\tfile:payload\tversion:2.0.0\nDDq2CLOEl5cQmC2eJRHlnZPVViOZsu1CjpPKQoei4A/XBfkDqGO0B+QMrcrHgEQ5qV3mne75tdFWhJpqUXh9AA==";
const UNVERSIONED_KEY: &str = "untrusted comment: minisign public key E7620F1842B4E81F\nRWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
const UNVERSIONED_SIGNATURE: &str = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1633700835\tfile:test\tprehashed\nwLMDjy9FLAuxZ3q4NlEvkgtyhrr0gtTu6KC4KBJdITbbOeAi1zBIYo0v4iTgt8jJpIidRJnp94ABQkJAgAooBQ==";

pub(super) fn builder() -> UpdaterBuilder {
    let mut context = tauri::generate_context!();
    context
        .config_mut()
        .plugins
        .0
        .insert("updater".into(), json!({"pubkey":""}));
    let app = tauri::test::mock_builder()
        .plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(STANDARD.encode(PUBLIC_KEY))
                .build(),
        )
        .build(context)
        .unwrap();
    app.updater_builder()
        .target("windows-x86_64")
        .executable_path("runtime-path/app.exe")
        .endpoints(vec!["https://gitlab.com/".parse().unwrap()])
        .unwrap()
}

pub(super) fn manifest() -> Value {
    json!({"version":"2.0.0", "platforms":{"windows-x86_64":{
        "url":format!("{PACKAGE_ROOT}2.0.0/EYRAX-setup.exe"),
        "signature":STANDARD.encode(SIGNATURE)
    }}})
}

fn verify(value: Value, bytes: &[u8]) -> Result<VerifiedRelease, &'static str> {
    verify_cached_release(builder(), &serde_json::to_vec(&value).unwrap(), bytes)
}

#[test]
fn official_signature_accepts_fixture_and_rejects_modified_bytes() {
    assert_eq!(verify(manifest(), b"test").unwrap().version, "2.0.0");
    assert_eq!(verify(manifest(), b"tampered"), Err("invalid signature"));
    assert!(verify_cached_release(
        builder().endpoints(vec![]).unwrap(),
        &serde_json::to_vec(&manifest()).unwrap(),
        b"test"
    )
    .is_ok());
}

#[test]
fn rejects_valid_legacy_signature_without_a_signed_version() {
    let mut value = manifest();
    value["platforms"]["windows-x86_64"]["signature"] =
        json!(STANDARD.encode(UNVERSIONED_SIGNATURE));
    value["config"] = json!({"requireSignedVersion":false});
    let update = prepare_release(
        builder().pubkey(STANDARD.encode(UNVERSIONED_KEY)),
        &serde_json::to_vec(&value).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        update.verify(b"test"),
        Err(tauri_plugin_updater::Error::MissingSignedVersion)
    ));
}

#[test]
fn signature_binds_version_and_trusted_comment() {
    let mut value = manifest();
    value["version"] = json!("3.0.0");
    value["platforms"]["windows-x86_64"]["url"] =
        json!(format!("{PACKAGE_ROOT}3.0.0/EYRAX-setup.exe"));
    assert_eq!(verify(value, b"test"), Err("invalid signature"));
    let mut value = manifest();
    value["platforms"]["windows-x86_64"]["signature"] =
        json!(STANDARD.encode(SIGNATURE.replace("file:payload", "file:other")));
    assert_eq!(verify(value, b"test"), Err("invalid signature"));
}

#[test]
fn metadata_cannot_replace_the_trusted_key() {
    let mut value = manifest();
    value["config"] = json!({"pubkey":STANDARD.encode(PUBLIC_KEY)});
    let result = verify_cached_release(
        builder().pubkey(STANDARD.encode(PUBLIC_KEY.replace("RWTX", "RWTY"))),
        &serde_json::to_vec(&value).unwrap(),
        b"test",
    );
    assert_eq!(result, Err("invalid signature"));
    let mut value = manifest();
    value["platforms"]["android"] = value["platforms"]["windows-x86_64"].clone();
    assert_eq!(
        verify_cached_release(
            builder().target("android"),
            &serde_json::to_vec(&value).unwrap(),
            b"test"
        ),
        Err("unsupported target")
    );
}

#[test]
fn rejects_old_releases_malformed_input_and_empty_payload() {
    let mut value = manifest();
    value["version"] = json!("0.0.1");
    value["platforms"]["windows-x86_64"]["url"] =
        json!(format!("{PACKAGE_ROOT}0.0.1/EYRAX-setup.exe"));
    assert_eq!(verify(value.clone(), b"test"), Err("no newer release"));
    assert_eq!(
        verify_cached_release(
            builder().version_comparator(|_, _| true),
            &serde_json::to_vec(&value).unwrap(),
            b"test",
        ),
        Err("no newer release")
    );
    assert_eq!(
        verify_cached_release(builder(), b"{", b"test"),
        Err("invalid manifest")
    );
    assert_eq!(
        verify_cached_release(builder(), &vec![b'x'; MAX_MANIFEST + 1], b"test"),
        Err("manifest size")
    );
    assert_eq!(verify(manifest(), b""), Err("artifact size"));
    let mut value = manifest();
    value["platforms"]["windows-x86_64"]["signature"] = json!("invalid");
    assert_eq!(verify(value, b"test"), Err("invalid signature"));
}

#[test]
fn restricts_project_transport_path_and_version() {
    let good = format!("{PACKAGE_ROOT}2.0.0/EYRAX-setup.exe");
    assert!(validate_package_url(&good, "2.0.0").is_ok());
    for bad in [
        good.replace("https:", "http:"),
        good.replace("gitlab.com/", "gitlab.com.evil.invalid/"),
        good.replace("89878601", "123"),
        good.replace("gitlab.com/", "gitlab.com:8443/"),
        good.replace("gitlab.com/", "user@gitlab.com/"),
        format!("{good}?private_token=synthetic"),
        format!("{good}#fragment"),
        good.replace("EYRAX-setup", "%2fEYRAX-setup"),
        good.replace("2.0.0/", "1.0.0/"),
        good.replace(".exe", ".zip"),
        good.replace("EYRAX-setup.exe", "../setup.exe"),
    ] {
        assert!(
            validate_package_url(&bad, "2.0.0").is_err(),
            "accepted {bad}"
        );
        let mut value = manifest();
        value["platforms"]["windows-x86_64"]["url"] = json!(bad);
        assert!(verify(value, b"test").is_err());
    }
}
