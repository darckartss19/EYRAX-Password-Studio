use eyrax_mobile::MobileVault;

const MASTER: &[u8] = b"fictitious-original-mobile-master";
const RECOVERY: &[u8] = b"independent-fictitious-recovery";
const NEW_MASTER: &[u8] = b"new-fictitious-mobile-master";

#[test]
fn recovery_bytes_cross_devices_authenticate_before_adoption_and_never_overwrite() {
    let original_folder = tempfile::tempdir().unwrap();
    let original = MobileVault::new(original_folder.path().to_string_lossy().into_owned()).unwrap();
    assert!(original.export_backup(RECOVERY.to_vec()).is_err());
    original
        .create("initial.eyrax".into(), MASTER.to_vec())
        .unwrap();
    let id = original
        .add_login(
            "Ficticia".into(),
            "demo".into(),
            "https://example.invalid".into(),
            b"fictitious-backup-secret".to_vec(),
        )
        .unwrap();
    let before = original.summary().unwrap();
    let backup = original.export_backup(RECOVERY.to_vec()).unwrap();
    assert!(backup.starts_with(b"EYRAX01"));
    let secret = b"fictitious-backup-secret";
    assert!(!backup.windows(secret.len()).any(|part| part == secret));
    assert!(original.summary().unwrap().dirty);
    assert_eq!(original.summary().unwrap().revision, before.revision);
    // An unresolved proposal must not be silently excluded from a backup.
    original
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            20,
            false,
        )
        .unwrap();
    assert!(original.export_backup(RECOVERY.to_vec()).is_err());
    original.finish(false).unwrap();

    let folder = tempfile::tempdir().unwrap();
    let restored = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    assert!(restored
        .restore_backup(
            backup.clone(),
            "restored.eyrax".into(),
            MASTER.to_vec(),
            NEW_MASTER.to_vec()
        )
        .is_err());
    assert!(!folder.path().join("restored.eyrax").exists());
    assert!(!restored.is_open().unwrap());
    let mut damaged = backup.clone();
    *damaged.last_mut().unwrap() ^= 1;
    assert!(restored
        .restore_backup(
            damaged,
            "restored.eyrax".into(),
            RECOVERY.to_vec(),
            NEW_MASTER.to_vec()
        )
        .is_err());
    assert!(!restored.is_open().unwrap());
    assert!(restored
        .restore_backup(
            backup.clone(),
            "../outside.eyrax".into(),
            RECOVERY.to_vec(),
            NEW_MASTER.to_vec()
        )
        .is_err());
    restored
        .restore_backup(
            backup.clone(),
            "restored.eyrax".into(),
            RECOVERY.to_vec(),
            NEW_MASTER.to_vec(),
        )
        .unwrap();
    assert_eq!(restored.reveal(id).unwrap(), b"fictitious-backup-secret");
    assert!(!restored.summary().unwrap().dirty);
    assert!(restored
        .restore_backup(
            backup.clone(),
            "other.eyrax".into(),
            RECOVERY.to_vec(),
            NEW_MASTER.to_vec()
        )
        .is_err());
    let saved = std::fs::read(folder.path().join("restored.eyrax")).unwrap();
    restored.lock(false).unwrap();
    assert!(restored
        .restore_backup(
            backup,
            "restored.eyrax".into(),
            RECOVERY.to_vec(),
            NEW_MASTER.to_vec()
        )
        .is_err());
    assert_eq!(
        std::fs::read(folder.path().join("restored.eyrax")).unwrap(),
        saved
    );
    assert!(restored
        .open("restored.eyrax".into(), RECOVERY.to_vec())
        .is_err());
    restored
        .open("restored.eyrax".into(), NEW_MASTER.to_vec())
        .unwrap();
    assert_eq!(restored.reveal(id).unwrap(), b"fictitious-backup-secret");
}

#[test]
fn malformed_oversized_and_invalid_new_phrase_leave_no_file_or_session() {
    let folder = tempfile::tempdir().unwrap();
    let vault = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    for bytes in [Vec::new(), b"invalid".to_vec(), vec![0; 1_048_577]] {
        assert!(vault
            .restore_backup(
                bytes,
                "new.eyrax".into(),
                RECOVERY.to_vec(),
                NEW_MASTER.to_vec()
            )
            .is_err());
        assert!(!folder.path().join("new.eyrax").exists());
        assert!(!vault.is_open().unwrap());
    }
    vault
        .create("original.eyrax".into(), MASTER.to_vec())
        .unwrap();
    let backup = vault.export_backup(RECOVERY.to_vec()).unwrap();
    vault.lock(false).unwrap();
    assert!(vault
        .restore_backup(
            backup,
            "new.eyrax".into(),
            RECOVERY.to_vec(),
            b"short".to_vec()
        )
        .is_err());
    assert!(!folder.path().join("new.eyrax").exists());
    assert!(!vault.is_open().unwrap());
}
