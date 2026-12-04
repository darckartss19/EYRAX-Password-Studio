use eyrax_vault::{Error, Vault};
use std::fs;

const MASTER: &[u8] = b"master-sintetica-de-pruebas-123";
const REFERENCES: [&str; 3] = ["Bosque", "Luna", "Río"];

#[test]
fn generator_policy_persists_only_after_confirmation_and_is_per_entry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("policy.eyrax");
    let mut vault = Vault::demo(MASTER).unwrap();
    let other = vault.add_synthetic().unwrap();
    assert_eq!(vault.generator_policy(0).unwrap().length, 28);
    let cancelled = vault.propose_with_policy(0, REFERENCES, 20, false).unwrap();
    drop(cancelled);
    assert_eq!(vault.generator_policy(0).unwrap().length, 28);
    let proposal = vault.propose_with_policy(0, REFERENCES, 20, false).unwrap();
    vault.confirm(proposal).unwrap();
    assert_eq!(vault.generator_policy(0).unwrap().length, 20);
    assert!(!vault.generator_policy(0).unwrap().symbols);
    assert_eq!(vault.generator_policy(other).unwrap().length, 28);
    vault.save_new(&path).unwrap();
    let reopened = Vault::open(&path, MASTER).unwrap();
    let next = reopened.propose_for(0, REFERENCES).unwrap();
    assert_eq!(next.password().len(), 20);
    assert!(next
        .password()
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric()));
}

#[test]
fn password_history_is_encrypted_bounded_and_requires_confirmation() {
    use zeroize::Zeroizing;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.eyrax");
    let mut vault = Vault::demo(MASTER).unwrap();
    for index in 1..=22 {
        let proposal = vault
            .propose_replacement(0, Zeroizing::new(format!("ficticia-historica-{index}")))
            .unwrap();
        vault.confirm(proposal).unwrap();
    }
    let history: Vec<_> = vault
        .password_history(0)
        .unwrap()
        .map(|(revision, password)| (revision, password.to_owned()))
        .collect();
    assert_eq!(history.len(), 20);
    assert_eq!(history[0], (3, "ficticia-historica-2".into()));
    assert_eq!(history[19], (22, "ficticia-historica-21".into()));
    let discarded = vault.propose_history(0, 3).unwrap();
    drop(discarded);
    assert_eq!(vault.current_password(), "ficticia-historica-22");
    assert_eq!(vault.revision(), 22);
    vault.save_new(&path).unwrap();
    assert!(!fs::read(&path)
        .unwrap()
        .windows(b"ficticia-historica-21".len())
        .any(|part| part == b"ficticia-historica-21"));
    let mut reopened = Vault::open(&path, MASTER).unwrap();
    let proposal = reopened.propose_history(0, 3).unwrap();
    reopened.confirm(proposal).unwrap();
    assert_eq!(reopened.current_password(), "ficticia-historica-2");
    assert_eq!(
        reopened.password_history(0).unwrap().last().unwrap(),
        (23, "ficticia-historica-22")
    );
    assert!(reopened.propose_history(0, 1).is_err());
    reopened.remove_entry(0).unwrap();
    assert!(reopened.password_history(0).is_err());
    reopened.restore_entry(0).unwrap();
    assert_eq!(reopened.password_history(0).unwrap().count(), 20);
}

#[test]
fn trash_is_encrypted_persistent_and_restorable_without_reusing_ids() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("trash.eyrax");
    let mut vault = Vault::empty(MASTER).unwrap();
    let id = vault
        .add_login(
            "Ficticia en papelera",
            "demo",
            "https://example.invalid",
            "clave-ficticia-papelera",
        )
        .unwrap();
    let pending = vault.propose_for(id, REFERENCES).unwrap();
    vault.remove_entry(id).unwrap();
    assert_eq!(vault.entries().count(), 0);
    assert_eq!(vault.trash().next().unwrap().0, id);
    assert!(matches!(vault.confirm(pending), Err(Error::Stale)));
    assert!(matches!(vault.remove_entry(id), Err(Error::MissingEntry)));
    let newer = vault.add_synthetic().unwrap();
    assert!(newer > id);
    vault.save_new(&path).unwrap();
    let bytes = fs::read(&path).unwrap();
    assert!(!bytes
        .windows(b"clave-ficticia-papelera".len())
        .any(|part| part == b"clave-ficticia-papelera"));
    let mut reopened = Vault::open(&path, MASTER).unwrap();
    reopened.restore_entry(id).unwrap();
    assert_eq!(
        reopened.entries().map(|(id, _)| id).collect::<Vec<_>>(),
        [id, newer]
    );
    assert_eq!(
        reopened.entries().next().unwrap().1.password(),
        "clave-ficticia-papelera"
    );
    assert_eq!(reopened.trash().count(), 0);
    assert!(matches!(
        reopened.restore_entry(id),
        Err(Error::MissingEntry)
    ));
    reopened.remove_entry(id).unwrap();
    reopened.purge_entry(id).unwrap();
    assert!(matches!(
        reopened.restore_entry(id),
        Err(Error::MissingEntry)
    ));
}

#[test]
fn trash_counts_toward_capacity_until_explicit_purge() {
    let mut vault = Vault::demo(MASTER).unwrap();
    for _ in 1..128 {
        vault.add_synthetic().unwrap();
    }
    vault.remove_entry(0).unwrap();
    assert!(matches!(vault.add_synthetic(), Err(Error::EntryLimit)));
    vault.restore_entry(0).unwrap();
    vault.remove_entry(0).unwrap();
    vault.purge_entry(0).unwrap();
    vault.add_synthetic().unwrap();
}

#[test]
fn encrypted_recovery_and_sync_preserve_trash() {
    use eyrax_vault::sync_envelope::{generate_key, DownloadedOperation, OperationContext};
    let dir = tempfile::tempdir().unwrap();
    let mut sender = Vault::demo(MASTER).unwrap();
    let proposal = sender
        .propose_with_policy(0, REFERENCES, 20, false)
        .unwrap();
    let expected = proposal.password().to_owned();
    sender.confirm(proposal).unwrap();
    sender.remove_entry(0).unwrap();
    let backup = dir.path().join("recovery.eyrax");
    sender
        .save_recovery_copy(&backup, b"independent-fictitious-recovery")
        .unwrap();
    let mut recovered = Vault::open(&backup, b"independent-fictitious-recovery").unwrap();
    recovered.restore_entry(0).unwrap();
    assert_eq!(recovered.current_password(), expected);
    assert_eq!(recovered.generator_policy(0).unwrap().length, 20);
    assert_eq!(
        recovered.password_history(0).unwrap().next().unwrap().1,
        "EYRAX-SINTETICA-INICIAL"
    );
    let key = generate_key().unwrap();
    let context = OperationContext {
        vault_id: [1; 16],
        device_id: [2; 16],
        operation_id: [3; 16],
        base_revision: 0,
    };
    let envelope = sender.seal_sync_snapshot(&key, &context).unwrap();
    let page = [DownloadedOperation {
        context,
        revision: 1,
        envelope: &envelope,
    }];
    let mut receiver = Vault::empty(MASTER).unwrap();
    let destination = dir.path().join("received.eyrax");
    receiver
        .apply_sync_page(&key, [1; 16], (0, 0), &page, &destination)
        .unwrap();
    assert_eq!(receiver.entries().count(), 0);
    let mut reopened = Vault::open(&destination, MASTER).unwrap();
    reopened.restore_entry(0).unwrap();
    assert_eq!(reopened.current_password(), expected);
    assert!(!reopened.generator_policy(0).unwrap().symbols);
    assert_eq!(
        reopened.password_history(0).unwrap().next().unwrap().1,
        "EYRAX-SINTETICA-INICIAL"
    );
}

#[test]
fn generator_respects_length_and_character_policy_before_confirmation() {
    let mut vault = Vault::demo(MASTER).unwrap();
    let previous = vault.current_password().to_owned();
    let no_symbols = vault.propose_with_policy(0, REFERENCES, 20, false).unwrap();
    assert_eq!(no_symbols.password().len(), 20);
    assert!(no_symbols
        .password()
        .bytes()
        .all(|ch| ch.is_ascii_alphanumeric()));
    assert!(no_symbols.password().starts_with("BLR"));
    assert_eq!(vault.current_password(), previous);
    let symbols = vault.propose_with_policy(0, REFERENCES, 64, true).unwrap();
    assert_eq!(symbols.password().len(), 64);
    assert!(symbols.password().starts_with("BLR-"));
    assert!(matches!(
        vault.propose_with_policy(0, REFERENCES, 19, false),
        Err(Error::PasswordLength)
    ));
    let expected = no_symbols.password().to_owned();
    vault.confirm(no_symbols).unwrap();
    assert_eq!(vault.current_password(), expected);
    assert!(matches!(vault.confirm(symbols), Err(Error::Stale)));
}

#[test]
fn exposure_audit_reports_only_matching_ids_and_preserves_vault() {
    use sha1::{Digest, Sha1};
    let mut vault = Vault::empty(MASTER).unwrap();
    let first = vault
        .add_login("Primera", "", "", "ficticia-expuesta")
        .unwrap();
    let second = vault
        .add_login("Segunda", "", "", "ficticia-expuesta")
        .unwrap();
    vault
        .add_login("Tercera", "", "", "ficticia-distinta")
        .unwrap();
    let exposed = data_encoding::HEXUPPER.encode(&Sha1::digest(b"ficticia-expuesta"));
    let unrelated = data_encoding::HEXLOWER.encode(&Sha1::digest(b"ficticia-ajena"));
    let corpus = format!("{unrelated}:10\r\n{exposed}:0\n{exposed}:2\n{exposed}:3");
    assert_eq!(
        vault.audit_exposure(corpus.as_bytes()).unwrap(),
        [first, second]
    );
    assert!(vault.audit_exposure(b"fila-invalida".as_slice()).is_err());
    assert_eq!(vault.revision(), 3);
}

#[test]
fn recovery_copy_uses_independent_key_and_preserves_entries() {
    let folder = tempfile::tempdir().unwrap();
    let backup = folder.path().join("backup.eyrax");
    let recovery = b"recovery-test-key-only";
    let mut vault = Vault::demo(MASTER).unwrap();
    vault.add_synthetic().unwrap();
    vault.save_recovery_copy(&backup, recovery).unwrap();
    assert!(matches!(
        Vault::open(&backup, MASTER),
        Err(Error::Authentication)
    ));
    let restored = Vault::open(&backup, recovery).unwrap();
    assert_eq!(restored.revision(), vault.revision());
    assert!(restored
        .entries()
        .map(|(id, entry)| (id, entry.password()))
        .eq(vault.entries().map(|(id, entry)| (id, entry.password()))));
    assert!(
        matches!(vault.save_recovery_copy(&backup, recovery), Err(Error::Storage(e)) if e.kind() == std::io::ErrorKind::AlreadyExists)
    );
}

#[test]
fn persists_multiple_entries_and_confirms_only_the_selected_entry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("multi.eyrax");
    let mut vault = Vault::demo(MASTER).unwrap();
    let id = vault.add_synthetic().unwrap();
    let stale = vault.propose_for(id, REFERENCES).unwrap();
    assert!(matches!(
        vault.move_entry(id, ["", "Equipo", "Prueba"]),
        Err(Error::InvalidLocation)
    ));
    assert_eq!(vault.revision(), 1);
    vault
        .move_entry(id, ["Trabajo", "Equipo", "Prueba"])
        .unwrap();
    assert!(matches!(vault.confirm(stale), Err(Error::Stale)));
    let proposal = vault.propose_for(id, REFERENCES).unwrap();
    let expected = proposal.password().to_owned();
    vault.confirm(proposal).unwrap();
    vault.save_new(&path).unwrap();
    let mut reopened = Vault::open(&path, MASTER).unwrap();
    assert_eq!(reopened.revision(), 3);
    assert_eq!(reopened.current_password(), "EYRAX-SINTETICA-INICIAL");
    let (_, entry) = reopened.entries().find(|(key, _)| *key == id).unwrap();
    assert_eq!(entry.category, "Trabajo");
    assert_eq!(entry.password(), expected);
    reopened.remove_entry(id).unwrap();
    assert!(matches!(
        reopened.propose_for(id, REFERENCES),
        Err(Error::MissingEntry)
    ));
    assert!(reopened.add_synthetic().unwrap() > id);
}

#[test]
fn round_trip_hides_secret_and_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.eyrax");
    Vault::demo(MASTER).unwrap().save_new(&path).unwrap();
    let raw = fs::read(&path).unwrap();
    for value in [
        "EYRAX-SINTETICA-INICIAL",
        "demo@example.invalid",
        "Personal",
        "Demostración",
    ] {
        assert!(!raw
            .windows(value.len())
            .any(|window| window == value.as_bytes()));
    }
    let vault = Vault::open(&path, MASTER).unwrap();
    assert_eq!(vault.current_password(), "EYRAX-SINTETICA-INICIAL");
    assert_eq!(vault.revision(), 0);
}

#[test]
fn rejects_wrong_password_and_tampering() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.eyrax");
    Vault::demo(MASTER).unwrap().save_new(&path).unwrap();
    assert!(matches!(
        Vault::open(&path, b"otra-master-ficticia"),
        Err(Error::Authentication)
    ));
    let original = fs::read(&path).unwrap();
    for offset in [8, 24, 40, 64, 112, original.len() - 1] {
        let mut altered = original.clone();
        altered[offset] ^= 1;
        fs::write(&path, altered).unwrap();
        assert!(matches!(
            Vault::open(&path, MASTER),
            Err(Error::Authentication)
        ));
    }
}

#[test]
fn rejects_unknown_version_truncation_and_oversize() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.eyrax");
    Vault::demo(MASTER).unwrap().save_new(&path).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    bytes[6] = b'9';
    for invalid in [&bytes[..], &bytes[..7], &vec![0; 1024 * 1024 + 1][..]] {
        fs::write(&path, invalid).unwrap();
        assert!(matches!(Vault::open(&path, MASTER), Err(Error::Format)));
    }
}

#[test]
fn random_nonces_and_existing_snapshot_is_preserved() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.eyrax");
    let second = dir.path().join("second.eyrax");
    let vault = Vault::demo(MASTER).unwrap();
    vault.save_new(&first).unwrap();
    let original = fs::read(&first).unwrap();
    vault.save_new(&second).unwrap();
    let other = fs::read(&second).unwrap();
    assert_eq!(&original[..112], &other[..112]);
    assert_ne!(&original[112..136], &other[112..136]);
    assert!(
        matches!(vault.save_new(&first), Err(Error::Storage(err)) if err.kind() == std::io::ErrorKind::AlreadyExists)
    );
    assert_eq!(fs::read(first).unwrap(), original);
}

#[test]
fn proposal_requires_confirmation_and_survives_reopen_only_after_save() {
    let dir = tempfile::tempdir().unwrap();
    let before = dir.path().join("before.eyrax");
    let after = dir.path().join("after.eyrax");
    let mut vault = Vault::demo(MASTER).unwrap();
    let discarded = vault.propose(REFERENCES).unwrap();
    let proposal = vault.propose(REFERENCES).unwrap();
    assert_eq!(proposal.password().len(), 28);
    assert!(proposal.password().starts_with("BLR-"));
    assert_ne!(proposal.password(), discarded.password());
    drop(discarded);
    vault.save_new(&before).unwrap();
    assert_eq!(
        Vault::open(&before, MASTER).unwrap().current_password(),
        "EYRAX-SINTETICA-INICIAL"
    );
    let stale = vault.propose(REFERENCES).unwrap();
    vault.confirm(proposal).unwrap();
    assert!(matches!(vault.confirm(stale), Err(Error::Stale)));
    vault.save_new(&after).unwrap();
    let reopened = Vault::open(&after, MASTER).unwrap();
    assert_eq!(reopened.revision(), 1);
    assert_eq!(reopened.current_password(), vault.current_password());
}

#[test]
fn rejects_proposal_from_another_session_of_the_same_vault() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.eyrax");
    let vault = Vault::demo(MASTER).unwrap();
    vault.save_new(&path).unwrap();
    let mut other = Vault::open(&path, MASTER).unwrap();
    assert!(matches!(
        other.confirm(vault.propose(REFERENCES).unwrap()),
        Err(Error::Stale)
    ));
    assert_eq!(other.revision(), 0);
    assert!(matches!(
        other.propose(["", "Luna", "Río"]),
        Err(Error::References)
    ));
}
#[test]
fn memory_snapshots_use_fresh_nonces_and_authenticate_before_opening() {
    let master = b"fictitious-memory-master";
    let mut vault = eyrax_vault::Vault::empty(master).unwrap();
    vault
        .add_login("Memoria", "", "", "fictitious-memory-password")
        .unwrap();
    let first = vault.encrypted_snapshot().unwrap();
    let mut second = vault.encrypted_snapshot().unwrap();
    assert_ne!(first, second);
    assert!(!first
        .windows(b"fictitious-memory-password".len())
        .any(|bytes| bytes == b"fictitious-memory-password"));
    let restored = eyrax_vault::Vault::open_snapshot(&first, master).unwrap();
    assert_eq!(restored.revision(), vault.revision());
    assert!(eyrax_vault::Vault::open_snapshot(&first, b"incorrect-fictitious-master").is_err());
    let end = second.len() - 1;
    second[end] ^= 1;
    assert!(eyrax_vault::Vault::open_snapshot(&second, master).is_err());
    assert!(eyrax_vault::Vault::open_snapshot(&vec![0; 1024 * 1024 + 1], master).is_err());
}
