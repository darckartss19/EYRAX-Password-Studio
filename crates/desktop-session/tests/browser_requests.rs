use eyrax_desktop_session::browser_requests::{Inbox, PageContext};
use std::time::{Duration, Instant};

const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
fn page() -> PageContext {
    serde_json::from_value(serde_json::json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1",
        "origin":"https://example.invalid","form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,
        "action":"https://example.invalid/login","method":"post"}})).unwrap()
}

#[test]
fn inbox_is_single_pending_expires_and_cancels_only_matching_request() {
    let mut inbox = Inbox::default();
    let now = Instant::now();
    let first = inbox.enqueue(ID, page(), now).unwrap();
    assert_eq!(first.id.len(), 32);
    let owner = inbox.context_for_owner(&first.id, now).unwrap();
    assert_eq!(owner.extension_id, ID);
    assert_eq!(
        data_encoding::HEXLOWER.encode(&owner.connection_id),
        first.id
    );
    assert_eq!(owner.window_id, 2);
    assert!(inbox.context_for_owner("wrong-id", now).is_none());
    assert!(inbox.enqueue(ID, page(), now).is_err());
    assert!(!inbox.cancel("wrong-id", now));
    assert_eq!(inbox.pending(now).unwrap().id, first.id);
    assert!(inbox.cancel(&first.id, now));
    assert!(inbox.pending(now).is_none());
    let next = inbox.enqueue(ID, page(), now).unwrap();
    assert_ne!(next.id, first.id);
    assert!(inbox.pending(now + Duration::from_secs(29)).is_some());
    assert!(inbox.pending(now + Duration::from_secs(30)).is_none());
    assert!(!inbox.cancel(&next.id, now + Duration::from_secs(30)));
}

#[test]
fn page_cannot_choose_owner_identity_approval_or_vault_entry() {
    let base = serde_json::to_value(page()).unwrap();
    for field in [
        "confirmed",
        "entryId",
        "extensionId",
        "connectionId",
        "password",
    ] {
        let mut value = base.clone();
        value[field] = serde_json::json!(true);
        assert!(
            serde_json::from_value::<PageContext>(value).is_err(),
            "{field}"
        );
    }
    let now = Instant::now();
    let mut inbox = Inbox::default();
    let mut changed = page();
    changed.origin = "http://example.invalid".into();
    assert!(inbox.enqueue(ID, changed, now).is_err());
    let mut changed = page();
    changed.form.action = "https://other.invalid/login".into();
    assert!(inbox.enqueue(ID, changed, now).is_err());
    assert!(inbox.enqueue("not-an-extension", page(), now).is_err());
    assert!(inbox.pending(now).is_none());
}

#[test]
fn backwards_time_drops_request_and_summary_contains_no_credential_fields() {
    let now = Instant::now();
    let mut inbox = Inbox::default();
    let view = inbox.enqueue(ID, page(), now).unwrap();
    let value = serde_json::to_value(view).unwrap();
    assert!(value.get("password").is_none());
    assert!(value.get("entryId").is_none());
    assert!(inbox.pending(now - Duration::from_secs(1)).is_none());
}
