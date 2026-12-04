use eyrax_desktop_session::{
    browser_channel::connect,
    native_messaging::{read_frame, write_frame},
    Session,
};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::Instant,
};

#[test]
#[ignore = "Requires synthetic extension build, EYRAX_TEST_PYTHON and Playwright runtime"]
fn approved_session_through_native_host_and_collection_module_fills_real_dom_once() {
    const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert_eq!(option_env!("EYRAX_EXTENSION_ID"), Some(ID));
    let python =
        std::env::var_os("EYRAX_TEST_PYTHON").expect("Set explicit Playwright Python runtime");
    let folder = tempfile::tempdir().unwrap();
    let shared = Arc::new(Mutex::new(Session::default()));
    let (package, entry) = {
        let mut session = shared.lock().unwrap();
        session
            .create(
                &folder.path().join("dom-integration.eyrax"),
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
    let page = serde_json::json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-collection","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}});
    let mut channel = connect(package.as_bytes(), ID).unwrap();
    write_frame(
        &mut channel,
        &serde_json::to_vec(&serde_json::json!({"action":"prepare_fill","version":1,"page":page}))
            .unwrap(),
    )
    .unwrap();
    let pending: serde_json::Value =
        serde_json::from_slice(&read_frame(&mut channel).unwrap().unwrap()).unwrap();
    let ticket = pending["request_id"].as_str().unwrap();
    {
        let mut session = shared.lock().unwrap();
        let now = Instant::now();
        let review = session.prepare_browser_request(ticket, entry, now).unwrap();
        session
            .approve_browser_request(ticket, &review.approval_id, true, now)
            .unwrap();
    }
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../extensions/browser/test_collection.py");
    let mut browser = Command::new(python)
        .arg(script)
        .arg("--host")
        .arg(env!("CARGO_BIN_EXE_eyrax-native-host"))
        .arg("--id")
        .arg(ID)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    browser
        .stdin
        .take()
        .unwrap()
        .write_all(
            &serde_json::to_vec(
                &serde_json::json!({"pairing":&*package,"ticket":ticket,"page":page}),
            )
            .unwrap(),
        )
        .unwrap();
    let result = browser.wait_with_output().unwrap();
    assert!(result.status.success(), "real DOM adapter failed");
    assert!(result.stderr.is_empty());
    assert!(String::from_utf8_lossy(&result.stdout).contains("host REAL"));
    assert!(!String::from_utf8_lossy(&result.stdout).contains("fictitious-password"));
    assert!(shared
        .lock()
        .unwrap()
        .pending_browser_request()
        .unwrap()
        .is_none());
    shared.lock().unwrap().stop_browser_pairing();
}
