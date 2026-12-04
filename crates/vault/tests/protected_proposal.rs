use eyrax_vault::{Error, Vault};

const MASTER: &[u8] = b"fictitious-protected-proposal-master";

#[test]
fn protected_proposal_requires_authentication_and_explicit_confirmation() {
    let vault = Vault::demo(MASTER).unwrap();
    let original = vault.current_password().to_owned();
    let proposal = vault
        .propose_with_policy(0, ["Bosque", "Luna", "Rio"], 20, false)
        .unwrap();
    let proposed = proposal.password().to_owned();
    let sealed = vault.protected_session_snapshot(Some(&proposal)).unwrap();
    assert!(!sealed
        .windows(proposed.len())
        .any(|bytes| bytes == proposed.as_bytes()));
    assert!(Vault::open_protected_session(&sealed, b"wrong-fictitious-master").is_err());
    assert!(Vault::open_snapshot(&sealed, MASTER).is_err());
    let mut altered = sealed.clone();
    *altered.last_mut().unwrap() ^= 1;
    assert!(Vault::open_protected_session(&altered, MASTER).is_err());
    let (mut restored, pending) = Vault::open_protected_session(&sealed, MASTER).unwrap();
    assert_eq!(restored.current_password(), original);
    assert_eq!(restored.generator_policy(0).unwrap().length, 28);
    let pending = pending.unwrap();
    assert_eq!(pending.password(), proposed);
    restored.confirm(pending).unwrap();
    assert_eq!(restored.current_password(), proposed);
    assert_eq!(restored.generator_policy(0).unwrap().length, 20);
    let (_, stale) = Vault::open_protected_session(&sealed, MASTER).unwrap();
    assert!(matches!(
        restored.confirm(stale.unwrap()),
        Err(Error::Stale)
    ));
}

#[test]
fn protected_snapshot_rejects_foreign_proposals_and_handles_no_proposal() {
    let vault = Vault::demo(MASTER).unwrap();
    let other = Vault::demo(MASTER).unwrap();
    let foreign = other.propose_for(0, ["Bosque", "Luna", "Rio"]).unwrap();
    assert!(matches!(
        vault.protected_session_snapshot(Some(&foreign)),
        Err(Error::Stale)
    ));
    let sealed = vault.protected_session_snapshot(None).unwrap();
    let (restored, pending) = Vault::open_protected_session(&sealed, MASTER).unwrap();
    assert!(pending.is_none());
    assert_eq!(restored.revision(), vault.revision());
}
