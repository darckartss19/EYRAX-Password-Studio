use eyrax_mobile::MobileVault;

fn setup() -> (tempfile::TempDir, MobileVault, u64) {
    let folder = tempfile::tempdir().unwrap();
    let vault = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    vault
        .create(
            "initial.eyrax".into(),
            b"fictitious-history-master".to_vec(),
        )
        .unwrap();
    let id = vault
        .add_login(
            "Historial".into(),
            "demo".into(),
            "https://example.invalid".into(),
            b"fictitious-original".to_vec(),
        )
        .unwrap();
    (folder, vault, id)
}

#[test]
fn replacement_and_history_are_proposals_until_confirmed_and_survive_recovery() {
    let (folder, vault, id) = setup();
    vault.save("original.eyrax".into()).unwrap();
    let original_file = std::fs::read(folder.path().join("original.eyrax")).unwrap();
    let revision = vault.summary().unwrap().revision;
    assert!(vault.password_history(id).unwrap().is_empty());
    let password = "ficticia-manual-ñ-🙂".as_bytes().to_vec();
    assert_eq!(
        vault.propose_replacement(id, password.clone()).unwrap(),
        password
    );
    assert_eq!(vault.reveal(id).unwrap(), b"fictitious-original");
    assert_eq!(vault.summary().unwrap().revision, revision);
    assert!(!vault.summary().unwrap().dirty);
    vault.finish(false).unwrap();
    assert!(vault.password_history(id).unwrap().is_empty());
    vault.propose_replacement(id, password.clone()).unwrap();
    vault.suspend().unwrap();
    assert!(vault.password_history(id).is_err());
    vault.resume(b"fictitious-history-master".to_vec()).unwrap();
    assert_eq!(vault.pending_proposal_password().unwrap(), password);
    vault.finish(true).unwrap();
    let history = vault.password_history(id).unwrap();
    assert_eq!(history, vec![revision + 1]);
    assert_eq!(
        vault.propose_history(id, history[0]).unwrap(),
        b"fictitious-original"
    );
    assert_eq!(vault.reveal(id).unwrap(), password);
    vault.finish(false).unwrap();
    vault.propose_history(id, history[0]).unwrap();
    vault.finish(true).unwrap();
    assert_eq!(vault.reveal(id).unwrap(), b"fictitious-original");
    assert_eq!(vault.password_history(id).unwrap().len(), 2);
    let recovery = b"independent-fictitious-history-recovery".to_vec();
    let backup = vault.export_backup(recovery.clone()).unwrap();
    assert!(!backup.windows(password.len()).any(|part| part == password));
    vault.lock(true).unwrap();
    vault
        .restore_backup(
            backup,
            "restored.eyrax".into(),
            recovery,
            b"new-fictitious-history-master".to_vec(),
        )
        .unwrap();
    assert_eq!(vault.password_history(id).unwrap().len(), 2);
    let previous = vault.password_history(id).unwrap()[1];
    assert_eq!(vault.propose_history(id, previous).unwrap(), password);
    vault.finish(true).unwrap();
    vault.save("final.eyrax".into()).unwrap();
    let mut witness = eyrax_desktop_session::Session::default();
    witness
        .open(
            &folder.path().join("final.eyrax"),
            b"new-fictitious-history-master",
        )
        .unwrap();
    assert_eq!(witness.history(id).unwrap().len(), 3);
    assert_eq!(witness.reveal(id).unwrap().as_bytes(), password);
    assert_eq!(
        std::fs::read(folder.path().join("original.eyrax")).unwrap(),
        original_file
    );
}

#[test]
fn invalid_history_and_replacements_cannot_mutate_or_replace_a_pending_proposal() {
    let (folder, vault, id) = setup();
    vault.save("saved.eyrax".into()).unwrap();
    let revision = vault.summary().unwrap().revision;
    for invalid in [
        vec![],
        vec![255],
        b"contains\ncontrol".to_vec(),
        vec![b'x'; 1025],
    ] {
        assert!(vault.propose_replacement(id, invalid).is_err());
    }
    assert!(vault
        .propose_replacement(u64::MAX, b"fictitious".to_vec())
        .is_err());
    assert!(vault.password_history(u64::MAX).is_err());
    assert!(vault.propose_history(id, u64::MAX).is_err());
    assert_eq!(vault.summary().unwrap().revision, revision);
    assert!(!vault.summary().unwrap().dirty);
    let pending = vault
        .propose_replacement(id, b"fictitious-pending".to_vec())
        .unwrap();
    assert!(vault
        .add_login(
            "Otra".into(),
            "".into(),
            "".into(),
            b"fictitious-other".to_vec()
        )
        .is_err());
    assert!(vault.save("pending-must-not-save.eyrax".into()).is_err());
    assert!(!folder.path().join("pending-must-not-save.eyrax").exists());
    assert!(vault.lock(false).is_err());
    assert!(vault
        .propose_replacement(id, b"fictitious-other".to_vec())
        .is_err());
    assert!(vault.propose_history(id, 0).is_err());
    assert!(vault
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            20,
            false
        )
        .is_err());
    assert_eq!(vault.pending_proposal_password().unwrap(), pending);
    vault.finish(false).unwrap();
    vault.suspend().unwrap();
    assert!(vault.lock(false).is_err());
    assert!(vault
        .propose_replacement(id, b"fictitious".to_vec())
        .is_err());
    assert!(vault.propose_history(id, 0).is_err());
    vault.lock(true).unwrap();
    assert!(vault.password_history(id).is_err());
    assert!(vault
        .propose_replacement(id, b"fictitious".to_vec())
        .is_err());
    assert!(vault.propose_history(id, 0).is_err());
    vault.lock(false).unwrap();
}

#[test]
fn history_is_bounded_and_a_retired_entry_cannot_be_selected() {
    let (_folder, vault, id) = setup();
    for index in 0..21 {
        vault
            .propose_replacement(id, format!("fictitious-version-{index}").into_bytes())
            .unwrap();
        vault.finish(true).unwrap();
    }
    let history = vault.password_history(id).unwrap();
    assert_eq!(history.len(), 20);
    assert_eq!(history[0], 3);
    assert!(vault.propose_history(id, 2).is_err());
    assert_eq!(
        vault.propose_history(id, history[0]).unwrap(),
        b"fictitious-version-0"
    );
    vault.finish(false).unwrap();
    vault.trash_entry(id, true).unwrap();
    assert!(vault.password_history(id).is_err());
    assert!(vault.propose_history(id, history[0]).is_err());
    vault.restore_entry(id).unwrap();
    assert_eq!(vault.password_history(id).unwrap(), history);
}
