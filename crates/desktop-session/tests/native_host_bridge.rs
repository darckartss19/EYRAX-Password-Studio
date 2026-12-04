use eyrax_desktop_session::{
    native_messaging::{read_frame, write_frame},
    Session,
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
#[ignore = "Requires synthetic extension ID build; waits for process deadline"]
fn real_host_exits_with_an_inactive_input_pipe_still_open() {
    assert_eq!(
        option_env!("EYRAX_EXTENSION_ID"),
        Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_eyrax-native-host"))
        .arg("chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    let mut expired = false;
    while std::time::Instant::now() < deadline {
        if child.try_wait().unwrap().is_some() {
            expired = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    if !expired {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(expired, "native host did not enforce process budget");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
#[ignore = "Requires synthetic extension ID build; only fictitious credentials"]
fn real_host_collects_only_owner_approved_credential_and_never_replays() {
    use std::sync::{Arc, Mutex};
    use std::time::Instant;
    const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert_eq!(option_env!("EYRAX_EXTENSION_ID"), Some(ID));
    let folder = tempfile::tempdir().unwrap();
    let shared = Arc::new(Mutex::new(Session::default()));
    let (package, entry) = {
        let mut session = shared.lock().unwrap();
        session
            .create(
                &folder.path().join("real-host-approval.eyrax"),
                b"fictitious-master",
            )
            .unwrap();
        let entry = session
            .add_login(
                "Demo",
                "synthetic-user",
                "https://example.invalid",
                "fictitious-password",
            )
            .unwrap();
        (
            session
                .start_shared_browser_pairing(ID, true, Arc::downgrade(&shared))
                .unwrap(),
            entry,
        )
    };
    let transact = |request: serde_json::Value| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_eyrax-native-host"))
            .arg(format!("chrome-extension://{ID}/"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = Vec::new();
        write_frame(&mut input, &serde_json::to_vec(&request).unwrap()).unwrap();
        child.stdin.take().unwrap().write_all(&input).unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.stderr.is_empty());
        if result.status.success() {
            let mut stdout = std::io::Cursor::new(result.stdout);
            let reply = read_frame(&mut stdout).unwrap().unwrap();
            assert!(read_frame(&mut stdout).unwrap().is_none());
            Some(serde_json::from_slice::<serde_json::Value>(&reply).unwrap())
        } else {
            assert!(result.stdout.is_empty());
            None
        }
    };
    let mode =
        transact(serde_json::json!({"action":"bridge_status","version":1,"pairing":&*package}))
            .unwrap();
    assert_eq!(mode["state"], "paired_bridge");
    let page = serde_json::json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-real-host","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}});
    let pending = transact(
        serde_json::json!({"action":"prepare_fill","version":1,"pairing":&*package,"page":page}),
    )
    .unwrap();
    let ticket = pending["request_id"].as_str().unwrap();
    let fetch = serde_json::json!({"action":"fetch_fill","version":1,"pairing":&*package,"request_id":ticket,"page":page});
    let waiting = transact(fetch.clone()).unwrap();
    assert_eq!(waiting["state"], "pending_owner");
    assert!(waiting.get("password").is_none());
    let mut forged = fetch.clone();
    forged["confirmed"] = serde_json::json!(true);
    assert!(transact(forged).is_none());
    {
        let mut session = shared.lock().unwrap();
        let now = Instant::now();
        let review = session.prepare_browser_request(ticket, entry, now).unwrap();
        session
            .approve_browser_request(ticket, &review.approval_id, true, now)
            .unwrap();
    }
    let credential = transact(fetch.clone()).unwrap();
    assert_eq!(
        credential,
        serde_json::json!({"version":1,"state":"credential","request_id":ticket,"username":"synthetic-user","password":"fictitious-password"})
    );
    assert!(transact(fetch).is_none());
    let pending = transact(
        serde_json::json!({"action":"prepare_fill","version":1,"pairing":&*package,"page":page}),
    )
    .unwrap();
    let ticket = pending["request_id"].as_str().unwrap();
    {
        let mut session = shared.lock().unwrap();
        let now = Instant::now();
        let review = session.prepare_browser_request(ticket, entry, now).unwrap();
        session
            .approve_browser_request(ticket, &review.approval_id, true, now)
            .unwrap();
    }
    let adapter = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../extensions/browser/test_host_adapter.mjs");
    let mut node = Command::new("node")
        .arg(adapter)
        .arg(env!("CARGO_BIN_EXE_eyrax-native-host"))
        .arg(ID)
        .arg("collect")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    node.stdin
        .take()
        .unwrap()
        .write_all(
            &serde_json::to_vec(
                &serde_json::json!({"pairing":&*package,"ticket":ticket,"page":page}),
            )
            .unwrap(),
        )
        .unwrap();
    let output = node.wait_with_output().unwrap();
    assert!(output.status.success(), "JS credential adapter failed");
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("runtime API ADAPTED"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("fictitious-password"));
    assert!(shared
        .lock()
        .unwrap()
        .pending_browser_request()
        .unwrap()
        .is_none());
    shared.lock().unwrap().stop_browser_pairing();
}

#[test]
#[ignore = "Requires EYRAX_EXTENSION_ID=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa synthetic build"]
fn real_native_process_uses_pairing_package_over_mutual_tls() {
    const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert_eq!(option_env!("EYRAX_EXTENSION_ID"), Some(ID));
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("bridge.eyrax"),
            b"fictitious-host-session-master",
        )
        .unwrap();
    let package = session.start_browser_pairing(ID, true).unwrap();
    let request = serde_json::to_vec(&serde_json::json!({"action":"bridge_status","version":1,
        "pairing":&*package}))
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_eyrax-native-host"))
        .arg(format!("chrome-extension://{ID}/"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = Vec::new();
    write_frame(&mut input, &request).unwrap();
    child.stdin.take().unwrap().write_all(&input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let mut stdout = std::io::Cursor::new(output.stdout);
    assert_eq!(
        read_frame(&mut stdout).unwrap().unwrap().as_slice(),
        br#"{"version":1,"state":"paired_diagnostic","vault_connected":false}"#
    );
    assert!(read_frame(&mut stdout).unwrap().is_none());
    let transact = |request: serde_json::Value| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_eyrax-native-host"))
            .arg(format!("chrome-extension://{ID}/"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = Vec::new();
        write_frame(&mut input, &serde_json::to_vec(&request).unwrap()).unwrap();
        child.stdin.take().unwrap().write_all(&input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let mut stdout = std::io::Cursor::new(output.stdout);
        let reply = read_frame(&mut stdout).unwrap().unwrap();
        assert!(read_frame(&mut stdout).unwrap().is_none());
        serde_json::from_slice::<serde_json::Value>(&reply).unwrap()
    };
    let pending = transact(
        serde_json::json!({"action":"prepare_fill","version":1,"pairing":&*package,
        "page":{"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-real-host","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}}),
    );
    assert_eq!(pending["state"], "pending_owner");
    let id = pending["request_id"].as_str().unwrap();
    assert_eq!(session.pending_browser_request().unwrap().unwrap().id, id);
    let cancelled = transact(
        serde_json::json!({"action":"cancel_fill","version":1,"pairing":&*package,"request_id":id}),
    );
    assert_eq!(cancelled["cancelled"], true);
    assert!(session.pending_browser_request().unwrap().is_none());
    let adapter = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../extensions/browser/test_host_adapter.mjs");
    let mut node = Command::new("node")
        .arg(adapter)
        .arg(env!("CARGO_BIN_EXE_eyrax-native-host"))
        .arg(ID)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    node.stdin
        .take()
        .unwrap()
        .write_all(package.as_bytes())
        .unwrap();
    let result = node.wait_with_output().unwrap();
    assert!(result.status.success(), "JS/native adapter failed");
    assert!(result.stderr.is_empty());
    assert!(String::from_utf8_lossy(&result.stdout).contains("runtime API ADAPTED"));
    session.stop_browser_pairing();
    assert!(eyrax_desktop_session::browser_channel::connect(package.as_bytes(), ID).is_err());
}
