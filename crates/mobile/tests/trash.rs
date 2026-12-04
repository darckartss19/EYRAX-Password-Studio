use eyrax_desktop_session::{Algorithm, Digits, Period, Session};
use eyrax_mobile::MobileVault;

const MASTER: &[u8] = b"fictitious-trash-mobile-master";
const RECOVERY: &[u8] = b"independent-fictitious-trash-recovery";
const ORIGINAL: &str = "ONLY-IN-ENCRYPTED-ENTRY-123";

#[test]
fn trash_preserves_credentials_history_totp_and_location_through_backup() {
    let folder = tempfile::tempdir().unwrap();
    let mut desktop = Session::default();
    desktop
        .create(&folder.path().join("initial.eyrax"), MASTER)
        .unwrap();
    let id = desktop
        .add_login("Cuenta", "demo", "https://example.invalid", ORIGINAL)
        .unwrap();
    desktop
        .move_entry(id, ["Trabajo", "Equipo", "General"])
        .unwrap();
    desktop
        .configure_totp(
            id,
            "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
            Algorithm::Sha1,
            Digits::Eight,
            Period::Seconds30,
        )
        .unwrap();
    desktop.replace(id, "ONLY-IN-ENCRYPTED-ENTRY-456").unwrap();
    desktop.finish(true).unwrap();
    desktop.save(&folder.path().join("source.eyrax")).unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    mobile.open("source.eyrax".into(), MASTER.to_vec()).unwrap();
    let before = mobile.summary().unwrap().revision;
    assert!(mobile.trash_entry(id, false).is_err());
    assert_eq!(mobile.summary().unwrap().revision, before);
    mobile.trash_entry(id, true).unwrap();
    let summary = mobile.summary().unwrap();
    assert!(summary.entries.is_empty());
    assert_eq!(summary.trash.len(), 1);
    assert_eq!(summary.trash[0].id, id);
    assert_eq!(summary.trash[0].username, "demo");
    assert_eq!(summary.trash[0].url, "https://example.invalid");
    assert_eq!(summary.trash[0].category, "Trabajo");
    assert!(!format!("{summary:?}").contains("ONLY-IN-ENCRYPTED"));
    assert!(!format!("{summary:?}").contains("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"));
    assert!(mobile.reveal(id).is_err());
    let backup = mobile.export_backup(RECOVERY.to_vec()).unwrap();
    assert!(!backup
        .windows(ORIGINAL.len())
        .any(|part| part == ORIGINAL.as_bytes()));
    mobile.lock(true).unwrap();
    mobile
        .restore_backup(
            backup,
            "recovered.eyrax".into(),
            RECOVERY.to_vec(),
            MASTER.to_vec(),
        )
        .unwrap();
    assert_eq!(mobile.summary().unwrap().trash.len(), 1);
    mobile.restore_entry(id).unwrap();
    let summary = mobile.summary().unwrap();
    assert!(summary.trash.is_empty());
    assert_eq!(summary.entries[0].id, id);
    assert_eq!(summary.entries[0].group, "Equipo");
    assert!(summary.entries[0].totp);
    assert_eq!(mobile.reveal(id).unwrap(), b"ONLY-IN-ENCRYPTED-ENTRY-456");
    mobile.save("restored.eyrax".into()).unwrap();
    let mut witness = Session::default();
    witness
        .open(&folder.path().join("restored.eyrax"), MASTER)
        .unwrap();
    assert_eq!(witness.history(id).unwrap().len(), 1);
    assert_eq!(witness.totp_at(id, 59).unwrap().value.as_str(), "94287082");
}

#[test]
fn trash_operations_reject_locked_pending_and_invalid_ids_without_mutation() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    assert!(mobile.trash_entry(1, true).is_err());
    assert!(mobile.restore_entry(1).is_err());
    assert!(mobile.purge_entry(1, true).is_err());
    mobile
        .create("initial.eyrax".into(), MASTER.to_vec())
        .unwrap();
    let active = mobile
        .add_login(
            "Activa".into(),
            "".into(),
            "".into(),
            ORIGINAL.as_bytes().to_vec(),
        )
        .unwrap();
    let removed = mobile
        .add_login(
            "Retirada".into(),
            "".into(),
            "".into(),
            ORIGINAL.as_bytes().to_vec(),
        )
        .unwrap();
    mobile.trash_entry(removed, true).unwrap();
    let revision = mobile.summary().unwrap().revision;
    assert!(mobile.trash_entry(removed, true).is_err());
    assert!(mobile.restore_entry(active).is_err());
    assert!(mobile.purge_entry(u64::MAX, true).is_err());
    assert_eq!(mobile.summary().unwrap().revision, revision);
    mobile
        .propose(
            active,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            20,
            false,
        )
        .unwrap();
    assert!(mobile.trash_entry(active, true).is_err());
    assert!(mobile.restore_entry(removed).is_err());
    assert!(mobile.purge_entry(removed, true).is_err());
    assert!(mobile.pending_proposal().unwrap().is_some());
    assert_eq!(mobile.summary().unwrap().revision, revision);
    mobile.finish(false).unwrap();
    mobile.suspend().unwrap();
    assert!(mobile.restore_entry(removed).is_err());
    assert!(mobile.summary().is_err());
}

#[test]
fn purge_requires_confirmation_and_only_removes_from_the_current_copy() {
    let folder = tempfile::tempdir().unwrap();
    let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    mobile
        .create("initial.eyrax".into(), MASTER.to_vec())
        .unwrap();
    let id = mobile
        .add_login(
            "Retirada".into(),
            "".into(),
            "".into(),
            ORIGINAL.as_bytes().to_vec(),
        )
        .unwrap();
    mobile.trash_entry(id, true).unwrap();
    mobile.save("older.eyrax".into()).unwrap();
    let revision = mobile.summary().unwrap().revision;
    assert!(mobile.purge_entry(id, false).is_err());
    assert_eq!(mobile.summary().unwrap().revision, revision);
    assert!(!mobile.summary().unwrap().dirty);
    mobile.purge_entry(id, true).unwrap();
    assert!(mobile.summary().unwrap().trash.is_empty());
    assert!(mobile.restore_entry(id).is_err());
    mobile.save("purged.eyrax".into()).unwrap();
    mobile.lock(false).unwrap();
    mobile.open("purged.eyrax".into(), MASTER.to_vec()).unwrap();
    assert!(mobile.summary().unwrap().trash.is_empty());
    mobile.lock(false).unwrap();
    mobile.open("older.eyrax".into(), MASTER.to_vec()).unwrap();
    assert_eq!(mobile.summary().unwrap().trash.len(), 1);
    mobile.restore_entry(id).unwrap();
    assert_eq!(mobile.reveal(id).unwrap(), ORIGINAL.as_bytes());
}
