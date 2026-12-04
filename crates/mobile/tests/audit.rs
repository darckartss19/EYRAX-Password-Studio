use eyrax_mobile::MobileVault;

#[test]
fn audit_is_metadata_only_read_only_and_uses_current_active_passwords() {
    let folder = tempfile::tempdir().unwrap();
    let vault = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    let master = b"fictitious-audit-master".to_vec();
    vault
        .create("initial.eyrax".into(), master.clone())
        .unwrap();
    let first = vault
        .add_login(
            "Primera".into(),
            "demo".into(),
            "https://example.invalid".into(),
            b"ficticia-123".to_vec(),
        )
        .unwrap();
    let second = vault
        .add_login(
            "Segunda".into(),
            "demo".into(),
            "https://other.invalid".into(),
            b"ficticia-123".to_vec(),
        )
        .unwrap();
    let fourteen = vault
        .add_login(
            "Catorce".into(),
            "".into(),
            "".into(),
            "ñ".repeat(14).into_bytes(),
        )
        .unwrap();
    let fifteen = vault
        .add_login(
            "Quince".into(),
            "".into(),
            "".into(),
            "á".repeat(15).into_bytes(),
        )
        .unwrap();
    vault.save("before-audit.eyrax".into()).unwrap();
    let saved = std::fs::read(folder.path().join("before-audit.eyrax")).unwrap();
    let revision = vault.summary().unwrap().revision;
    let findings = vault.audit().unwrap();
    assert_eq!(findings.len(), 3);
    for id in [first, second] {
        let finding = findings.iter().find(|row| row.id == id).unwrap();
        assert!(finding.short && finding.reused);
    }
    assert!(
        findings
            .iter()
            .find(|row| row.id == fourteen)
            .unwrap()
            .short
    );
    assert!(!findings.iter().any(|row| row.id == fifteen));
    assert!(!format!("{findings:?}").contains("ficticia-123"));
    assert_eq!(vault.summary().unwrap().revision, revision);
    assert!(!vault.summary().unwrap().dirty);
    let proposal = vault
        .propose_replacement(first, b"fictitious-new-unique-password".to_vec())
        .unwrap();
    assert!(
        vault
            .audit()
            .unwrap()
            .iter()
            .find(|row| row.id == first)
            .unwrap()
            .reused
    );
    assert_eq!(vault.pending_proposal_password().unwrap(), proposal);
    assert_eq!(vault.summary().unwrap().revision, revision);
    vault.finish(true).unwrap();
    let current = vault.audit().unwrap();
    assert!(!current.iter().any(|row| row.id == first));
    assert!(!current.iter().find(|row| row.id == second).unwrap().reused);
    vault.trash_entry(second, true).unwrap();
    assert!(!vault.audit().unwrap().iter().any(|row| row.id == second));
    vault.save("after-audit.eyrax".into()).unwrap();
    vault.lock(false).unwrap();
    vault.open("after-audit.eyrax".into(), master).unwrap();
    let reopened = vault.audit().unwrap();
    assert_eq!(reopened.len(), 1);
    assert_eq!(reopened[0].id, fourteen);
    assert_eq!(
        std::fs::read(folder.path().join("before-audit.eyrax")).unwrap(),
        saved
    );
}

#[test]
fn audit_requires_an_open_session_and_never_unlocks_it() {
    let folder = tempfile::tempdir().unwrap();
    let vault = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    assert!(vault.audit().is_err());
    let master = b"fictitious-audit-master".to_vec();
    vault.create("audit.eyrax".into(), master.clone()).unwrap();
    assert!(vault.audit().unwrap().is_empty());
    vault
        .add_login("Corta".into(), "".into(), "".into(), b"ficticia".to_vec())
        .unwrap();
    vault.suspend().unwrap();
    assert!(vault.audit().is_err());
    assert!(vault.resume(b"wrong-fictitious-master".to_vec()).is_err());
    assert!(vault.audit().is_err());
    vault.resume(master).unwrap();
    assert_eq!(vault.audit().unwrap().len(), 1);
    vault.lock(true).unwrap();
    assert!(vault.audit().is_err());
}
