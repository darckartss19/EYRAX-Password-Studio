use eyrax_desktop_session::{Session, SessionError};
use eyrax_vault::browser_fill::{Context, FormTarget};
use std::time::Instant;

fn enqueue_request(package: &str) -> String {
    use eyrax_desktop_session::{
        browser_channel::connect,
        native_messaging::{read_frame, write_frame},
    };
    let mut channel = connect(package.as_bytes(), &"a".repeat(32)).unwrap();
    write_frame(&mut channel,&serde_json::to_vec(&serde_json::json!({"action":"prepare_fill","version":1,
        "page":{"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}})).unwrap()).unwrap();
    let reply: serde_json::Value =
        serde_json::from_slice(&read_frame(&mut channel).unwrap().unwrap()).unwrap();
    reply["request_id"].as_str().unwrap().to_owned()
}

#[test]
fn approval_handle_is_fresh_owner_only_and_fetch_revalidates_before_one_use_release() {
    use eyrax_desktop_session::browser_requests::PageContext;
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(&folder.path().join("approve.eyrax"), b"fictitious-master")
        .unwrap();
    let entry = session
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid",
            "fictitious-password",
        )
        .unwrap();
    let package = session
        .start_browser_pairing(&"a".repeat(32), true)
        .unwrap();
    let ticket = enqueue_request(&package);
    let now = Instant::now();
    let page:PageContext=serde_json::from_value(serde_json::json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}})).unwrap();
    assert!(session
        .fetch_browser_credential(&ticket, &page, now)
        .unwrap()
        .is_none());
    let first = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    let second = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert_ne!(first.approval_id, second.approval_id);
    assert!(session
        .approve_browser_request(&ticket, &first.approval_id, true, now)
        .is_err());
    assert!(session
        .fetch_browser_credential(&ticket, &page, now)
        .unwrap()
        .is_none());
    let review = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert!(session
        .approve_browser_request(&ticket, &review.approval_id, false, now)
        .is_err());
    let review = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    session
        .approve_browser_request(&ticket, &review.approval_id, true, now)
        .unwrap();
    let mut changed = page.clone();
    changed.document_id = "doc-2".into();
    assert!(session
        .fetch_browser_credential(&ticket, &changed, now)
        .is_err());
    assert!(session
        .fetch_browser_credential(&ticket, &page, now)
        .unwrap()
        .is_none());
    let review = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    session
        .approve_browser_request(&ticket, &review.approval_id, true, now)
        .unwrap();
    session
        .edit(
            entry,
            ["Edited", "synthetic-user", "https://example.invalid"],
        )
        .unwrap();
    assert!(session
        .fetch_browser_credential(&ticket, &page, now)
        .is_err());
    let review = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    session
        .approve_browser_request(&ticket, &review.approval_id, true, now)
        .unwrap();
    let credential = session
        .fetch_browser_credential(&ticket, &page, now)
        .unwrap()
        .unwrap();
    assert_eq!(credential.password, "fictitious-password");
    assert!(session
        .fetch_browser_credential(&ticket, &page, now)
        .is_err());
}

#[test]
fn owner_review_binds_authenticated_ticket_and_consumes_explicit_release() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(&folder.path().join("owner.eyrax"), b"fictitious-master")
        .unwrap();
    let entry = session
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid",
            "fictitious-password",
        )
        .unwrap();
    let other = session
        .add_login(
            "Other",
            "other",
            "https://other.invalid",
            "fictitious-other-password",
        )
        .unwrap();
    let package = session
        .start_browser_pairing(&"a".repeat(32), true)
        .unwrap();
    let ticket = enqueue_request(&package);
    let now = Instant::now();
    assert!(session
        .prepare_browser_request(&ticket, other, now)
        .is_err());
    let review = session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert_eq!(review.request.id, ticket);
    assert_eq!(review.entry.id, entry);
    let json = serde_json::to_string(&review).unwrap();
    assert!(!json.contains("fictitious-password"));
    assert!(!json.contains("connection_id"));
    assert!(session
        .release_browser_request("wrong-ticket", true, now)
        .is_err());
    assert!(session.release_browser_request(&ticket, true, now).is_err());
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert!(session.release_browser_fill(&context(), true, now).is_err());
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert!(session
        .release_browser_request(&ticket, false, now)
        .is_err());
    assert!(session.release_browser_request(&ticket, true, now).is_err());
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    let credential = session.release_browser_request(&ticket, true, now).unwrap();
    assert_eq!(credential.username, "synthetic-user");
    assert_eq!(credential.password, "fictitious-password");
    assert!(session.pending_browser_request().unwrap().is_none());
    assert!(session.release_browser_request(&ticket, true, now).is_err());
}

#[test]
fn owner_ticket_review_rejects_revision_expiry_cancellation_and_revocation() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(&folder.path().join("stale.eyrax"), b"fictitious-master")
        .unwrap();
    let entry = session
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid",
            "fictitious-password",
        )
        .unwrap();
    let package = session
        .start_browser_pairing(&"a".repeat(32), true)
        .unwrap();
    let ticket = enqueue_request(&package);
    let now = Instant::now();
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    session
        .edit(
            entry,
            ["Changed", "synthetic-user", "https://example.invalid"],
        )
        .unwrap();
    assert!(session.release_browser_request(&ticket, true, now).is_err());
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert!(session
        .release_browser_request(&ticket, true, now + std::time::Duration::from_secs(31))
        .is_err());
    let ticket = enqueue_request(&package);
    let now = Instant::now();
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    assert!(session.cancel_browser_request(&ticket).unwrap());
    let replacement = enqueue_request(&package);
    let now = Instant::now();
    assert_ne!(ticket, replacement);
    assert!(session.release_browser_request(&ticket, true, now).is_err());
    session
        .prepare_browser_request(&replacement, entry, now)
        .unwrap();
    session.stop_browser_pairing();
    assert!(session
        .release_browser_request(&replacement, true, now)
        .is_err());
    let package = session
        .start_browser_pairing(&"a".repeat(32), true)
        .unwrap();
    let ticket = enqueue_request(&package);
    let now = Instant::now();
    session
        .prepare_browser_request(&ticket, entry, now)
        .unwrap();
    session.lock(true).unwrap();
    assert!(session.release_browser_request(&ticket, true, now).is_err());
}

fn context() -> Context {
    Context {
        extension_id: "a".repeat(32),
        connection_id: [7; 16],
        tab_id: 1,
        window_id: 1,
        frame_id: 0,
        document_id: "document-1".into(),
        origin: "https://example.invalid".into(),
        form: FormTarget {
            form_index: 0,
            username_index: 0,
            password_index: 1,
            action: "https://example.invalid/login".into(),
            method: "post".into(),
        },
    }
}

#[test]
fn approved_request_cannot_release_after_cancel_stop_lock_suspend_or_expiry() {
    for action in [
        "cancel_review",
        "cancel_request",
        "stop",
        "lock",
        "suspend",
        "expire",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let mut session = Session::default();
        session
            .create(
                &folder.path().join("revoked-approval.eyrax"),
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
        let package = session
            .start_browser_pairing(&"a".repeat(32), true)
            .unwrap();
        let ticket = enqueue_request(&package);
        let now = Instant::now();
        let review = session
            .prepare_browser_request(&ticket, entry, now)
            .unwrap();
        let page = review.request.page;
        session
            .approve_browser_request(&ticket, &review.approval_id, true, now)
            .unwrap();
        match action {
            "cancel_review" => session.cancel_browser_fill(),
            "cancel_request" => {
                assert!(session.cancel_browser_request(&ticket).unwrap());
            }
            "stop" => session.stop_browser_pairing(),
            "lock" => session.lock(true).unwrap(),
            "suspend" => session.suspend().unwrap(),
            "expire" => {}
            _ => unreachable!(),
        }
        let fetch_time = if action == "expire" {
            now + std::time::Duration::from_secs(31)
        } else {
            now
        };
        assert!(
            !matches!(
                session.fetch_browser_credential(&ticket, &page, fetch_time),
                Ok(Some(_))
            ),
            "{action}"
        );
        assert!(
            session
                .approve_browser_request(&ticket, &review.approval_id, true, fetch_time)
                .is_err(),
            "{action}"
        );
    }
}

#[test]
fn shared_bridge_fetches_only_after_owner_approval_and_never_waits_for_session_mutex() {
    use eyrax_desktop_session::{
        browser_channel::connect,
        native_messaging::{read_frame, write_frame},
    };
    use std::sync::{Arc, Mutex};
    let folder = tempfile::tempdir().unwrap();
    let shared = Arc::new(Mutex::new(Session::default()));
    let (package, entry) = {
        let mut session = shared.lock().unwrap();
        session
            .create(&folder.path().join("shared.eyrax"), b"fictitious-master")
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
                .start_shared_browser_pairing(&"a".repeat(32), true, Arc::downgrade(&shared))
                .unwrap(),
            entry,
        )
    };
    let mut status = connect(package.as_bytes(), &"a".repeat(32)).unwrap();
    write_frame(&mut status, br#"{"action":"status","version":1}"#).unwrap();
    let mode: serde_json::Value =
        serde_json::from_slice(&read_frame(&mut status).unwrap().unwrap()).unwrap();
    assert_eq!(
        mode,
        serde_json::json!({"version":1,"state":"paired_bridge","vault_connected":true})
    );
    let ticket = enqueue_request(&package);
    let page = serde_json::json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}});
    let fetch = |extra: bool| {
        let mut channel = connect(package.as_bytes(), &"a".repeat(32)).unwrap();
        let mut request =
            serde_json::json!({"action":"fetch_fill","version":1,"request_id":ticket,"page":page});
        if extra {
            request["confirmed"] = serde_json::json!(true)
        };
        write_frame(&mut channel, &serde_json::to_vec(&request).unwrap()).unwrap();
        read_frame(&mut channel)
    };
    let pending = fetch(false).unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&pending).unwrap()["state"],
        "pending_owner"
    );
    assert!(fetch(true).is_err());
    {
        let _guard = shared.lock().unwrap();
        let start = Instant::now();
        assert!(fetch(false).is_err());
        assert!(start.elapsed().as_secs() < 3);
    }
    {
        let mut session = shared.lock().unwrap();
        let now = Instant::now();
        let review = session
            .prepare_browser_request(&ticket, entry, now)
            .unwrap();
        session
            .approve_browser_request(&ticket, &review.approval_id, true, now)
            .unwrap();
    }
    let delivered = fetch(false).unwrap().unwrap();
    let delivered: serde_json::Value = serde_json::from_slice(&delivered).unwrap();
    assert_eq!(delivered["state"], "credential");
    assert_eq!(delivered["password"], "fictitious-password");
    assert_eq!(delivered["request_id"], ticket);
    assert!(fetch(false).is_err());
    shared.lock().unwrap().stop_browser_pairing();
}

#[test]
fn authenticated_request_can_be_reviewed_and_cancelled_by_session_owner() {
    use eyrax_desktop_session::{
        browser_channel::connect,
        native_messaging::{read_frame, write_frame},
    };
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("request.eyrax"),
            b"fictitious-session-master",
        )
        .unwrap();
    let id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let package = session.start_browser_pairing(id, true).unwrap();
    let mut channel = connect(package.as_bytes(), id).unwrap();
    let request = serde_json::json!({"action":"prepare_fill","version":1,"page":{"tabId":7,"windowId":2,
        "frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}});
    write_frame(&mut channel, &serde_json::to_vec(&request).unwrap()).unwrap();
    let reply = read_frame(&mut channel).unwrap().unwrap();
    let reply: serde_json::Value = serde_json::from_slice(&reply).unwrap();
    let request_id = reply["request_id"].as_str().unwrap();
    assert_eq!(
        session.pending_browser_request().unwrap().unwrap().id,
        request_id
    );
    assert!(session.cancel_browser_request(request_id).unwrap());
    assert!(session.pending_browser_request().unwrap().is_none());
}

#[test]
fn diagnostic_pairing_needs_owner_confirmation_and_is_revoked_with_vault() {
    use eyrax_desktop_session::browser_channel::connect;
    const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    assert!(session.start_browser_pairing(ID, true).is_err());
    assert!(session.pending_browser_request().is_err());
    session
        .create(
            &folder.path().join("pairing.eyrax"),
            b"fictitious-session-master",
        )
        .unwrap();
    assert!(session.start_browser_pairing(ID, false).is_err());
    let first = session.start_browser_pairing(ID, true).unwrap();
    assert!(session.pending_browser_request().unwrap().is_none());
    assert!(!session.cancel_browser_request("wrong-id").unwrap());
    session.stop_browser_pairing();
    assert!(connect(first.as_bytes(), ID).is_err());
    let second = session.start_browser_pairing(ID, true).unwrap();
    session.suspend().unwrap();
    assert!(connect(second.as_bytes(), ID).is_err());
    session.resume(b"fictitious-session-master").unwrap();
    let third = session.start_browser_pairing(ID, true).unwrap();
    session.lock(true).unwrap();
    assert!(connect(third.as_bytes(), ID).is_err());
}

#[test]
fn session_releases_once_and_discards_on_rejection_lock_and_suspension() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("new.eyrax"),
            b"fictitious-session-master",
        )
        .unwrap();
    let id = session
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid",
            "fictitious-password",
        )
        .unwrap();
    let now = Instant::now();
    session.prepare_browser_fill(id, context(), now).unwrap();
    let result = session.release_browser_fill(&context(), true, now).unwrap();
    assert_eq!(result.password, "fictitious-password");
    assert!(session.release_browser_fill(&context(), true, now).is_err());
    session.prepare_browser_fill(id, context(), now).unwrap();
    assert!(session
        .release_browser_fill(&context(), false, now)
        .is_err());
    assert!(session.release_browser_fill(&context(), true, now).is_err());
    session.prepare_browser_fill(id, context(), now).unwrap();
    session.suspend().unwrap();
    session.resume(b"fictitious-session-master").unwrap();
    assert!(session.release_browser_fill(&context(), true, now).is_err());
    session.prepare_browser_fill(id, context(), now).unwrap();
    session.cancel_browser_fill();
    assert!(session.release_browser_fill(&context(), true, now).is_err());
    session.prepare_browser_fill(id, context(), now).unwrap();
    session.lock(true).unwrap();
    assert!(session.release_browser_fill(&context(), true, now).is_err());
}

#[test]
fn failed_new_review_clears_old_and_pending_password_proposal_blocks_release() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    session
        .create(
            &folder.path().join("new.eyrax"),
            b"fictitious-session-master",
        )
        .unwrap();
    let id = session
        .add_login(
            "Demo",
            "synthetic-user",
            "https://example.invalid",
            "fictitious-password",
        )
        .unwrap();
    let now = Instant::now();
    session.prepare_browser_fill(id, context(), now).unwrap();
    assert!(session
        .prepare_browser_fill(u64::MAX, context(), now)
        .is_err());
    assert!(session.release_browser_fill(&context(), true, now).is_err());
    session.prepare_browser_fill(id, context(), now).unwrap();
    session.replace(id, "fictitious-proposed-password").unwrap();
    assert!(matches!(
        session.release_browser_fill(&context(), true, now),
        Err(SessionError::PendingProposal)
    ));
    session.finish(false).unwrap();
    assert!(session.release_browser_fill(&context(), true, now).is_err());
}
