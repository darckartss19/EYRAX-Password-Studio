use super::*;
use serde_json::{json, Value};
use tauri::{
    ipc::{CallbackFn, InvokeBody},
    test::{get_ipc_response, mock_builder, MockRuntime, INVOKE_KEY},
    webview::InvokeRequest,
    WebviewWindow,
};

#[test]
fn access_validation_matches_existing_utf8_vault_limits() {
    for invalid in [
        "x".repeat(15),
        "é".repeat(7),
        "x".repeat(1025),
        "🔐".repeat(257),
    ] {
        assert!(validate_access_master(&invalid).is_err());
    }
    for valid in [
        "x".repeat(16),
        "é".repeat(8),
        "🔐".repeat(4),
        "x".repeat(1024),
    ] {
        assert!(validate_access_master(&valid).is_ok());
    }
}

#[test]
fn creation_publishes_and_reopens_a_new_encrypted_file_without_overwriting() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("created.eyrax");
    let master = "fictitious-creation-master";
    let mut session = Session::default();
    assert!(create_and_reopen(&mut session, &path, "short").is_err());
    assert!(!path.exists());
    assert!(session.summary().is_err());
    let summary = create_and_reopen(&mut session, &path, master).unwrap();
    assert_eq!(summary.revision, 0);
    assert!(!summary.dirty);
    assert!(summary.entries.is_empty());
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"EYRAX01\0"));
    assert!(!bytes
        .windows(master.len())
        .any(|part| part == master.as_bytes()));
    session.lock(false).unwrap();
    assert!(session.open(&path, b"wrong-fictitious-master").is_err());
    session.open(&path, master.as_bytes()).unwrap();
    let mut other = Session::default();
    assert!(create_and_reopen(&mut other, &path, master).is_err());
    assert!(other.summary().is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn ipc_rejects_invalid_access_phrases_before_native_selectors() {
    let shared = Arc::new(Mutex::new(Session::default()));
    let app = mock_builder()
        .manage(shared)
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    for action in ["create", "open"] {
        for master in ["short".to_owned(), "x".repeat(1025)] {
            let error = send(
                &window,
                "http://tauri.localhost",
                json!({"action": action, "master": master}),
            )
            .unwrap_err();
            assert!(error.as_str().unwrap().contains("frase maestra"));
        }
    }
    assert!(
        send(&window, "http://tauri.localhost", json!({"action":"list"}))
            .unwrap_err()
            .as_str()
            .unwrap()
            .contains("bloqueada")
    );
}

#[test]
fn nested_blob_origins_are_opaque_without_recursive_stack_growth() {
    let plain = tauri::Url::parse("https://example.invalid/path").unwrap();
    assert_eq!(
        plain.origin().ascii_serialization(),
        "https://example.invalid"
    );
    let single = tauri::Url::parse("blob:https://example.invalid/id").unwrap();
    assert_eq!(
        single.origin().ascii_serialization(),
        "https://example.invalid"
    );
    // Fail safely on an old dependency before exercising the advisory's deep nesting.
    let shallow = tauri::Url::parse("blob:blob:https://example.invalid/id").unwrap();
    assert_eq!(shallow.origin().ascii_serialization(), "null");
    let deep = tauri::Url::parse(&format!(
        "{}https://example.invalid/id",
        "blob:".repeat(10_000)
    ))
    .unwrap();
    assert_eq!(deep.origin().ascii_serialization(), "null");
}

#[test]
fn browser_pairing_requires_local_owner_and_lock_revokes_listener() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("pairing.eyrax"),
            b"fictitious-pairing-master",
        )
        .unwrap();
    let shared = Arc::new(Mutex::new(session));
    let app = mock_builder()
        .manage(shared.clone())
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert!(send(
        &window,
        "https://other.invalid",
        json!({"action":"start_browser_pairing","extension_id":id,"confirmed":true})
    )
    .is_err());
    assert!(send(
        &window,
        "http://tauri.localhost",
        json!({"action":"start_browser_pairing","extension_id":id,"confirmed":false})
    )
    .is_err());
    let reply = send(
        &window,
        "http://tauri.localhost",
        json!({"action":"start_browser_pairing","extension_id":id,"confirmed":true}),
    )
    .unwrap();
    assert_eq!(reply["kind"], "browser_pairing");
    let package = reply["value"]["value"].as_str().unwrap();
    let origin = "http://tauri.localhost";
    let pending = send(&window, origin, json!({"action":"pending_browser_request"})).unwrap();
    assert_eq!(pending["kind"], "browser_request");
    assert!(pending["value"].is_null());
    assert!(send(
        &window,
        "https://other.invalid",
        json!({"action":"pending_browser_request"})
    )
    .is_err());
    let cancelled = send(
        &window,
        origin,
        json!({"action":"cancel_browser_request","id":"wrong"}),
    )
    .unwrap();
    assert_eq!(cancelled["value"]["cancelled"], false);
    assert!(send(
        &window,
        origin,
        json!({"action":"cancel_browser_request","id":"wrong","confirmed":true})
    )
    .is_err());
    send(
        &window,
        "http://tauri.localhost",
        json!({"action":"lock","discard":false}),
    )
    .unwrap();
    assert!(eyrax_desktop_session::browser_channel::connect(package.as_bytes(), id).is_err());
    assert!(send(&window, origin, json!({"action":"pending_browser_request"})).is_err());
    assert!(send(
        &window,
        origin,
        json!({"action":"cancel_browser_request","id":"wrong"})
    )
    .is_err());
}

#[test]
fn owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls() {
    use eyrax_desktop_session::{
        browser_channel::connect,
        native_messaging::{read_frame, write_frame},
    };
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("owner-review.eyrax"),
            b"fictitious-owner-master",
        )
        .unwrap();
    let entry = session
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid",
            "fictitious-secret-owner",
        )
        .unwrap();
    let other = session
        .add_login(
            "Other",
            "other",
            "https://other.invalid",
            "fictitious-other",
        )
        .unwrap();
    let shared = Arc::new(Mutex::new(session));
    let app = mock_builder()
        .manage(shared.clone())
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let pairing = send(
        &window,
        "http://tauri.localhost",
        json!({"action":"start_browser_pairing","extension_id":"a".repeat(32),"confirmed":true}),
    )
    .unwrap();
    let package = pairing["value"]["value"].as_str().unwrap();
    let page = json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}});
    let mut channel = connect(package.as_bytes(), &"a".repeat(32)).unwrap();
    write_frame(
        &mut channel,
        &serde_json::to_vec(&json!({"action":"prepare_fill","version":1,"page":page})).unwrap(),
    )
    .unwrap();
    let pending: Value =
        serde_json::from_slice(&read_frame(&mut channel).unwrap().unwrap()).unwrap();
    let ticket = pending["request_id"].as_str().unwrap();
    let fetch = || {
        let mut channel = connect(package.as_bytes(), &"a".repeat(32)).unwrap();
        write_frame(
            &mut channel,
            &serde_json::to_vec(
                &json!({"action":"fetch_fill","version":1,"request_id":ticket,"page":page}),
            )
            .unwrap(),
        )
        .unwrap();
        read_frame(&mut channel)
    };
    let request = json!({"action":"prepare_browser_request","request_id":ticket,"entry_id":entry});
    assert!(send(&window, "https://other.invalid", request.clone()).is_err());
    let mut injected = request.clone();
    injected["confirmed"] = json!(true);
    assert!(send(&window, "http://tauri.localhost", injected).is_err());
    assert!(send(
        &window,
        "http://tauri.localhost",
        json!({"action":"prepare_browser_request","request_id":ticket,"entry_id":other})
    )
    .is_err());
    let review = send(&window, "http://tauri.localhost", request.clone()).unwrap();
    assert_eq!(review["kind"], "browser_owner_review");
    assert_eq!(review["value"]["entry"]["id"], entry);
    assert_eq!(review["value"]["request"]["id"], ticket);
    assert!(!review.to_string().contains("fictitious-secret-owner"));
    send(
        &window,
        "http://tauri.localhost",
        json!({"action":"cancel_browser_review"}),
    )
    .unwrap();
    assert!(shared
        .lock()
        .unwrap()
        .release_browser_request(ticket, true, Instant::now())
        .is_err());
    let review = send(&window, "http://tauri.localhost", request.clone()).unwrap();
    let approval = |handle: &str, confirmed: bool| json!({"action":"approve_browser_request","request_id":ticket,"approval_id":handle,"confirmed":confirmed});
    assert!(send(
        &window,
        "http://tauri.localhost",
        approval(review["value"]["approval_id"].as_str().unwrap(), false)
    )
    .is_err());
    let fresh = send(&window, "http://tauri.localhost", request.clone()).unwrap();
    let handle = fresh["value"]["approval_id"].as_str().unwrap();
    assert!(send(&window, "https://other.invalid", approval(handle, true)).is_err());
    let pending = fetch().unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&pending).unwrap()["state"],
        "pending_owner"
    );
    let approved = send(&window, "http://tauri.localhost", approval(handle, true)).unwrap();
    assert_eq!(approved["kind"], "browser_approved");
    assert!(!approved.to_string().contains("fictitious-secret-owner"));
    let credential = fetch().unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&credential).unwrap()["password"],
        "fictitious-secret-owner"
    );
    assert!(fetch().is_err());
    send(
        &window,
        "http://tauri.localhost",
        json!({"action":"lock","discard":true}),
    )
    .unwrap();
    assert!(send(&window, "http://tauri.localhost", request).is_err());
}

fn send(window: &WebviewWindow<MockRuntime>, origin: &str, request: Value) -> Result<Value, Value> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: "dispatch".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: origin.parse().unwrap(),
            body: InvokeBody::Json(json!({"request":request})),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
    )
    .map(|body| body.deserialize::<Value>().unwrap())
}

#[test]
fn ipc_edits_moves_and_restores_without_exposing_secrets_in_lists() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-ipc-only",
        )
        .unwrap();
    let id = session
        .add_login(
            "Inicial",
            "demo",
            "https://example.invalid",
            "ficticia-ipc-secreta",
        )
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    assert!(send(&window, origin, json!({"action":"restore_backup","recovery":"fictitious-recovery","master":"fictitious-new-master"})).is_err());
    assert!(send(
        &window,
        origin,
        json!({"action":"backup","recovery":"fictitious-recovery","path":"untrusted-path.eyrax"})
    )
    .is_err());
    let list = send(&window, origin, json!({"action":"list"})).unwrap();
    assert_eq!(list["value"]["entries"][0]["title"], "Inicial");
    assert!(!list.to_string().contains("ficticia-ipc-secreta"));
    send(&window,origin,json!({"action":"edit","id":id,"details":["Editada","nuevo","https://example.invalid/login"]})).unwrap();
    send(
        &window,
        origin,
        json!({"action":"move","id":id,"location":["Trabajo","Cuentas","Laboratorio"]}),
    )
    .unwrap();
    let removed = send(&window, origin, json!({"action":"remove","id":id})).unwrap();
    assert!(removed["value"]["entries"].as_array().unwrap().is_empty());
    assert_eq!(removed["value"]["trash"][0]["title"], "Editada");
    assert!(!removed.to_string().contains("ficticia-ipc-secreta"));
    assert!(send(&window, origin, json!({"action":"reveal","id":id})).is_err());
    let restored = send(&window, origin, json!({"action":"restore","id":id})).unwrap();
    assert_eq!(
        restored["value"]["entries"][0]["location"],
        json!(["Trabajo", "Cuentas", "Laboratorio"])
    );
    let secret = send(&window, origin, json!({"action":"reveal","id":id})).unwrap();
    assert_eq!(secret["value"]["value"], "ficticia-ipc-secreta");
    assert!(send(&window, origin, json!({"action":"lock","discard":false})).is_err());
    send(&window, origin, json!({"action":"lock","discard":true})).unwrap();
    assert!(send(&window, origin, json!({"action":"list"})).is_err());
}

#[test]
fn ipc_denies_remote_origins_other_windows_and_unknown_fields() {
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(Session::default())))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let main = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let other = tauri::WebviewWindowBuilder::new(&app, "other", Default::default())
        .build()
        .unwrap();
    let request = json!({"action":"lock","discard":true});
    assert!(send(&main, "https://example.invalid", request.clone()).is_err());
    assert!(send(&other, "http://tauri.localhost", request).is_err());
    assert!(send(
        &main,
        "http://tauri.localhost",
        json!({"action":"lock","discard":true,"unexpected":true})
    )
    .is_err());
    assert!(send(&main, "http://tauri.localhost", json!({"action":"unknown"})).is_err());
}

#[test]
fn ipc_password_history_requires_confirmation_and_lists_only_revisions() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-ipc-only",
        )
        .unwrap();
    let id = session
        .add_login("Ficticia", "", "", "original-ficticia-ipc")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    send(
        &window,
        origin,
        json!({"action":"replacement","id":id,"password":"nueva-ficticia-ipc"}),
    )
    .unwrap();
    send(
        &window,
        origin,
        json!({"action":"finish","confirmed":false}),
    )
    .unwrap();
    let empty = send(&window, origin, json!({"action":"history","id":id})).unwrap();
    assert!(empty["value"].as_array().unwrap().is_empty());
    send(
        &window,
        origin,
        json!({"action":"replacement","id":id,"password":"nueva-ficticia-ipc"}),
    )
    .unwrap();
    send(&window, origin, json!({"action":"finish","confirmed":true})).unwrap();
    let history = send(&window, origin, json!({"action":"history","id":id})).unwrap();
    assert_eq!(history["kind"], "history");
    assert_eq!(history["value"], json!([2]));
    let preview = send(
        &window,
        origin,
        json!({"action":"history_proposal","id":id,"revision":2}),
    )
    .unwrap();
    assert_eq!(preview["value"]["value"], "original-ficticia-ipc");
    let current = send(&window, origin, json!({"action":"reveal","id":id})).unwrap();
    assert_eq!(current["value"]["value"], "nueva-ficticia-ipc");
    send(&window, origin, json!({"action":"finish","confirmed":true})).unwrap();
    let current = send(&window, origin, json!({"action":"reveal","id":id})).unwrap();
    assert_eq!(current["value"]["value"], "original-ficticia-ipc");
}

#[test]
fn ipc_totp_keeps_seed_private_and_uses_backend_clock() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-ipc-only",
        )
        .unwrap();
    let id = session
        .add_login("TOTP ficticio", "", "", "clave-ficticia")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let configured=send(&window,origin,json!({"action":"configure_totp","id":id,"seed":seed,"algorithm":"Sha1","digits":"Eight","period":"Seconds30"})).unwrap();
    assert_eq!(configured["value"]["entries"][0]["totp"], true);
    assert!(!configured.to_string().contains(seed));
    assert!(send(
        &window,
        origin,
        json!({"action":"totp_code","id":id,"timestamp":59})
    )
    .is_err());
    let code = send(&window, origin, json!({"action":"totp_code","id":id})).unwrap();
    assert_eq!(code["kind"], "totp");
    let value = code["value"]["value"].as_str().unwrap();
    assert_eq!(value.len(), 8);
    assert!(value.bytes().all(|byte| byte.is_ascii_digit()));
    assert_eq!(code["value"]["expires_at"].as_u64().unwrap() % 30, 0);
    assert!(!code.to_string().contains(seed));
    let after = send(&window, origin, json!({"action":"list"})).unwrap();
    assert_eq!(after["value"]["revision"], configured["value"]["revision"]);
    let removed = send(&window, origin, json!({"action":"remove_totp","id":id})).unwrap();
    assert_eq!(removed["value"]["entries"][0]["totp"], false);
    assert!(send(&window, origin, json!({"action":"totp_code","id":id})).is_err());
}

#[test]
fn ipc_totp_uri_review_excludes_seed_and_requires_explicit_approval() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-ipc-only",
        )
        .unwrap();
    let id = session
        .add_login("Synthetic", "alice", "", "synthetic-password")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let uri = format!("otpauth://totp/Example:alice?secret={seed}&issuer=Example");
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    let review = send(
        &window,
        origin,
        json!({"action":"review_totp_uri","id":id,"uri":uri}),
    )
    .unwrap();
    assert_eq!(review["kind"], "totp_uri_review");
    assert_eq!(review["value"]["account"], "alice");
    assert!(!review.to_string().contains(seed));
    assert!(!review.to_string().contains("secret"));
    for request in [
        json!({"action":"configure_totp_uri","id":id,"uri":uri}),
        json!({"action":"configure_totp_uri","id":id,"uri":uri,"confirmed":false}),
        json!({"action":"review_totp_uri","id":id,"uri":uri,"path":"untrusted"}),
    ] {
        assert!(send(&window, origin, request).is_err());
    }
    let after = send(&window, origin, json!({"action":"list"})).unwrap();
    assert_eq!(before["value"]["revision"], after["value"]["revision"]);
    assert_eq!(after["value"]["entries"][0]["totp"], false);
    let configured = send(
        &window,
        origin,
        json!({"action":"configure_totp_uri","id":id,"uri":uri,"confirmed":true}),
    )
    .unwrap();
    assert_eq!(configured["value"]["entries"][0]["totp"], true);
    assert!(!configured.to_string().contains(seed));
}

#[test]
fn qr_native_reader_returns_hidden_input_without_mutating_the_vault() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-qr-only",
        )
        .unwrap();
    let id = session
        .add_login("Synthetic QR", "alice", "", "synthetic-password")
        .unwrap();
    let before = session.summary().unwrap().revision;
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/totp-public.png");
    let output = read_totp_qr(&session, id, &fixture).unwrap();
    assert!(output.value.starts_with("otpauth://totp/Example:alice?"));
    assert_eq!(session.summary().unwrap().revision, before);
    assert!(session.totp_at(id, 59).is_err());
    assert!(session
        .configure_totp_uri(id, &output.value, false)
        .is_err());
    assert_eq!(session.summary().unwrap().revision, before);
    assert!(read_totp_qr(&session, id + 100, &fixture).is_err());
    let invalid = folder.path().join("private-name.png");
    std::fs::write(&invalid, b"invalid synthetic image").unwrap();
    let error = match read_totp_qr(&session, id, &invalid) {
        Err(error) => error,
        Ok(_) => panic!("Invalid image accepted"),
    };
    assert!(!error.contains("private-name"));
    session.lock(true).unwrap();
    assert!(read_totp_qr(&session, id, &fixture).is_err());
}

#[test]
fn qr_ipc_rejects_paths_and_missing_entries_before_native_picker() {
    for value in [
        json!({"action":"read_totp_qr","id":1,"path":"untrusted.png"}),
        json!({"action":"read_totp_qr","id":1,"uri":"untrusted"}),
    ] {
        assert!(serde_json::from_value::<DesktopAction>(value).is_err());
    }
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-qr-only",
        )
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    assert!(send(
        &window,
        "http://tauri.localhost",
        json!({"action":"read_totp_qr","id":999})
    )
    .is_err());
}

#[test]
fn parameterless_requests_do_not_accept_paths_or_credentials() {
    for action in [
        "audit",
        "audit_exposure",
        "list",
        "save",
        "state",
        "activity",
        "acknowledge_privacy",
    ] {
        assert!(serde_json::from_value::<DesktopAction>(json!({"action":action})).is_ok());
        assert!(serde_json::from_value::<DesktopAction>(
            json!({"action":action,"path":"untrusted.txt"})
        )
        .is_err());
        assert!(serde_json::from_value::<DesktopAction>(
            json!({"action":action,"password":"ficticia"})
        )
        .is_err());
    }
}

#[test]
fn ipc_audit_returns_only_findings_and_preserves_revision() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-ipc-only",
        )
        .unwrap();
    session.add_login("Primera", "", "", "password").unwrap();
    session.add_login("Segunda", "", "", "password").unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    let findings = send(&window, origin, json!({"action":"audit"})).unwrap();
    assert_eq!(findings["kind"], "audit");
    let rows = findings["value"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["short"] == true
        && row["reused"] == true
        && row.as_object().unwrap().len() == 4));
    assert!(!findings.to_string().contains("password"));
    let after = send(&window, origin, json!({"action":"list"})).unwrap();
    assert_eq!(after["value"]["revision"], before["value"]["revision"]);
    send(&window, origin, json!({"action":"lock","discard":true})).unwrap();
    assert!(send(&window, origin, json!({"action":"audit"})).is_err());
    assert!(send(&window, origin, json!({"action":"audit_exposure"})).is_err());
}

#[test]
fn sharing_requests_reject_frontend_paths_and_locked_export() {
    assert!(serde_json::from_value::<DesktopAction>(
        json!({"action":"export_share","id":1,"path":"untrusted.eyrax-share"})
    )
    .is_err());
    assert!(serde_json::from_value::<DesktopAction>(
        json!({"action":"read_share","code":"A".repeat(64),"path":"untrusted.eyrax-share"})
    )
    .is_err());
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(Session::default())))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    assert!(send(
        &window,
        "http://tauri.localhost",
        json!({"action":"export_share","id":1})
    )
    .is_err());
}

#[test]
fn remote_sharing_ipc_rejects_invalid_code_unconfirmed_revocation_and_remote_origin() {
    let shared = Arc::new(Mutex::new(Session::default()));
    let app = mock_builder()
        .manage(shared.clone())
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let id = "01010101-0101-0101-0101-010101010101";
    let mut publish = json!({"action":"publish_remote_share","origin":"https://example.invalid","token":"synthetic-token","share_id":id,"vault_id":id,"recipient":id,"expires_at":"invalid","code":"A".repeat(64),"confirmed":false});
    assert!(send(&window, "https://other.invalid", publish.clone()).is_err());
    assert!(send(&window, "http://tauri.localhost", publish.clone())
        .unwrap_err()
        .as_str()
        .unwrap()
        .contains("Confirma"));
    publish["confirmed"] = json!(true);
    assert!(send(&window, "http://tauri.localhost", publish.clone()).is_err());
    publish["path"] = json!("untrusted.eyrax-share");
    assert!(serde_json::from_value::<DesktopAction>(publish).is_err());
    let read = json!({"action":"read_remote_share","origin":"https://example.invalid","token":"synthetic-token","share_id":id,"code":"invalid"});
    assert!(send(&window, "https://other.invalid", read.clone()).is_err());
    assert!(send(&window, "http://tauri.localhost", read)
        .unwrap_err()
        .as_str()
        .unwrap()
        .contains("64"));
    let revoke = json!({"action":"revoke_remote_share","origin":"https://example.invalid","token":"synthetic-token","share_id":id,"confirmed":false});
    assert!(send(&window, "http://tauri.localhost", revoke)
        .unwrap_err()
        .as_str()
        .unwrap()
        .contains("Confirma"));
    assert!(shared.lock().unwrap().summary().is_err());
    assert!(serde_json::from_value::<DesktopAction>(json!({"action":"read_remote_share","origin":"https://example.invalid","token":"synthetic-token","share_id":id,"code":"A".repeat(64),"path":"untrusted"})).is_err());
}

#[test]
fn import_rejects_frontend_paths_and_dirty_session_before_selectors() {
    for field in ["source", "destination", "json"] {
        let mut request = json!({"action":"import_json","master":"master-fictitious-ipc-only"});
        request[field] = json!("untrusted");
        assert!(serde_json::from_value::<DesktopAction>(request).is_err());
    }
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"master-fictitious-ipc-only",
        )
        .unwrap();
    session
        .add_login("Conservar", "", "", "password-fictitious")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    assert!(send(
        &window,
        origin,
        json!({"action":"import_json","master":"master-fictitious-import"})
    )
    .is_err());
    let after = send(&window, origin, json!({"action":"list"})).unwrap();
    assert_eq!(before, after);
}

#[test]
fn ipc_expired_session_cannot_be_revealed_and_resumes_only_with_master() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    let master = b"master-fictitious-idle-only";
    session
        .create(&folder.path().join("initial.eyrax"), master)
        .unwrap();
    let id = session
        .add_login("Pendiente", "", "", "fictitious-unsaved")
        .unwrap();
    session.record_activity(Instant::now() - IDLE_TIMEOUT);
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    assert_eq!(
        send(&window, origin, json!({"action":"reveal","id":id})).unwrap()["kind"],
        "suspended"
    );
    assert_eq!(
        send(&window, origin, json!({"action":"activity"})).unwrap()["kind"],
        "suspended"
    );
    assert!(send(
        &window,
        origin,
        json!({"action":"resume","master":"incorrect-fictitious"})
    )
    .is_err());
    assert_eq!(
        send(&window, origin, json!({"action":"state"})).unwrap()["kind"],
        "suspended"
    );
    let resumed = send(
        &window,
        origin,
        json!({"action":"resume","master":String::from_utf8_lossy(master)}),
    )
    .unwrap();
    assert_eq!(resumed["value"]["dirty"], true);
    assert_eq!(
        send(&window, origin, json!({"action":"reveal","id":id})).unwrap()["value"]["value"],
        "fictitious-unsaved"
    );
}

#[test]
fn ipc_idle_without_vault_repeats_privacy_notice_until_acknowledged() {
    let mut session = Session::default();
    session.record_activity(Instant::now() - IDLE_TIMEOUT);
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    assert_eq!(
        send(&window, origin, json!({"action":"state"})).unwrap()["kind"],
        "privacy_expired"
    );
    assert_eq!(
        send(&window, origin, json!({"action":"state"})).unwrap()["kind"],
        "privacy_expired"
    );
    assert_eq!(
        send(&window, origin, json!({"action":"acknowledge_privacy"})).unwrap()["kind"],
        "ready"
    );
    assert_eq!(
        send(&window, origin, json!({"action":"state"})).unwrap()["kind"],
        "ready"
    );
    assert!(send(
        &window,
        origin,
        json!({"action":"resume","master":"fictitious-no-vault"})
    )
    .is_err());
}
#[test]
fn downloads_reject_paths_and_locked_or_dirty_sessions_before_selectors() {
    let request = json!({"action":"download","origin":"https://example.invalid","token":"synthetic-token","vault_id":"01010101-0101-0101-0101-010101010101","device_id":"02020202-0202-0202-0202-020202020202","code":"07".repeat(32)});
    let mut upload = request.clone();
    upload["action"] = json!("upload");
    upload["retry"] = json!(false);
    for field in ["package", "pending", "destination"] {
        let mut extra = upload.clone();
        extra[field] = json!("untrusted-path");
        assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
    }
    let mut extra = request.clone();
    extra["package"] = json!("untrusted.eyrax-key");
    assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(Session::default())))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    assert!(send(&window, origin, request.clone()).is_err());
    assert!(send(&window, origin, upload.clone()).is_err());
    let folder = tempfile::tempdir().unwrap();
    {
        let shared = app.state::<Shared>();
        let mut session = shared.lock().unwrap();
        session
            .create(
                &folder.path().join("initial.eyrax"),
                b"fictitious-ipc-sync-master",
            )
            .unwrap();
        session
            .add_login("Pendiente", "", "", "fictitious-only")
            .unwrap();
    }
    assert!(send(&window, origin, request).is_err());
    assert!(send(&window, origin, upload).is_err());
    assert_eq!(
        send(&window, origin, json!({"action":"list"})).unwrap()["value"]["entries"][0]["title"],
        "Pendiente"
    );
}
#[test]
fn device_revocation_requires_confirmation_and_cannot_accept_owner_override() {
    let request = json!({"action":"manage_device","origin":"https://example.invalid","token":"synthetic-admin-token","device_id":"01010101-0101-0101-0101-010101010101","revoke":true,"confirmed":false});
    let mut extra = request.clone();
    extra["owner_id"] = json!("untrusted-owner");
    assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("initial.eyrax"),
            b"fictitious-device-ipc-master",
        )
        .unwrap();
    session
        .add_login("Conservar", "", "", "fictitious-only")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    let error = send(&window, origin, request).unwrap_err();
    assert!(error.to_string().contains("Confirma explícitamente"));
    assert_eq!(
        before,
        send(&window, origin, json!({"action":"list"})).unwrap()
    );
}
#[test]
fn packages_require_confirmation_and_reject_frontend_paths_before_selectors() {
    let create = json!({"action":"create_sync_package","vault_id":"01010101-0101-0101-0101-010101010101","device_id":"02020202-0202-0202-0202-020202020202","confirmed":false});
    let transfer = json!({"action":"transfer_sync_package","vault_id":"01010101-0101-0101-0101-010101010101","device_id":"02020202-0202-0202-0202-020202020202","target_device_id":"invalid","code":"07".repeat(32)});
    for request in [&create, &transfer] {
        for field in ["source", "destination"] {
            let mut extra = request.clone();
            extra[field] = json!("untrusted-path");
            assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
        }
    }
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("vault.eyrax"),
            b"fictitious-package-ipc-master",
        )
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    assert!(send(&window, origin, create)
        .unwrap_err()
        .to_string()
        .contains("bóveda remota es nueva"));
    assert!(send(&window, origin, transfer).is_err());
    assert_eq!(
        before,
        send(&window, origin, json!({"action":"list"})).unwrap()
    );
}
#[test]
fn conflict_copy_requires_checkpoint_and_rejects_frontend_destination() {
    let request = json!({"action":"download_conflict_copy","origin":"https://example.invalid","token":"synthetic-token","vault_id":"01010101-0101-0101-0101-010101010101","device_id":"02020202-0202-0202-0202-020202020202","code":"07".repeat(32)});
    let mut extra = request.clone();
    extra["destination"] = json!("untrusted.eyrax");
    assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("vault.eyrax"),
            b"fictitious-conflict-ipc-master",
        )
        .unwrap();
    session
        .add_login("Conservar", "", "", "fictitious-only")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    assert_eq!(before["value"]["has_sync_checkpoint"], false);
    assert!(send(&window, origin, request)
        .unwrap_err()
        .to_string()
        .contains("checkpoint"));
    assert_eq!(
        before,
        send(&window, origin, json!({"action":"list"})).unwrap()
    );
}
#[test]
fn comparison_rejects_frontend_paths_and_missing_checkpoint_without_mutation() {
    let request = json!({"action":"compare_snapshot","master":"fictitious-copy-master"});
    let mut extra = request.clone();
    extra["path"] = json!("untrusted.eyrax");
    assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("vault.eyrax"),
            b"fictitious-comparison-ipc-master",
        )
        .unwrap();
    session
        .add_login("Conservar", "", "", "fictitious-only")
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    assert!(send(&window, origin, request)
        .unwrap_err()
        .to_string()
        .contains("checkpoint"));
    assert_eq!(
        before,
        send(&window, origin, json!({"action":"list"})).unwrap()
    );
}
#[test]
fn resolution_requests_reject_paths_untyped_choices_and_unknown_reviews() {
    let request =
        json!({"action":"apply_resolution","id":"a".repeat(32),"choices":[],"confirmed":true});
    for field in ["backup", "destination"] {
        let mut extra = request.clone();
        extra[field] = json!("untrusted.eyrax");
        assert!(serde_json::from_value::<DesktopAction>(extra).is_err());
    }
    let mut invalid = request.clone();
    invalid["choices"] =
        json!([{"id":1,"side":"copy","password_confirmed":true,"password":"untrusted"}]);
    assert!(serde_json::from_value::<DesktopAction>(invalid).is_err());
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("vault.eyrax"),
            b"fictitious-resolution-ipc-master",
        )
        .unwrap();
    let app = mock_builder()
        .manage(Arc::new(Mutex::new(session)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let origin = "http://tauri.localhost";
    let before = send(&window, origin, json!({"action":"list"})).unwrap();
    assert!(send(&window, origin, request)
        .unwrap_err()
        .to_string()
        .contains("revisión de resolución"));
    assert!(send(
        &window,
        origin,
        json!({"action":"prepare_resolution","master":"fictitious-copy-master"})
    )
    .unwrap_err()
    .to_string()
    .contains("checkpoint"));
    assert_eq!(
        send(
            &window,
            origin,
            json!({"action":"cancel_resolution","id":"a".repeat(32)})
        )
        .unwrap()["kind"],
        "ready"
    );
    assert_eq!(
        before,
        send(&window, origin, json!({"action":"list"})).unwrap()
    );
}
