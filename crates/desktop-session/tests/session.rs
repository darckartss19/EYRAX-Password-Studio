use eyrax_desktop_session::{Session, SessionError};

const MASTER: &[u8] = b"fictitious-desktop-master";

#[test]
fn totp_uri_review_does_not_mutate_and_configuration_requires_approval() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(&folder.path().join("initial.eyrax"), MASTER)
        .unwrap();
    let id = session
        .add_login(
            "Synthetic URI",
            "alice",
            "https://example.invalid",
            "synthetic-password",
        )
        .unwrap();
    let uri = "otpauth://totp/Example%3Aalice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example&digits=6";
    let before = session.summary().unwrap().revision;
    let review = session.review_totp_uri(id, uri).unwrap();
    assert_eq!(review.account, "alice");
    assert_eq!(review.issuer, "Example");
    assert_eq!(review.period, 30);
    assert_eq!(session.summary().unwrap().revision, before);
    assert!(session.totp_at(id, 59).is_err());
    assert!(session.configure_totp_uri(id, uri, false).is_err());
    assert!(session
        .configure_totp_uri(id, "invalid-secret-do-not-reflect", true)
        .is_err());
    assert_eq!(session.summary().unwrap().revision, before);
    session.configure_totp_uri(id, uri, true).unwrap();
    assert_eq!(session.totp_at(id, 59).unwrap().value.as_str(), "287082");
    let saved = folder.path().join("saved.eyrax");
    session.save(&saved).unwrap();
    session.lock(false).unwrap();
    session.open(&saved, MASTER).unwrap();
    assert_eq!(session.totp_at(id, 59).unwrap().value.as_str(), "287082");
    assert!(session.review_totp_uri(id + 100, uri).is_err());
    session.lock(false).unwrap();
    assert!(session.review_totp_uri(id, uri).is_err());
}

#[test]
fn explicit_background_protection_preserves_proposal_until_manual_decision() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(&folder.path().join("initial.eyrax"), MASTER)
        .unwrap();
    let id = session
        .add_login("Ficticia", "", "", "fictitious-original")
        .unwrap();
    session.replace(id, "fictitious-proposed").unwrap();
    session.suspend_preserving_proposal().unwrap();
    assert!(session.finish(true).is_err());
    assert!(session.resume(b"incorrect-fictitious-master").is_err());
    assert!(session.is_suspended());
    session.resume(MASTER).unwrap();
    assert_eq!(session.reveal(id).unwrap().as_str(), "fictitious-original");
    session.finish(true).unwrap();
    assert_eq!(session.reveal(id).unwrap().as_str(), "fictitious-proposed");
    session.replace(id, "fictitious-cancelled").unwrap();
    session.suspend_preserving_proposal().unwrap();
    session.resume(MASTER).unwrap();
    session.finish(false).unwrap();
    assert_eq!(session.reveal(id).unwrap().as_str(), "fictitious-proposed");
    session.replace(id, "fictitious-forgotten").unwrap();
    session.suspend_preserving_proposal().unwrap();
    session.lock(true).unwrap();
    assert!(session.resume(MASTER).is_err());
    assert!(session.finish(true).is_err());
}

#[test]
fn comparisons_require_a_related_authenticated_copy_without_changing_session() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    let source = folder.path().join("copy.eyrax");
    assert!(session.compare_snapshot(&source, MASTER).is_err());
    session
        .create(&folder.path().join("initial.eyrax"), MASTER)
        .unwrap();
    let before = serde_json::to_value(session.summary().unwrap()).unwrap();
    assert!(matches!(
        session.compare_snapshot(&source, MASTER),
        Err(SessionError::NoSyncCheckpoint)
    ));
    assert_eq!(
        before,
        serde_json::to_value(session.summary().unwrap()).unwrap()
    );
}

#[test]
fn idle_without_a_vault_expires_once_without_creating_a_resumable_session() {
    use std::time::{Duration, Instant};
    let mut session = Session::default();
    let now = Instant::now();
    session.record_activity(now);
    assert!(session
        .expire_idle(now + Duration::from_secs(300), Duration::from_secs(300))
        .unwrap());
    assert!(session.take_privacy_expired());
    assert!(!session.take_privacy_expired());
    assert!(!session.is_suspended());
    assert!(!session.has_unsaved_changes());
    assert!(session.resume(MASTER).is_err());
    assert!(!session
        .expire_idle(now + Duration::from_secs(600), Duration::from_secs(300))
        .unwrap());
    session.record_activity(now + Duration::from_secs(601));
    assert!(!session
        .expire_idle(now + Duration::from_secs(899), Duration::from_secs(300))
        .unwrap());
}

#[test]
fn idle_suspension_preserves_dirty_data_requires_master_and_discards_proposals() {
    use std::time::{Duration, Instant};
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(&folder.path().join("initial.eyrax"), MASTER)
        .unwrap();
    let id = session
        .add_login("Pendiente", "", "", "fictitious-unsaved")
        .unwrap();
    session.replace(id, "fictitious-proposed").unwrap();
    let now = Instant::now();
    session.record_activity(now);
    assert!(!session
        .expire_idle(now + Duration::from_secs(299), Duration::from_secs(300))
        .unwrap());
    assert!(session
        .expire_idle(now + Duration::from_secs(300), Duration::from_secs(300))
        .unwrap());
    assert!(session.is_suspended());
    assert!(session.summary().is_err());
    assert!(session.reveal(id).is_err());
    assert!(session.resume(b"incorrect-fictitious-master").is_err());
    assert!(session.is_suspended());
    assert!(session
        .create(&folder.path().join("other.eyrax"), MASTER)
        .is_err());
    assert!(session
        .import_json(
            &folder.path().join("none.json"),
            &folder.path().join("other.eyrax"),
            MASTER
        )
        .is_err());
    session.resume(MASTER).unwrap();
    assert!(session.summary().unwrap().dirty);
    assert_eq!(session.reveal(id).unwrap().as_str(), "fictitious-unsaved");
    assert!(matches!(
        session.finish(true),
        Err(SessionError::NoProposal)
    ));
    session.suspend().unwrap();
    assert!(session.lock(false).is_err());
    session.lock(true).unwrap();
    assert!(!session.is_suspended());
    assert!(session.resume(MASTER).is_err());
}

#[test]
fn import_is_atomic_preserves_existing_session_on_failure_and_adopts_new_vault() {
    let folder = tempfile::tempdir().unwrap();
    let original = folder.path().join("original.eyrax");
    let current = folder.path().join("current.eyrax");
    let source = folder.path().join("source.json");
    let destination = folder.path().join("imported.eyrax");
    let mut session = Session::default();
    session.create(&original, MASTER).unwrap();
    session
        .add_login("Existente", "", "", "ficticia-original")
        .unwrap();
    let json=br#"{"encrypted":false,"items":[{"type":1,"name":"Importada","login":{"username":"demo","password":"ficticia-importada","totp":"GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"}},{"type":2,"name":"Nota","login":null}]}"#;
    std::fs::write(&source, json).unwrap();
    let new_master = b"fictitious-new-import-master";
    assert!(session
        .import_json(&source, &destination, new_master)
        .is_err());
    assert!(!destination.exists());
    session.save(&current).unwrap();
    std::fs::write(&source, b"invalid-json").unwrap();
    assert!(session
        .import_json(&source, &destination, new_master)
        .is_err());
    assert_eq!(session.summary().unwrap().entries[0].title, "Existente");
    assert!(!destination.exists());
    std::fs::write(&source, json).unwrap();
    std::fs::write(&destination, b"existing-file").unwrap();
    assert!(session
        .import_json(&source, &destination, new_master)
        .is_err());
    assert_eq!(std::fs::read(&destination).unwrap(), b"existing-file");
    let valid = folder.path().join("valid-import.eyrax");
    let report = session.import_json(&source, &valid, new_master).unwrap();
    assert_eq!(
        (report.imported, report.skipped, report.totp_imported),
        (1, 1, 1)
    );
    assert_eq!(session.summary().unwrap().entries[0].title, "Importada");
    assert!(session.summary().unwrap().entries[0].totp);
    assert!(!session.summary().unwrap().dirty);
    assert_eq!(std::fs::read(&source).unwrap(), json);
    session.lock(false).unwrap();
    assert!(session.open(&valid, MASTER).is_err());
    session.open(&current, MASTER).unwrap();
    assert_eq!(session.summary().unwrap().entries[0].title, "Existente");
}

#[test]
fn sharing_is_isolated_read_only_and_does_not_adopt_a_vault() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("initial.eyrax");
    let path = folder.path().join("entry.eyrax-share");
    let mut owner = Session::default();
    owner.create(&source, MASTER).unwrap();
    let id = owner
        .add_login(
            "Compartida",
            "demo",
            "https://example.invalid",
            "clave-ficticia-inicial",
        )
        .unwrap();
    owner
        .add_login("Privada", "otro", "", "clave-ficticia-ajena")
        .unwrap();
    owner.replace(id, "clave-ficticia-vigente").unwrap();
    owner.finish(true).unwrap();
    owner
        .configure_totp(
            id,
            "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
            eyrax_desktop_session::Algorithm::Sha1,
            eyrax_desktop_session::Digits::Six,
            eyrax_desktop_session::Period::Seconds30,
        )
        .unwrap();
    let before = owner.summary().unwrap().revision;
    let code = owner.export_share(id, &path).unwrap();
    assert_eq!(code.len(), 64);
    let bytes = std::fs::read(&path).unwrap();
    assert!(owner.export_share(id, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let mut recipient = Session::default();
    let shared = Session::read_share(&path, &code.to_ascii_lowercase()).unwrap();
    assert_eq!(shared.password, "clave-ficticia-vigente");
    let value = serde_json::to_value(&shared).unwrap();
    assert_eq!(value.as_object().unwrap().len(), 4);
    assert!(!value.to_string().contains("clave-ficticia-ajena"));
    assert!(!value.to_string().contains("clave-ficticia-inicial"));
    assert!(!value
        .to_string()
        .contains("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"));
    let raw_code = data_encoding::HEXUPPER.decode(code.as_bytes()).unwrap();
    let mut editable = Session::default();
    assert!(editable.open(&path, &raw_code).is_err());
    assert!(editable.summary().is_err());
    assert!(recipient.summary().is_err());
    assert!(recipient
        .add_login("No permitida", "", "", "ficticia")
        .is_err());
    assert_eq!(owner.summary().unwrap().revision, before);
    assert!(owner.summary().unwrap().dirty);
    assert!(Session::read_share(&path, "invalid").is_err());
    assert!(Session::read_share(&path, &"0".repeat(64)).is_err());
    let mut corrupt = bytes;
    *corrupt.last_mut().unwrap() ^= 1;
    std::fs::write(&path, corrupt).unwrap();
    assert!(Session::read_share(&path, &code).is_err());
    owner.lock(true).unwrap();
    assert!(owner.open(&path, code.as_bytes()).is_err());
    assert!(owner
        .export_share(id, &folder.path().join("locked.eyrax-share"))
        .is_err());
}

#[test]
fn audits_are_read_only_and_return_no_passwords_or_hashes() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("initial.eyrax");
    let corpus = folder.path().join("corpus.txt");
    let hash = "5BAA61E4C9B93F3F0682250B6CF8331B7EE68FD8";
    std::fs::write(&corpus, format!("{hash}:7\n")).unwrap();
    let mut session = Session::default();
    session.create(&source, MASTER).unwrap();
    let one = session.add_login("Primera", "", "", "password").unwrap();
    let two = session.add_login("Segunda", "", "", "password").unwrap();
    session
        .add_login("Tercera", "", "", "ficticia-distinta-larga")
        .unwrap();
    let before = session.summary().unwrap().revision;
    let findings = session.audit().unwrap();
    assert_eq!(findings.len(), 2);
    assert!(findings
        .iter()
        .all(|row| row.short && row.reused && !row.exposed));
    let exposed = session.audit_exposure(&corpus).unwrap();
    assert_eq!(
        exposed.iter().map(|row| row.id).collect::<Vec<_>>(),
        [one, two]
    );
    assert!(exposed.iter().all(|row| row.exposed));
    let json = serde_json::to_string(&exposed).unwrap();
    assert!(!json.contains("password"));
    assert!(!json.contains(hash));
    assert_eq!(session.summary().unwrap().revision, before);
    assert_eq!(
        std::fs::read_to_string(&corpus).unwrap(),
        format!("{hash}:7\n")
    );
    std::fs::write(&corpus, format!("{hash}:7\nfila-invalida\n")).unwrap();
    assert!(session.audit_exposure(&corpus).is_err());
    assert_eq!(session.summary().unwrap().revision, before);
    session.lock(true).unwrap();
    assert!(session.audit().is_err());
    assert!(session.audit_exposure(&corpus).is_err());
}

#[test]
fn totp_configuration_is_encrypted_and_codes_do_not_mutate_revision() {
    use eyrax_desktop_session::{Algorithm, Digits, Period};
    let folder = tempfile::tempdir().unwrap();
    let initial = folder.path().join("initial.eyrax");
    let saved = folder.path().join("totp.eyrax");
    let mut session = Session::default();
    session.create(&initial, MASTER).unwrap();
    let id = session
        .add_login("TOTP ficticio", "", "", "clave-ficticia-totp")
        .unwrap();
    let seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    assert!(!session.summary().unwrap().entries[0].totp);
    let before = session.summary().unwrap().revision;
    assert!(session
        .configure_totp(
            id,
            "INVALID",
            Algorithm::Sha1,
            Digits::Eight,
            Period::Seconds30
        )
        .is_err());
    assert_eq!(session.summary().unwrap().revision, before);
    session
        .configure_totp(id, seed, Algorithm::Sha1, Digits::Eight, Period::Seconds30)
        .unwrap();
    assert!(session.summary().unwrap().entries[0].totp);
    let revision = session.summary().unwrap().revision;
    let code = session.totp_at(id, 59).unwrap();
    assert_eq!(code.value.as_str(), "94287082");
    assert_eq!(code.seconds_remaining, 1);
    assert_eq!(session.summary().unwrap().revision, revision);
    assert!(!serde_json::to_string(&session.summary().unwrap())
        .unwrap()
        .contains(seed));
    session.save(&saved).unwrap();
    session.lock(false).unwrap();
    assert!(session.totp_at(id, 59).is_err());
    session.open(&saved, MASTER).unwrap();
    assert_eq!(session.totp_at(id, 59).unwrap().value.as_str(), "94287082");
    session.remove_totp(id).unwrap();
    assert!(!session.summary().unwrap().entries[0].totp);
    assert!(session.totp_at(id, 59).is_err());
}

#[test]
fn manual_and_historical_passwords_need_confirmation_and_survive_save() {
    let folder = tempfile::tempdir().unwrap();
    let initial = folder.path().join("initial.eyrax");
    let saved = folder.path().join("history.eyrax");
    let mut session = Session::default();
    session.create(&initial, MASTER).unwrap();
    let id = session
        .add_login("Ficticia", "", "", "clave-ficticia-original")
        .unwrap();
    assert!(session.history(id).unwrap().is_empty());
    session.replace(id, "clave-ficticia-nueva").unwrap();
    session.finish(false).unwrap();
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "clave-ficticia-original"
    );
    assert!(session.history(id).unwrap().is_empty());
    session.replace(id, "clave-ficticia-nueva").unwrap();
    session.finish(true).unwrap();
    let revisions = session.history(id).unwrap();
    assert_eq!(revisions.len(), 1);
    session.propose_history(id, revisions[0]).unwrap();
    session.finish(false).unwrap();
    assert_eq!(session.reveal(id).unwrap().as_str(), "clave-ficticia-nueva");
    session.propose_history(id, revisions[0]).unwrap();
    session.finish(true).unwrap();
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "clave-ficticia-original"
    );
    assert_eq!(session.history(id).unwrap().len(), 2);
    assert!(session.propose_history(id, 999).is_err());
    session.save(&saved).unwrap();
    session.lock(false).unwrap();
    assert!(session.history(id).is_err());
    session.open(&saved, MASTER).unwrap();
    assert_eq!(session.history(id).unwrap().len(), 2);
}

#[test]
fn recovery_uses_independent_phrase_and_adopts_only_verified_new_file() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source.eyrax");
    let backup = folder.path().join("backup.eyrax");
    let restored = folder.path().join("restored.eyrax");
    let recovery = b"independent-fictitious-recovery";
    let new_master = b"new-fictitious-master";
    let mut session = Session::default();
    session.create(&source, MASTER).unwrap();
    let id = session
        .add_login(
            "Respaldo ficticio",
            "demo",
            "https://example.invalid",
            "ficticia-respaldo-secreta",
        )
        .unwrap();
    let revision = session.summary().unwrap().revision;
    session.export_backup(&backup, recovery).unwrap();
    assert!(session.summary().unwrap().dirty);
    assert_eq!(session.summary().unwrap().revision, revision);
    let bytes = std::fs::read(&backup).unwrap();
    assert!(session.export_backup(&backup, recovery).is_err());
    assert_eq!(std::fs::read(&backup).unwrap(), bytes);
    assert!(Session::verify_backup(&backup, MASTER).is_err());
    Session::verify_backup(&backup, recovery).unwrap();
    assert!(session
        .restore_backup(&backup, &restored, recovery, new_master)
        .is_err());
    assert!(!restored.exists());
    session.lock(true).unwrap();
    assert!(session
        .restore_backup(
            &backup,
            &restored,
            b"incorrect-fictitious-recovery",
            new_master
        )
        .is_err());
    assert!(!restored.exists());
    assert!(session.summary().is_err());
    std::fs::write(&restored, b"existing-file").unwrap();
    assert!(session
        .restore_backup(&backup, &restored, recovery, new_master)
        .is_err());
    assert_eq!(std::fs::read(&restored).unwrap(), b"existing-file");
    let valid = folder.path().join("valid.eyrax");
    session
        .restore_backup(&backup, &valid, recovery, new_master)
        .unwrap();
    assert!(!session.summary().unwrap().dirty);
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "ficticia-respaldo-secreta"
    );
    session.lock(false).unwrap();
    assert!(session.open(&valid, recovery).is_err());
    session.open(&valid, new_master).unwrap();
    let mut corrupt = bytes;
    *corrupt.last_mut().unwrap() ^= 1;
    let bad = folder.path().join("bad.eyrax");
    std::fs::write(&bad, corrupt).unwrap();
    assert!(Session::verify_backup(&bad, recovery).is_err());
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "ficticia-respaldo-secreta"
    );
}

#[test]
fn editing_organization_and_trash_preserve_secret_and_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let initial = dir.path().join("initial.eyrax");
    let saved = dir.path().join("trash.eyrax");
    let mut session = Session::default();
    session.create(&initial, MASTER).unwrap();
    let id = session
        .add_login(
            "Primera",
            "usuario",
            "https://example.invalid",
            "ficticia-secreta-preservada",
        )
        .unwrap();
    session
        .propose(id, ["Bosque", "Luna", "Rio"], 20, false)
        .unwrap();
    session
        .edit(
            id,
            [
                "Corregida",
                "nuevo-usuario",
                "https://example.invalid/login",
            ],
        )
        .unwrap();
    assert!(matches!(
        session.finish(true),
        Err(SessionError::NoProposal)
    ));
    let before = session.summary().unwrap().revision;
    assert!(session.move_entry(id, ["", "Trabajo", "General"]).is_err());
    assert_eq!(session.summary().unwrap().revision, before);
    session
        .move_entry(id, ["Trabajo", "Cuentas", "Laboratorio"])
        .unwrap();
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "ficticia-secreta-preservada"
    );
    session.remove(id).unwrap();
    let summary = session.summary().unwrap();
    assert!(summary.entries.is_empty());
    assert_eq!(summary.trash[0].id, id);
    let json = serde_json::to_string(&summary).unwrap();
    assert!(!json.contains("ficticia-secreta-preservada"));
    assert!(session.reveal(id).is_err());
    assert!(session.edit(id, ["No", "", " "]).is_err());
    session.save(&saved).unwrap();
    session.lock(false).unwrap();
    assert!(session.restore(id).is_err());
    session.open(&saved, MASTER).unwrap();
    session.restore(id).unwrap();
    let summary = session.summary().unwrap();
    assert!(summary.trash.is_empty());
    assert_eq!(summary.entries[0].title, "Corregida");
    assert_eq!(
        summary.entries[0].location,
        ["Trabajo", "Cuentas", "Laboratorio"]
    );
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "ficticia-secreta-preservada"
    );
}

#[test]
fn lifecycle_preserves_files_and_requires_explicit_discard() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("initial.eyrax");
    let saved = dir.path().join("saved.eyrax");
    let mut session = Session::default();
    assert!(matches!(session.summary(), Err(SessionError::Locked)));
    session.create(&first, MASTER).unwrap();
    let before = std::fs::read(&first).unwrap();
    let id = session
        .add_login(
            "Cuenta ficticia",
            "demo",
            "https://example.invalid",
            "clave-ficticia-vigente",
        )
        .unwrap();
    assert!(matches!(session.lock(false), Err(SessionError::Unsaved)));
    assert!(session.open(&first, MASTER).is_err());
    assert!(session.save(&first).is_err());
    assert_eq!(std::fs::read(&first).unwrap(), before);
    let json = serde_json::to_string(&session.summary().unwrap()).unwrap();
    assert!(!json.contains("clave-ficticia-vigente"));
    assert_eq!(
        session.reveal(id).unwrap().as_str(),
        "clave-ficticia-vigente"
    );
    session.save(&saved).unwrap();
    session.lock(false).unwrap();
    assert!(session.reveal(id).is_err());
    assert!(session.open(&saved, b"wrong-fictitious-master").is_err());
    assert!(session.summary().is_err());
    session.open(&saved, MASTER).unwrap();
    assert_eq!(session.summary().unwrap().entries.len(), 1);
}

#[test]
fn proposals_are_discarded_on_lock_and_only_confirmation_changes_password() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("initial.eyrax");
    let mut session = Session::default();
    session.create(&path, MASTER).unwrap();
    let id = session
        .add_login("Ficticia", "", "", "original-ficticia")
        .unwrap();
    session
        .propose(id, ["Bosque", "Luna", "Rio"], 20, false)
        .unwrap();
    session.finish(false).unwrap();
    assert_eq!(session.reveal(id).unwrap().as_str(), "original-ficticia");
    let proposed = session
        .propose(id, ["Bosque", "Luna", "Rio"], 20, false)
        .unwrap();
    session.finish(true).unwrap();
    assert_eq!(session.reveal(id).unwrap().as_str(), proposed.as_str());
    session
        .propose(id, ["Bosque", "Luna", "Rio"], 20, false)
        .unwrap();
    session.lock(true).unwrap();
    assert!(session.finish(true).is_err());
}
