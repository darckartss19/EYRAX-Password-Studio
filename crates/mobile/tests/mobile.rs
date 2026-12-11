use eyrax_mobile::MobileVault;

#[test]
fn mobile_uri_review_is_private_and_only_approved_configuration_persists() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    let master = b"synthetic-mobile-uri-master".to_vec();
    mobile.create("uri.eyrax".into(), master.clone()).unwrap();
    let id = mobile
        .add_login(
            "Synthetic".into(),
            "alice".into(),
            "https://example.invalid".into(),
            b"synthetic-password".to_vec(),
        )
        .unwrap();
    let uri =
        b"otpauth://totp/Example%3Aalice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example"
            .to_vec();
    let revision = mobile.summary().unwrap().revision;
    let review = mobile.review_totp_uri(id, uri.clone()).unwrap();
    assert_eq!(review.account, "alice");
    assert_eq!(review.issuer, "Example");
    assert_eq!(review.algorithm, "SHA-1");
    assert_eq!(review.digits, 6);
    assert_eq!(review.period, 30);
    assert!(!format!("{review:?}").contains("GEZDGNBV"));
    assert_eq!(mobile.summary().unwrap().revision, revision);
    assert!(mobile.configure_totp_uri(id, uri.clone(), false).is_err());
    assert!(mobile.totp_at(id, 59).is_err());
    mobile.configure_totp_uri(id, uri.clone(), true).unwrap();
    assert_eq!(mobile.totp_at(id, 59).unwrap().value, b"287082");
    mobile.save("configured.eyrax".into()).unwrap();
    mobile.lock(false).unwrap();
    mobile.open("configured.eyrax".into(), master).unwrap();
    assert_eq!(mobile.totp_at(id, 59).unwrap().value, b"287082");
    let bytes = std::fs::read(folder.path().join("configured.eyrax")).unwrap();
    assert!(!bytes.windows(uri.len()).any(|window| window == uri));
    mobile.lock(false).unwrap();
    assert!(mobile.review_totp_uri(id, uri).is_err());
}

#[test]
fn mobile_uri_rejects_invalid_input_and_preserves_pending_password_approval() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    mobile
        .create("uri.eyrax".into(), b"synthetic-mobile-uri-master".to_vec())
        .unwrap();
    let id = mobile
        .add_login(
            "Synthetic".into(),
            "".into(),
            "".into(),
            b"synthetic-password".to_vec(),
        )
        .unwrap();
    let before = mobile.summary().unwrap().revision;
    for uri in [
        vec![255],
        vec![b'A'; 4097],
        b"otpauth://totp/Wrong:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example"
            .to_vec(),
    ] {
        assert!(mobile.review_totp_uri(id, uri.clone()).is_err());
        assert!(mobile.configure_totp_uri(id, uri, true).is_err());
        assert_eq!(mobile.summary().unwrap().revision, before);
    }
    let uri = b"otpauth://totp/alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".to_vec();
    assert!(mobile.review_totp_uri(id + 100, uri.clone()).is_err());
    mobile
        .propose_replacement(id, b"synthetic-proposal".to_vec())
        .unwrap();
    let pending = mobile.pending_proposal().unwrap().unwrap();
    mobile.review_totp_uri(id, uri.clone()).unwrap();
    assert!(mobile.configure_totp_uri(id, uri, true).is_err());
    assert_eq!(
        mobile.pending_proposal().unwrap().unwrap().revision,
        pending.revision
    );
    assert_eq!(mobile.reveal(id).unwrap(), b"synthetic-password");
}

#[test]
fn mobile_creation_writes_a_reopenable_file_and_rejects_short_master_without_a_file() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    assert!(mobile
        .create("short.eyrax".into(), b"short".to_vec())
        .is_err());
    assert!(!folder.path().join("short.eyrax").exists());
    let master = b"fictitious-mobile-creation-master".to_vec();
    mobile
        .create("created.eyrax".into(), master.clone())
        .unwrap();
    let path = folder.path().join("created.eyrax");
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"EYRAX01\0"));
    assert_eq!(mobile.summary().unwrap().revision, 0);
    mobile.lock(false).unwrap();
    assert!(mobile
        .open("created.eyrax".into(), b"wrong-fictitious-master".to_vec())
        .is_err());
    mobile.open("created.eyrax".into(), master.clone()).unwrap();
    mobile.lock(false).unwrap();
    assert!(mobile.create("created.eyrax".into(), master).is_err());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn background_proposal_can_be_reviewed_but_never_applies_without_confirmation() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    let master = b"fictitious-mobile-proposal-master".to_vec();
    mobile
        .create("initial.eyrax".into(), master.clone())
        .unwrap();
    let id = mobile
        .add_login(
            "Ficticia".into(),
            "".into(),
            "".into(),
            b"fictitious-original".to_vec(),
        )
        .unwrap();
    let revision = mobile.summary().unwrap().revision;
    assert!(mobile.pending_proposal().unwrap().is_none());
    let proposed = mobile
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            20,
            false,
        )
        .unwrap();
    let pending = mobile.pending_proposal().unwrap().unwrap();
    assert_eq!(pending.entry_id, id);
    assert_eq!(pending.revision, revision);
    mobile.suspend().unwrap();
    assert!(mobile.pending_proposal().is_err());
    assert!(mobile.pending_proposal_password().is_err());
    assert!(mobile.resume(b"wrong-fictitious-master".to_vec()).is_err());
    mobile.resume(master.clone()).unwrap();
    assert_eq!(mobile.pending_proposal_password().unwrap(), proposed);
    assert_eq!(mobile.reveal(id).unwrap(), b"fictitious-original");
    assert_eq!(mobile.summary().unwrap().revision, revision);
    mobile.finish(true).unwrap();
    assert!(mobile.pending_proposal().unwrap().is_none());
    assert!(mobile.pending_proposal_password().is_err());
    assert_eq!(mobile.reveal(id).unwrap(), proposed);
    mobile
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            20,
            false,
        )
        .unwrap();
    mobile.suspend().unwrap();
    mobile.resume(master).unwrap();
    mobile.finish(false).unwrap();
    assert_eq!(mobile.reveal(id).unwrap(), proposed);
    mobile.lock(true).unwrap();
    assert!(mobile.pending_proposal_password().is_err());
}

#[test]
fn mobile_uses_the_existing_encrypted_format_and_manual_approval() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    mobile
        .create("initial.eyrax".into(), b"synthetic-mobile-master".to_vec())
        .unwrap();
    let id = mobile
        .add_login(
            "Synthetic mobile".into(),
            "user".into(),
            "https://example.invalid".into(),
            b"fictitious-original".to_vec(),
        )
        .unwrap();
    let before = mobile.summary().unwrap();
    assert!(!format!("{before:?}").contains("fictitious-original"));
    let proposal = mobile
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            28,
            true,
        )
        .unwrap();
    assert_eq!(proposal.len(), 28);
    assert_eq!(mobile.reveal(id).unwrap(), b"fictitious-original");
    mobile.finish(false).unwrap();
    assert_eq!(mobile.summary().unwrap().revision, before.revision);
    let proposal = mobile
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            28,
            true,
        )
        .unwrap();
    mobile.finish(true).unwrap();
    assert_eq!(mobile.reveal(id).unwrap(), proposal);
    mobile.save("confirmed.eyrax".into()).unwrap();
    let mut desktop = eyrax_desktop_session::Session::default();
    desktop
        .open(
            &folder.path().join("confirmed.eyrax"),
            b"synthetic-mobile-master",
        )
        .unwrap();
    assert_eq!(desktop.reveal(id).unwrap().as_bytes(), proposal);
    assert!(mobile.save("confirmed.eyrax".into()).is_err());
    let bytes = std::fs::read(folder.path().join("confirmed.eyrax")).unwrap();
    assert!(bytes.starts_with(b"EYRAX01"));
    assert!(!bytes
        .windows(b"fictitious-original".len())
        .any(|part| part == b"fictitious-original"));
    mobile.lock(false).unwrap();
    assert!(mobile.reveal(id).is_err());
    assert!(mobile
        .open("confirmed.eyrax".into(), b"incorrect-master".to_vec())
        .is_err());
    mobile
        .open(
            "confirmed.eyrax".into(),
            b"synthetic-mobile-master".to_vec(),
        )
        .unwrap();
    assert_eq!(mobile.reveal(id).unwrap(), proposal);
}

#[test]
fn mobile_rejects_paths_and_preserves_unsaved_changes_while_suspended() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    for name in [
        "../outside.eyrax",
        "/outside.eyrax",
        "sub/file.eyrax",
        "sub\\file.eyrax",
        ".hidden.eyrax",
        "wrong.txt",
    ] {
        assert!(mobile
            .create(name.into(), b"synthetic-mobile-master".to_vec())
            .is_err());
    }
    mobile
        .create("local.eyrax".into(), b"synthetic-mobile-master".to_vec())
        .unwrap();
    let id = mobile
        .add_login(
            "Mobile".into(),
            "user".into(),
            "https://example.invalid".into(),
            b"fictitious-password".to_vec(),
        )
        .unwrap();
    assert!(mobile.lock(false).is_err());
    mobile.suspend().unwrap();
    assert!(mobile.is_protected().unwrap());
    assert!(!mobile.is_open().unwrap());
    assert!(mobile.summary().is_err());
    assert!(mobile.reveal(id).is_err());
    assert!(mobile.resume(b"wrong-master".to_vec()).is_err());
    assert!(mobile
        .create("other.eyrax".into(), b"synthetic-mobile-master".to_vec())
        .is_err());
    mobile.resume(b"synthetic-mobile-master".to_vec()).unwrap();
    assert!(mobile.summary().unwrap().dirty);
    assert_eq!(mobile.reveal(id).unwrap(), b"fictitious-password");
    mobile.lock(true).unwrap();
}
