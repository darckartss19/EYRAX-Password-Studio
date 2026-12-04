use eyrax_vault::{
    browser_fill::{Context, FormTarget},
    Vault,
};
use std::time::{Duration, Instant};

fn context() -> Context {
    Context {
        extension_id: "a".repeat(32),
        connection_id: [7; 16],
        tab_id: 1,
        window_id: 1,
        frame_id: 0,
        document_id: "document-1".into(),
        origin: "https://example.invalid".into(),
        form: FormTarget {
            form_index: 0,
            username_index: 0,
            password_index: 1,
            action: "https://example.invalid/login".into(),
            method: "post".into(),
        },
    }
}

#[test]
fn releases_only_selected_active_credential_with_explicit_current_approval() {
    let mut vault = Vault::empty(b"fictitious-browser-master").unwrap();
    let id = vault
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid/login",
            "fictitious-password",
        )
        .unwrap();
    let now = Instant::now();
    let review = vault.prepare_browser_fill(id, context(), now).unwrap();
    let credential = review.release(&vault, &context(), true, now).unwrap();
    assert_eq!(credential.username, "synthetic-user");
    assert_eq!(credential.password, "fictitious-password");
    assert!(vault
        .prepare_browser_fill(id, context(), now)
        .unwrap()
        .release(&vault, &context(), true, now + Duration::from_secs(29))
        .is_ok());
    assert!(vault
        .prepare_browser_fill(id, context(), now)
        .unwrap()
        .release(&vault, &context(), false, now)
        .is_err());
    for offset in [Duration::from_secs(30), Duration::from_secs(31)] {
        assert!(vault
            .prepare_browser_fill(id, context(), now)
            .unwrap()
            .release(&vault, &context(), true, now + offset)
            .is_err());
    }
    assert!(vault
        .prepare_browser_fill(id, context(), now)
        .unwrap()
        .release(&vault, &context(), true, now - Duration::from_secs(1))
        .is_err());
}

#[test]
fn different_context_revision_or_reopened_session_rejects_review() {
    let mut vault = Vault::empty(b"fictitious-browser-master").unwrap();
    let id = vault
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid/login",
            "fictitious-password",
        )
        .unwrap();
    let now = Instant::now();
    let mut variants = Vec::new();
    let mut c = context();
    c.window_id = 2;
    variants.push(c);
    let mut c = context();
    c.form.action = "https://example.invalid/other".into();
    variants.push(c);
    let mut c = context();
    c.form.form_index = 1;
    variants.push(c);
    let mut c = context();
    c.form.username_index = 2;
    variants.push(c);
    let mut c = context();
    c.form.password_index = 2;
    variants.push(c);
    let mut c = context();
    c.document_id = "document-2".into();
    variants.push(c);
    let mut c = context();
    c.tab_id = 2;
    variants.push(c);
    let mut c = context();
    c.frame_id = 1;
    variants.push(c);
    let mut c = context();
    c.connection_id = [8; 16];
    variants.push(c);
    let mut c = context();
    c.extension_id = "b".repeat(32);
    variants.push(c);
    let mut c = context();
    c.origin = "https://other.invalid".into();
    variants.push(c);
    for altered in variants {
        assert!(vault
            .prepare_browser_fill(id, context(), now)
            .unwrap()
            .release(&vault, &altered, true, now)
            .is_err());
    }
    let review = vault.prepare_browser_fill(id, context(), now).unwrap();
    vault
        .edit_login_details(
            id,
            ["Edited", "synthetic-user", "https://example.invalid/login"],
        )
        .unwrap();
    assert!(review.release(&vault, &context(), true, now).is_err());
    let review = vault.prepare_browser_fill(id, context(), now).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("saved.eyrax");
    vault.save_new(&file).unwrap();
    let reopened = Vault::open(&file, b"fictitious-browser-master").unwrap();
    assert!(review.release(&reopened, &context(), true, now).is_err());
    vault.remove_entry(id).unwrap();
    assert!(vault.prepare_browser_fill(id, context(), now).is_err());
}

#[test]
fn requires_exact_https_origin_and_valid_connection_context() {
    let mut vault = Vault::empty(b"fictitious-browser-master").unwrap();
    let now = Instant::now();
    for url in [
        "http://example.invalid",
        "https://example.invalid.attacker.invalid",
        "https://user@example.invalid",
        "https://example.invalid.",
        "https://example.invalid:8443",
        "https://example.invalid:65536",
        "https://example.invalid:0",
        "https://example.invalid:bad",
        "https://example%2einvalid",
        "https://example.invalid#x",
        "garbage",
    ] {
        let id = vault
            .add_login("Demo", "synthetic-user", url, "fictitious-password")
            .unwrap();
        assert!(
            vault.prepare_browser_fill(id, context(), now).is_err(),
            "{url}"
        );
    }
    let id = vault
        .add_login(
            "Demo",
            "synthetic-user",
            "https://EXAMPLE.invalid:443/login",
            "fictitious-password",
        )
        .unwrap();
    assert!(vault.prepare_browser_fill(id, context(), now).is_ok());
    for invalid in [
        "https://example.invalid/path",
        "https://example.invalid/",
        "http://example.invalid",
        "https://example.invalid.",
    ] {
        let mut c = context();
        c.origin = invalid.into();
        assert!(vault.prepare_browser_fill(id, c, now).is_err());
    }
    let mut c = context();
    c.connection_id = [0; 16];
    assert!(vault.prepare_browser_fill(id, c, now).is_err());
    let mut c = context();
    c.extension_id = "z".repeat(32);
    assert!(vault.prepare_browser_fill(id, c, now).is_err());
    let mut c = context();
    c.document_id = String::new();
    assert!(vault.prepare_browser_fill(id, c, now).is_err());
    let mut c = context();
    c.frame_id = 1;
    assert!(vault.prepare_browser_fill(id, c, now).is_err());
}

#[test]
fn explicit_port_and_ipv6_are_distinct_exact_origins() {
    let mut vault = Vault::empty(b"fictitious-browser-master").unwrap();
    let now = Instant::now();
    for site in [
        "https://example.invalid:8443",
        "https://[::1]:8443",
        "https://xn--bcher-kva.invalid",
    ] {
        let id = vault
            .add_login(
                "Demo",
                "synthetic-user",
                &format!("{site}/login"),
                "fictitious-password",
            )
            .unwrap();
        let mut c = context();
        c.origin = site.into();
        c.form.action = format!("{site}/login");
        assert!(vault.prepare_browser_fill(id, c, now).is_ok(), "{site}");
        assert!(vault.prepare_browser_fill(id, context(), now).is_err());
    }
}

#[test]
fn review_rejects_external_or_invalid_form_target_before_release() {
    let mut vault = Vault::empty(b"fictitious-browser-master").unwrap();
    let id = vault
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid/login",
            "fictitious-password",
        )
        .unwrap();
    let now = Instant::now();
    for action in [
        "https://other.invalid/login",
        "http://example.invalid/login",
        "https://user@example.invalid/login",
        "https://example.invalid:65536/login",
    ] {
        let mut c = context();
        c.form.action = action.into();
        assert!(vault.prepare_browser_fill(id, c, now).is_err());
    }
    let mut c = context();
    c.form.method = "get".into();
    assert!(vault.prepare_browser_fill(id, c, now).is_err());
    let mut c = context();
    c.form.password_index = c.form.username_index;
    assert!(vault.prepare_browser_fill(id, c, now).is_err());
}
