use eyrax_mobile::MobileVault;

#[test]
fn organization_and_details_preserve_password_validate_and_survive_reopen() {
    let folder = tempfile::tempdir().unwrap();
    let vault = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    let master = b"fictitious-organization-master".to_vec();
    vault
        .create("original.eyrax".into(), master.clone())
        .unwrap();
    let id = vault
        .add_login(
            "Inicial".into(),
            "demo".into(),
            "https://example.invalid".into(),
            b"fictitious-unchanged-secret".to_vec(),
        )
        .unwrap();
    vault
        .edit_login(
            id,
            "Trabajo".into(),
            "usuario".into(),
            "https://office.invalid".into(),
        )
        .unwrap();
    vault
        .move_entry(
            id,
            "Trabajo".into(),
            "Equipo".into(),
            "Administración".into(),
        )
        .unwrap();
    let revision = vault.summary().unwrap().revision;
    assert!(vault
        .edit_login(id, " ".into(), "".into(), "".into())
        .is_err());
    assert!(vault
        .move_entry(id, "".into(), "Equipo".into(), "".into())
        .is_err());
    assert!(vault
        .move_entry(
            u64::MAX,
            "Trabajo".into(),
            "Equipo".into(),
            "General".into()
        )
        .is_err());
    assert_eq!(vault.summary().unwrap().revision, revision);
    vault
        .propose(
            id,
            vec!["Bosque".into(), "Luna".into(), "Rio".into()],
            20,
            false,
        )
        .unwrap();
    assert!(vault
        .edit_login(id, "Otro".into(), "".into(), "".into())
        .is_err());
    assert!(vault
        .move_entry(id, "Otro".into(), "Grupo".into(), "General".into())
        .is_err());
    assert!(vault.pending_proposal().unwrap().is_some());
    vault.finish(false).unwrap();
    vault.save("organized.eyrax".into()).unwrap();
    vault.lock(false).unwrap();
    assert!(vault
        .move_entry(id, "Otro".into(), "Grupo".into(), "General".into())
        .is_err());
    vault.open("organized.eyrax".into(), master).unwrap();
    let entries = vault.summary().unwrap().entries;
    assert_eq!(entries[0].title, "Trabajo");
    assert_eq!(entries[0].username, "usuario");
    assert_eq!(entries[0].url, "https://office.invalid");
    assert_eq!(
        (
            &*entries[0].category,
            &*entries[0].group,
            &*entries[0].subgroup
        ),
        ("Trabajo", "Equipo", "Administración")
    );
    assert_eq!(vault.reveal(id).unwrap(), b"fictitious-unchanged-secret");
}
