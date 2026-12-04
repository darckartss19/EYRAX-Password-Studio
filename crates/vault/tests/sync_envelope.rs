use eyrax_vault::{
    sync_envelope::{generate_key, open, seal, OperationContext},
    Error,
};

#[test]
fn envelope_authenticates_the_complete_operation_context() {
    let mut context = OperationContext {
        vault_id: [1; 16],
        device_id: [2; 16],
        operation_id: [3; 16],
        base_revision: 4,
    };
    let key = generate_key().unwrap();
    let data = b"synthetic encrypted operation";
    let mut sealed = seal(&key, &context, data).unwrap();
    assert_eq!(open(&key, &context, &sealed).unwrap().as_slice(), data);
    assert_ne!(seal(&key, &context, data).unwrap(), sealed);
    assert!(matches!(
        open(&[0; 32], &context, &sealed),
        Err(Error::Authentication)
    ));
    for field in [0, 1, 2, 3] {
        match field {
            0 => context.vault_id[0] ^= 1,
            1 => context.device_id[0] ^= 1,
            2 => context.operation_id[0] ^= 1,
            _ => context.base_revision ^= 1,
        }
        assert!(matches!(
            open(&key, &context, &sealed),
            Err(Error::Authentication)
        ));
        context.vault_id = [1; 16];
        context.device_id = [2; 16];
        context.operation_id = [3; 16];
        context.base_revision = 4;
    }
    *sealed.last_mut().unwrap() ^= 1;
    assert!(matches!(
        open(&key, &context, &sealed),
        Err(Error::Authentication)
    ));
    assert!(matches!(
        open(&key, &context, &sealed[..25]),
        Err(Error::Format)
    ));
    assert!(matches!(seal(&key, &context, &[]), Err(Error::Format)));
}
#[test]
fn page_rejects_gaps_replays_and_corrupted_tail() {
    use eyrax_vault::sync_envelope::{verify_page, DownloadedOperation};
    let key = generate_key().unwrap();
    let vault_id = [1; 16];
    let make_context = |base_revision| OperationContext {
        vault_id,
        device_id: [2; 16],
        operation_id: [base_revision as u8; 16],
        base_revision,
    };
    let first = seal(&key, &make_context(4), b"first").unwrap();
    let second = seal(&key, &make_context(5), b"second").unwrap();
    let mut page = [
        DownloadedOperation {
            context: make_context(4),
            revision: 5,
            envelope: &first,
        },
        DownloadedOperation {
            context: make_context(5),
            revision: 6,
            envelope: &second,
        },
    ];
    let verified = verify_page(&key, vault_id, 4, &page).unwrap();
    assert_eq!(verified.last_revision, 6);
    assert_eq!(verified.payloads[0].as_slice(), b"first");
    assert_eq!(verified.payloads[1].as_slice(), b"second");
    assert!(matches!(
        verify_page(&key, vault_id, 5, &page),
        Err(Error::Format)
    ));
    assert!(matches!(
        verify_page(&key, vault_id, 4, &page[1..]),
        Err(Error::Format)
    ));
    let mut corrupt = second.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    page[1].envelope = &corrupt;
    assert!(matches!(
        verify_page(&key, vault_id, 4, &page),
        Err(Error::Authentication)
    ));
}
#[test]
fn api_page_binds_uuid_order_and_cursor() {
    use eyrax_vault::sync_envelope::verify_api_page;
    let key = [7; 32];
    let vault_id = [1; 16];
    let device_id = [
        0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255,
    ];
    let context = OperationContext {
        vault_id,
        device_id,
        operation_id: [3; 16],
        base_revision: 0,
    };
    let envelope = seal(&key, &context, b"synthetic").unwrap();
    let cursor = "01010101010101010101010101010101.1";
    let mut json = serde_json::json!({
        "operations": [{
            "deviceId": "00112233-4455-6677-8899-aabbccddeeff",
            "revision": 1,
            "push": {
                "operationId": "03030303-0303-0303-0303-030303030303",
                "baseRevision": 0,
                "envelope": data_encoding::BASE64.encode(&envelope)
            }
        }],
        "nextCursor": cursor
    });
    let (page, continuation) =
        verify_api_page(&key, vault_id, 0, 1, &serde_json::to_vec(&json).unwrap()).unwrap();
    assert_eq!(page.payloads[0].as_slice(), b"synthetic");
    assert_eq!(continuation.as_deref(), Some(cursor));
    json["nextCursor"] = serde_json::json!("01010101010101010101010101010101.2");
    assert!(matches!(
        verify_api_page(&key, vault_id, 0, 1, &serde_json::to_vec(&json).unwrap()),
        Err(Error::Format)
    ));
    json["nextCursor"] = serde_json::Value::Null;
    json["operations"][0]["deviceId"] = serde_json::json!("33221100-5544-7766-8899-aabbccddeeff");
    assert!(matches!(
        verify_api_page(&key, vault_id, 0, 1, &serde_json::to_vec(&json).unwrap()),
        Err(Error::Authentication)
    ));
}
#[test]
fn applies_verified_snapshot_without_overwriting_local_changes_or_files() {
    use eyrax_vault::{sync_envelope::DownloadedOperation, Vault};
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("received.eyrax");
    let master = b"synthetic-test-master";
    let key = generate_key().unwrap();
    let mut sender = Vault::demo(master).unwrap();
    sender.add_synthetic().unwrap();
    let mut receiver = Vault::demo(master).unwrap();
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
    assert!(matches!(
        receiver.apply_sync_page(&key, [1; 16], (2, 0), &page, &destination),
        Err(Error::Stale)
    ));
    assert!(!destination.exists());
    std::fs::write(&destination, b"existing").unwrap();
    assert!(receiver
        .apply_sync_page(&key, [1; 16], (0, 0), &page, &destination)
        .is_err());
    assert_eq!(std::fs::read(&destination).unwrap(), b"existing");
    assert_eq!(receiver.revision(), 0);
    let new_path = directory.path().join("new.eyrax");
    assert_eq!(
        receiver
            .apply_sync_page(&key, [1; 16], (0, 0), &page, &new_path)
            .unwrap(),
        1
    );
    assert_eq!(receiver.entries().count(), 2);
    let mut reopened = Vault::open(&new_path, master).unwrap();
    assert_eq!(reopened.entries().count(), 2);
    let saved = reopened.sync_checkpoint().unwrap();
    assert_eq!(saved.vault_id, [1; 16]);
    assert_eq!((saved.local_revision, saved.remote_revision), (1, 1));
    assert!(matches!(
        reopened.apply_sync_page(&key, [1; 16], (1, 0), &page, &destination),
        Err(Error::Stale)
    ));
    reopened.add_synthetic().unwrap();
    assert!(matches!(
        reopened.apply_sync_page(&key, [1; 16], (1, 1), &[], &destination),
        Err(Error::Stale)
    ));
}
#[test]
fn applies_api_response_and_resumes_after_reopening() {
    use eyrax_vault::Vault;
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.eyrax");
    let second = dir.path().join("second.eyrax");
    let master = b"synthetic-test-master";
    let key = generate_key().unwrap();
    let vault_id = [1; 16];
    let mut sender = Vault::demo(master).unwrap();
    let mut receiver = Vault::demo(master).unwrap();
    for (base, destination) in [(0, &first), (1, &second)] {
        sender.add_synthetic().unwrap();
        let context = OperationContext {
            vault_id,
            device_id: [2; 16],
            operation_id: [base as u8 + 3; 16],
            base_revision: base,
        };
        let envelope = sender.seal_sync_snapshot(&key, &context).unwrap();
        let uuid = if base == 0 {
            "03030303-0303-0303-0303-030303030303"
        } else {
            "04040404-0404-0404-0404-040404040404"
        };
        let json = serde_json::to_vec(&serde_json::json!({
            "operations": [{
                "deviceId": "02020202-0202-0202-0202-020202020202",
                "revision": base + 1,
                "push": { "operationId": uuid, "baseRevision": base, "envelope": data_encoding::BASE64.encode(&envelope) }
            }],
            "nextCursor": null
        })).unwrap();
        assert_eq!(
            receiver
                .apply_sync_response(&key, vault_id, (base, base), 1, &json, destination)
                .unwrap(),
            (base + 1, None)
        );
        receiver = Vault::open(destination, master).unwrap();
        assert_eq!(
            receiver.sync_checkpoint().unwrap().remote_revision,
            base + 1
        );
        assert_eq!(receiver.entries().count(), base as usize + 2);
    }
}
