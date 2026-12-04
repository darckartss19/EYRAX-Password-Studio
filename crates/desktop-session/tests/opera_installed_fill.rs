use eyrax_desktop_session::Session;
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::Instant,
};

#[test]
#[ignore = "Requires Opera GX, prepared exact-ID host and Playwright Python runtime"]
fn installed_opera_extension_requests_owner_approval_and_fills_with_real_browser_apis() {
    let python = std::env::var_os("EYRAX_TEST_PYTHON").expect("Explicit Python runtime required");
    let opera = std::env::var_os("EYRAX_TEST_OPERA").expect("Explicit Opera executable required");
    let manifest =
        std::env::var_os("EYRAX_TEST_OPERA_MANIFEST").expect("Prepared host manifest required");
    let digest =
        std::env::var_os("EYRAX_TEST_OPERA_HOST_SHA256").expect("Independent build hash required");
    let work = std::env::var_os("EYRAX_TEST_WORK").expect("Isolated workspace required");
    let host: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    let id = host["allowed_origins"][0]
        .as_str()
        .unwrap()
        .strip_prefix("chrome-extension://")
        .unwrap()
        .strip_suffix('/')
        .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let shared = Arc::new(Mutex::new(Session::default()));
    let (package, entry) = {
        let mut session = shared.lock().unwrap();
        session
            .create(
                &folder.path().join("opera-installed.eyrax"),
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
                .start_shared_browser_pairing(id, true, Arc::downgrade(&shared))
                .unwrap(),
            entry,
        )
    };
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../extensions/browser/test_opera_fill.py");
    let mut browser = Command::new(python)
        .arg(script)
        .arg("--opera")
        .arg(opera)
        .arg("--manifest")
        .arg(manifest)
        .arg("--extension-id")
        .arg(id)
        .arg("--expected-sha256")
        .arg(digest)
        .arg("--work-dir")
        .arg(work)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = browser.stdin.take().unwrap();
    let mut config = serde_json::to_vec(&serde_json::json!({"pairing":&*package})).unwrap();
    config.push(b'\n');
    input.write_all(&config).unwrap();
    input.flush().unwrap();
    let mut output = BufReader::new(browser.stdout.take().unwrap());
    let mut event = String::new();
    output.read_line(&mut event).unwrap();
    assert_eq!(
        event.trim(),
        "READY_FOR_APPROVAL",
        "Browser did not reach owner review; no secret diagnostics logged"
    );
    {
        let mut session = shared.lock().unwrap();
        let request = session.pending_browser_request().unwrap().unwrap();
        assert_eq!(request.page.origin, "https://example.invalid");
        let now = Instant::now();
        let review = session
            .prepare_browser_request(&request.id, entry, now)
            .unwrap();
        session
            .approve_browser_request(&request.id, &review.approval_id, true, now)
            .unwrap();
    }
    input.write_all(b"APPROVED\n").unwrap();
    input.flush().unwrap();
    drop(input);
    let mut result = String::new();
    output.read_to_string(&mut result).unwrap();
    let result_status = browser.wait().unwrap();
    let mut error = String::new();
    browser
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut error)
        .unwrap();
    assert!(
        result_status.success(),
        "Installed browser test failed; check owned registration receipt"
    );
    assert!(error.is_empty());
    assert!(result.contains("\"result\": \"PASS\""));
    assert!(result.contains("\"browserAPIs\": \"REAL\""));
    assert!(!result.contains("fictitious-password"));
    assert!(shared
        .lock()
        .unwrap()
        .pending_browser_request()
        .unwrap()
        .is_none());
    shared.lock().unwrap().stop_browser_pairing();
}
