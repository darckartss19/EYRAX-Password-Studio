use eyrax_vault::{
    resolution::{Choice, Plan, Side},
    sync_envelope::OperationContext,
    Vault,
};

const MASTER: &[u8] = b"fictitious-resolution-master";

fn synced(folder: &std::path::Path) -> Vault {
    let mut source = Vault::empty(MASTER).unwrap();
    source
        .add_login(
            "Común",
            "demo",
            "https://example.invalid",
            "fictitious-original-password",
        )
        .unwrap();
    let context = OperationContext {
        vault_id: [1; 16],
        device_id: [2; 16],
        operation_id: [3; 16],
        base_revision: 0,
    };
    let envelope = source.seal_sync_snapshot(&[7; 32], &context).unwrap();
    let body=serde_json::to_vec(&serde_json::json!({"operations":[{"deviceId":"02020202-0202-0202-0202-020202020202","revision":1,"push":{"operationId":"03030303-0303-0303-0303-030303030303","baseRevision":0,"envelope":data_encoding::BASE64.encode(&envelope)}}],"nextCursor":null})).unwrap();
    let mut owner = Vault::empty(MASTER).unwrap();
    owner
        .apply_sync_response(
            &[7; 32],
            [1; 16],
            (0, 0),
            1,
            &body,
            &folder.join("base.eyrax"),
        )
        .unwrap();
    owner
}

#[test]
fn resolution_requires_complete_confirmed_choices_and_rejects_stale_owner() {
    let folder = tempfile::tempdir().unwrap();
    let mut owner = synced(folder.path());
    let copy = Vault::open(&folder.path().join("base.eyrax"), MASTER).unwrap();
    let other_master = b"fictitious-copy-other-master";
    let wrapped = folder.path().join("copy-other-master.eyrax");
    copy.save_recovery_copy(&wrapped, other_master).unwrap();
    let copy = Vault::open(&wrapped, other_master).unwrap();
    let plan = Plan::new(&owner, copy).unwrap();
    let choices = [Choice {
        id: 1,
        side: Side::Copy,
        password_confirmed: false,
    }];
    assert!(plan.build(&owner, &choices, false).is_err());
    assert!(plan.build(&owner, &[], true).is_err());
    assert!(plan.build(&owner, &[choices[0], choices[0]], true).is_err());
    assert!(plan
        .build(
            &owner,
            &[Choice {
                id: 9,
                ..choices[0]
            }],
            true
        )
        .is_err());
    let result = plan.build(&owner, &choices, true).unwrap();
    let result_path = folder.path().join("result.eyrax");
    result.save_new(&result_path).unwrap();
    assert!(Vault::open(&result_path, MASTER).is_ok());
    assert!(Vault::open(&result_path, other_master).is_err());
    assert_eq!(owner.revision(), 1);
    assert!(result.revision() > owner.revision());
    assert_eq!(result.sync_checkpoint().unwrap().remote_revision, 1);
    assert!(plan
        .build(
            &Vault::open(&folder.path().join("base.eyrax"), MASTER).unwrap(),
            &choices,
            true
        )
        .is_err());
    owner
        .edit_login_details(1, ["Cambió después", "demo", ""])
        .unwrap();
    assert!(plan.build(&owner, &choices, true).is_err());
}

fn advanced_copy(folder: &std::path::Path) -> Vault {
    let mut remote = Vault::open(&folder.join("base.eyrax"), MASTER).unwrap();
    remote
        .confirm(
            remote
                .propose_replacement(
                    1,
                    zeroize::Zeroizing::new("fictitious-copy-password".into()),
                )
                .unwrap(),
        )
        .unwrap();
    remote
        .set_totp(
            1,
            eyrax_vault::totp::Settings::from_base32(
                "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
                eyrax_vault::totp::Algorithm::Sha1,
                eyrax_vault::totp::Digits::Six,
            )
            .unwrap(),
        )
        .unwrap();
    remote
        .add_login("Cuenta de copia", "copy", "", "fictitious-copy-only")
        .unwrap();
    let context = OperationContext {
        vault_id: [1; 16],
        device_id: [2; 16],
        operation_id: [4; 16],
        base_revision: 1,
    };
    let envelope = remote.seal_sync_snapshot(&[7; 32], &context).unwrap();
    let body=serde_json::to_vec(&serde_json::json!({"operations":[{"deviceId":"02020202-0202-0202-0202-020202020202","revision":2,"push":{"operationId":"04040404-0404-0404-0404-040404040404","baseRevision":1,"envelope":data_encoding::BASE64.encode(&envelope)}}],"nextCursor":null})).unwrap();
    let mut copy = Vault::open(&folder.join("base.eyrax"), MASTER).unwrap();
    copy.apply_sync_response(
        &[7; 32],
        [1; 16],
        (1, 1),
        1,
        &body,
        &folder.join("remote.eyrax"),
    )
    .unwrap();
    copy
}

#[test]
fn resolution_preserves_both_colliding_entries_history_totp_and_remote_base() {
    let folder = tempfile::tempdir().unwrap();
    let mut owner = synced(folder.path());
    let copy = advanced_copy(folder.path());
    owner
        .edit_login_details(1, ["Cuenta local", "demo", ""])
        .unwrap();
    owner
        .move_entry(1, ["Personal", "Local", "Pruebas"])
        .unwrap();
    let local_id = owner
        .add_login("Solo local", "local", "", "fictitious-local-only")
        .unwrap();
    let remote_id = copy
        .entries()
        .find(|(_, entry)| entry.title == "Cuenta de copia")
        .unwrap()
        .0;
    assert_eq!(local_id, remote_id);
    let plan = Plan::new(&owner, copy).unwrap();
    let mut choices = vec![
        Choice {
            id: 1,
            side: Side::Both,
            password_confirmed: false,
        },
        Choice {
            id: local_id,
            side: Side::Both,
            password_confirmed: true,
        },
    ];
    choices.sort_by_key(|choice| choice.id);
    assert!(plan.build(&owner, &choices, true).is_err());
    choices
        .iter_mut()
        .find(|choice| choice.id == 1)
        .unwrap()
        .password_confirmed = true;
    let result = plan.build(&owner, &choices, true).unwrap();
    assert_eq!(result.entries().count(), 4);
    assert_eq!(result.sync_checkpoint().unwrap().remote_revision, 2);
    assert!(eyrax_vault::sync_http::PreparedPush::new(
        &result,
        &[7; 32],
        &OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [9; 16],
            base_revision: 2
        }
    )
    .is_ok());
    assert!(result.revision() > result.sync_checkpoint().unwrap().local_revision);
    assert_eq!(
        result
            .entries()
            .find(|(id, _)| *id == 1)
            .unwrap()
            .1
            .password(),
        "fictitious-original-password"
    );
    let copied_id = result
        .entries()
        .find(|(_, entry)| entry.password() == "fictitious-copy-password")
        .unwrap()
        .0;
    assert_ne!(copied_id, 1);
    assert_eq!(
        result
            .password_history(copied_id)
            .unwrap()
            .next()
            .unwrap()
            .1,
        "fictitious-original-password"
    );
    assert!(result.totp_code(copied_id, 59).is_ok());
    let destination = folder.path().join("resolved.eyrax");
    result.save_new(&destination).unwrap();
    assert_eq!(
        Vault::open(&destination, MASTER).unwrap().entries().count(),
        4
    );
    assert_eq!(owner.entries().count(), 2);
    let mut omit = choices.clone();
    omit.iter_mut().find(|choice| choice.id == 1).unwrap().side = Side::Omit;
    assert_eq!(
        plan.build(&owner, &omit, true).unwrap().entries().count(),
        2
    );
}

#[test]
fn resolution_rejects_edited_or_older_copy_and_capacity_overflow() {
    let folder = tempfile::tempdir().unwrap();
    let mut owner = synced(folder.path());
    let mut edited = Vault::open(&folder.path().join("base.eyrax"), MASTER).unwrap();
    edited.edit_login_details(1, ["Editada", "", ""]).unwrap();
    assert!(Plan::new(&owner, edited).is_err());
    let newer = advanced_copy(folder.path());
    assert!(Plan::new(
        &newer,
        Vault::open(&folder.path().join("base.eyrax"), MASTER).unwrap()
    )
    .is_err());
    for index in 0..127 {
        owner
            .add_login(&format!("Local {index}"), "", "", "fictitious-only")
            .unwrap();
    }
    let plan = Plan::new(
        &owner,
        Vault::open(&folder.path().join("base.eyrax"), MASTER).unwrap(),
    )
    .unwrap();
    let choices: Vec<_> = owner
        .entries()
        .map(|(id, _)| Choice {
            id,
            side: if id == 1 { Side::Both } else { Side::Local },
            password_confirmed: false,
        })
        .collect();
    assert!(matches!(
        plan.build(&owner, &choices, true),
        Err(eyrax_vault::Error::EntryLimit)
    ));
    assert_eq!(owner.entries().count(), 128);
}

#[test]
fn archived_password_choice_does_not_require_claiming_it_is_current_at_site() {
    let folder = tempfile::tempdir().unwrap();
    let owner = synced(folder.path());
    let mut edited = advanced_copy(folder.path());
    edited.remove_entry(1).unwrap();
    let context = OperationContext {
        vault_id: [1; 16],
        device_id: [2; 16],
        operation_id: [5; 16],
        base_revision: 2,
    };
    let envelope = edited.seal_sync_snapshot(&[7; 32], &context).unwrap();
    let body=serde_json::to_vec(&serde_json::json!({"operations":[{"deviceId":"02020202-0202-0202-0202-020202020202","revision":3,"push":{"operationId":"05050505-0505-0505-0505-050505050505","baseRevision":2,"envelope":data_encoding::BASE64.encode(&envelope)}}],"nextCursor":null})).unwrap();
    let mut copy = Vault::open(&folder.path().join("remote.eyrax"), MASTER).unwrap();
    let checkpoint = copy.sync_checkpoint().unwrap();
    copy.apply_sync_response(
        &[7; 32],
        [1; 16],
        (checkpoint.local_revision, checkpoint.remote_revision),
        1,
        &body,
        &folder.path().join("archived.eyrax"),
    )
    .unwrap();
    let active = copy.entries().next().unwrap().0;
    let plan = Plan::new(&owner, copy).unwrap();
    let choices = [
        Choice {
            id: 1,
            side: Side::Copy,
            password_confirmed: false,
        },
        Choice {
            id: active,
            side: Side::Copy,
            password_confirmed: true,
        },
    ];
    let result = plan.build(&owner, &choices, true).unwrap();
    assert_eq!(result.trash().count(), 1);
    assert_eq!(result.entries().count(), 1);
}
