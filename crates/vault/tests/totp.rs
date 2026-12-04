use eyrax_vault::totp::{generate, Algorithm, Digits};

#[test]
fn configured_period_changes_counter_and_survives_reopen() {
    use eyrax_vault::{
        totp::{Period, Settings},
        Vault,
    };
    let seed = b"12345678901234567890";
    let master = b"synthetic-test-master";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("period.eyrax");
    let mut vault = Vault::demo(master).unwrap();
    vault
        .set_totp(
            0,
            Settings::new(seed, Algorithm::Sha1, Digits::Eight)
                .unwrap()
                .with_period(Period::Seconds60),
        )
        .unwrap();
    vault.save_new(&path).unwrap();
    let vault = Vault::open(&path, master).unwrap();
    let first = vault.totp_code(0, 59).unwrap();
    let next = vault.totp_code(0, 60).unwrap();
    assert_eq!(first.seconds_remaining, 1);
    assert_eq!(next.seconds_remaining, 60);
    assert_eq!(next.value.as_str(), "94287082");
}

#[test]
fn accepts_base32_case_and_rejects_invalid_seeds() {
    use eyrax_vault::{totp::Settings, Vault};
    let mut vault = Vault::demo(b"synthetic-test-master").unwrap();
    for invalid in ["", "AAAA", "AA!A", "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ="] {
        assert!(Settings::from_base32(invalid, Algorithm::Sha1, Digits::Six).is_err());
    }
    let settings = Settings::from_base32(
        "gezdgnbvgy3tqojqgezdgnbvgy3tqojq",
        Algorithm::Sha1,
        Digits::Six,
    )
    .unwrap();
    vault.set_totp(0, settings).unwrap();
    assert_eq!(vault.totp_code(0, 59).unwrap().value.as_str(), "287082");
}

#[test]
fn totp_survives_encrypted_save_and_reopen() {
    use eyrax_vault::{totp::Settings, Error, Vault};
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("totp.eyrax");
    let master = b"synthetic-test-master";
    let mut vault = Vault::demo(master).unwrap();
    assert!(matches!(vault.totp_code(0, 59), Err(Error::MissingTotp)));
    let id = vault.add_synthetic().unwrap();
    vault
        .set_totp(
            id,
            Settings::new(b"12345678901234567890", Algorithm::Sha1, Digits::Eight).unwrap(),
        )
        .unwrap();
    vault.save_new(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert!(!bytes.windows(11).any(|part| part == b"\"algorithm\""));
    let mut reopened = Vault::open(&path, master).unwrap();
    assert_eq!(reopened.revision(), 2);
    assert!(matches!(reopened.totp_code(0, 59), Err(Error::MissingTotp)));
    assert_eq!(
        reopened.totp_code(id, 59).unwrap().value.as_str(),
        "94287082"
    );
    reopened.remove_totp(id).unwrap();
    assert!(matches!(reopened.remove_totp(id), Err(Error::MissingTotp)));
    assert_eq!(reopened.revision(), 3);
    let without_totp = folder.path().join("without-totp.eyrax");
    reopened.save_new(&without_totp).unwrap();
    let reopened = Vault::open(&without_totp, master).unwrap();
    assert!(matches!(
        reopened.totp_code(id, 59),
        Err(Error::MissingTotp)
    ));
    assert_eq!(reopened.entries().count(), 2);
}

#[test]
fn matches_rfc6238_appendix_b() {
    let vectors = [
        (59, ["94287082", "46119246", "90693936"]),
        (1111111109, ["07081804", "68084774", "25091201"]),
        (1111111111, ["14050471", "67062674", "99943326"]),
        (1234567890, ["89005924", "91819424", "93441116"]),
        (2000000000, ["69279037", "90698825", "38618901"]),
        (20000000000, ["65353130", "77737706", "47863826"]),
    ];
    let seeds: [(Algorithm, &[u8]); 3] = [
        (Algorithm::Sha1, b"12345678901234567890"),
        (Algorithm::Sha256, b"12345678901234567890123456789012"),
        (
            Algorithm::Sha512,
            b"1234567890123456789012345678901234567890123456789012345678901234",
        ),
    ];
    for (timestamp, expected) in vectors {
        for ((algorithm, seed), expected) in seeds.into_iter().zip(expected) {
            let code = generate(seed, timestamp, algorithm, Digits::Eight).unwrap();
            assert_eq!(code.value.as_str(), expected);
        }
    }
}

#[test]
fn handles_six_digits_and_time_boundary() {
    let seed = b"12345678901234567890";
    let previous = generate(seed, 58, Algorithm::Sha1, Digits::Six).unwrap();
    let last = generate(seed, 59, Algorithm::Sha1, Digits::Six).unwrap();
    let next = generate(seed, 60, Algorithm::Sha1, Digits::Six).unwrap();
    assert_eq!(previous.value.as_str(), "287082");
    assert_eq!(last.value.as_str(), previous.value.as_str());
    assert_ne!(next.value.as_str(), last.value.as_str());
    assert_eq!(
        [
            previous.seconds_remaining,
            last.seconds_remaining,
            next.seconds_remaining
        ],
        [2, 1, 30]
    );
    assert!(generate(b"short", 0, Algorithm::Sha1, Digits::Six).is_err());
}
