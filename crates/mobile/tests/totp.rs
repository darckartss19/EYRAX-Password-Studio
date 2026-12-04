use eyrax_mobile::MobileVault;
const SEED: &[u8] = b"GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

fn setup() -> (tempfile::TempDir, MobileVault, u64) {
    let folder = tempfile::tempdir().unwrap();
    let vault = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
    vault
        .create("initial.eyrax".into(), b"fictitious-totp-master".to_vec())
        .unwrap();
    let id = vault
        .add_login(
            "TOTP ficticio".into(),
            "demo".into(),
            "https://example.invalid".into(),
            b"fictitious-password".to_vec(),
        )
        .unwrap();
    (folder, vault, id)
}

#[test]
fn mobile_totp_matches_rfc_vectors_digits_and_configurable_periods() {
    let (_folder, vault, id) = setup();
    let cases = [
        ("SHA1", SEED, ["94287082", "07081804", "14050471", "89005924", "69279037", "65353130"]),
        ("SHA256", b"GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZA".as_slice(), ["46119246", "68084774", "67062674", "91819424", "90698825", "77737706"]),
        ("SHA512", b"GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNA".as_slice(), ["90693936", "25091201", "99943326", "93441116", "38618901", "47863826"]),
    ];
    for (algorithm, seed, expected) in cases {
        vault
            .configure_totp(id, seed.to_vec(), algorithm.into(), 8, 30, true)
            .unwrap();
        let revision = vault.summary().unwrap().revision;
        for (index, timestamp) in [
            59,
            1111111109,
            1111111111,
            1234567890,
            2000000000,
            20000000000,
        ]
        .into_iter()
        .enumerate()
        {
            let code = vault.totp_at(id, timestamp).unwrap();
            assert_eq!(code.value, expected[index].as_bytes());
            assert_eq!(code.generated_at, timestamp);
            assert_eq!(code.seconds_remaining, 30 - timestamp % 30);
        }
        assert_eq!(vault.summary().unwrap().revision, revision);
    }
    for (period, timestamp) in [(15, 29), (30, 59), (60, 119)] {
        vault
            .configure_totp(id, SEED.to_vec(), "SHA1".into(), 6, period, true)
            .unwrap();
        let code = vault.totp_at(id, timestamp).unwrap();
        assert_eq!(code.value, b"287082");
        assert_eq!(code.seconds_remaining, 1);
        assert_eq!(
            vault.totp_at(id, timestamp + 1).unwrap().seconds_remaining,
            u64::from(period)
        );
    }
}

#[test]
fn totp_is_encrypted_survives_recovery_and_requires_explicit_removal() {
    let (folder, vault, id) = setup();
    vault
        .configure_totp(id, SEED.to_vec(), "SHA1".into(), 8, 30, true)
        .unwrap();
    vault.save("configured.eyrax".into()).unwrap();
    let original = std::fs::read(folder.path().join("configured.eyrax")).unwrap();
    assert!(!original.windows(SEED.len()).any(|part| part == SEED));
    assert!(!original
        .windows(20)
        .any(|part| part == b"12345678901234567890"));
    assert!(vault.summary().unwrap().entries[0].totp);
    assert!(!format!("{:?}", vault.summary().unwrap()).contains(std::str::from_utf8(SEED).unwrap()));
    let revision = vault.summary().unwrap().revision;
    assert_eq!(vault.totp_at(id, 59).unwrap().value, b"94287082");
    assert_eq!(vault.summary().unwrap().revision, revision);
    assert!(!vault.summary().unwrap().dirty);
    assert!(vault.remove_totp(id, false).is_err());
    assert_eq!(vault.summary().unwrap().revision, revision);
    let recovery = b"independent-fictitious-totp-recovery".to_vec();
    let backup = vault.export_backup(recovery.clone()).unwrap();
    vault.lock(true).unwrap();
    vault
        .restore_backup(
            backup,
            "restored.eyrax".into(),
            recovery,
            b"new-fictitious-totp-master".to_vec(),
        )
        .unwrap();
    assert_eq!(vault.totp_at(id, 59).unwrap().value, b"94287082");
    vault.remove_totp(id, true).unwrap();
    assert!(!vault.summary().unwrap().entries[0].totp);
    assert!(vault.totp_at(id, 59).is_err());
    vault.save("without-totp.eyrax".into()).unwrap();
    vault.lock(false).unwrap();
    vault
        .open(
            "without-totp.eyrax".into(),
            b"new-fictitious-totp-master".to_vec(),
        )
        .unwrap();
    assert!(vault.totp_at(id, 59).is_err());
    let mut witness = eyrax_desktop_session::Session::default();
    witness
        .open(
            &folder.path().join("configured.eyrax"),
            b"fictitious-totp-master",
        )
        .unwrap();
    assert_eq!(witness.totp_at(id, 59).unwrap().value.as_str(), "94287082");
    assert_eq!(
        std::fs::read(folder.path().join("configured.eyrax")).unwrap(),
        original
    );
}

#[test]
fn invalid_totp_and_pending_changes_never_mutate_the_vault_or_expose_a_seed() {
    let (_folder, vault, id) = setup();
    vault.save("saved.eyrax".into()).unwrap();
    let revision = vault.summary().unwrap().revision;
    for seed in [
        vec![],
        vec![255],
        b"AAAA".to_vec(),
        b"NOT!BASE32".to_vec(),
        vec![b'A'; 206],
    ] {
        assert!(vault
            .configure_totp(id, seed, "SHA1".into(), 6, 30, true)
            .is_err());
    }
    for (algorithm, digits, period) in [("BAD", 6, 30), ("SHA1", 7, 30), ("SHA1", 6, 20)] {
        assert!(vault
            .configure_totp(id, SEED.to_vec(), algorithm.into(), digits, period, true)
            .is_err());
    }
    assert!(vault
        .configure_totp(id, SEED.to_vec(), "SHA1".into(), 6, 30, false)
        .is_err());
    assert!(vault
        .configure_totp(u64::MAX, SEED.to_vec(), "SHA1".into(), 6, 30, true)
        .is_err());
    assert!(vault.remove_totp(id, true).is_err());
    assert_eq!(vault.summary().unwrap().revision, revision);
    assert!(!vault.summary().unwrap().dirty);
    vault
        .configure_totp(id, SEED.to_vec(), "SHA1".into(), 8, 30, true)
        .unwrap();
    let pending = vault
        .propose_replacement(id, b"fictitious-pending-password".to_vec())
        .unwrap();
    assert!(vault
        .configure_totp(id, SEED.to_vec(), "SHA512".into(), 6, 60, true)
        .is_err());
    assert!(vault.remove_totp(id, true).is_err());
    assert_eq!(vault.pending_proposal_password().unwrap(), pending);
    assert_eq!(vault.totp_at(id, 59).unwrap().value, b"94287082");
    vault.suspend().unwrap();
    assert!(vault.totp_at(id, 59).is_err());
    assert!(vault
        .configure_totp(id, SEED.to_vec(), "SHA1".into(), 8, 30, true)
        .is_err());
    assert!(vault.remove_totp(id, true).is_err());
    vault.lock(true).unwrap();
    assert!(vault.totp_at(id, 59).is_err());
    assert!(vault
        .configure_totp(id, SEED.to_vec(), "SHA1".into(), 8, 30, true)
        .is_err());
}
