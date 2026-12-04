use eyrax_desktop_session::{
    browser_channel::{connect, DiagnosticBridge, LocalServer},
    native_messaging::{read_frame, write_frame},
};

const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn authenticated_metadata_request_reaches_owner_inbox_and_is_cancellable() {
    let bridge = DiagnosticBridge::start(ID).unwrap();
    let package = bridge.export_package().unwrap();
    let request = serde_json::json!({"action":"prepare_fill","version":1,"page":{"tabId":7,"windowId":2,
        "frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
        "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}});
    let mut channel = connect(&package, ID).unwrap();
    write_frame(&mut channel, &serde_json::to_vec(&request).unwrap()).unwrap();
    let reply = read_frame(&mut channel).unwrap().unwrap();
    let reply: serde_json::Value = serde_json::from_slice(&reply).unwrap();
    assert_eq!(reply["state"], "pending_owner");
    let id = reply["request_id"].as_str().unwrap();
    let view = bridge.pending_request().unwrap();
    assert_eq!(view.id, id);
    assert_eq!(view.page.window_id, 2);
    let mut invalid = request.clone();
    invalid["page"]["confirmed"] = serde_json::json!(true);
    let mut rejected = connect(&package, ID).unwrap();
    write_frame(&mut rejected, &serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert!(read_frame(&mut rejected).is_err());
    assert_eq!(bridge.pending_request().unwrap().id, id);
    for (cancel_id, expected) in [("wrong-id", false), (id, true)] {
        let mut channel = connect(&package, ID).unwrap();
        write_frame(
            &mut channel,
            &serde_json::to_vec(
                &serde_json::json!({"action":"cancel_fill","version":1,"request_id":cancel_id}),
            )
            .unwrap(),
        )
        .unwrap();
        let reply = read_frame(&mut channel).unwrap().unwrap();
        let reply: serde_json::Value = serde_json::from_slice(&reply).unwrap();
        assert_eq!(reply["cancelled"], expected);
    }
    assert!(bridge.pending_request().is_none());
    let mut channel = connect(&package, ID).unwrap();
    write_frame(&mut channel, &serde_json::to_vec(&request).unwrap()).unwrap();
    let reply = read_frame(&mut channel).unwrap().unwrap();
    let reply: serde_json::Value = serde_json::from_slice(&reply).unwrap();
    let id = reply["request_id"].as_str().unwrap();
    assert!(bridge.cancel_request(id));
    assert!(bridge.pending_request().is_none());
}

#[test]
fn silent_peer_has_a_short_handshake_deadline() {
    let server = LocalServer::bind(ID).unwrap();
    let package: serde_json::Value =
        serde_json::from_slice(&server.export_package().unwrap()).unwrap();
    let peer = std::net::TcpStream::connect((
        std::net::Ipv4Addr::LOCALHOST,
        package["port"].as_u64().unwrap() as u16,
    ))
    .unwrap();
    let start = std::time::Instant::now();
    assert!(server.accept().is_err());
    assert!(start.elapsed() < std::time::Duration::from_secs(8));
    drop(peer);
}

#[test]
fn diagnostic_worker_replies_without_vault_and_drop_revokes_pairing() {
    let bridge = DiagnosticBridge::start(ID).unwrap();
    let package = bridge.export_package().unwrap();
    for _ in 0..2 {
        let mut channel = connect(&package, ID).unwrap();
        write_frame(&mut channel, br#"{"action":"status","version":1}"#).unwrap();
        assert_eq!(
            read_frame(&mut channel).unwrap().unwrap().as_slice(),
            br#"{"version":1,"state":"paired_diagnostic","vault_connected":false}"#
        );
    }
    drop(bridge);
    assert!(connect(&package, ID).is_err());
}

#[test]
fn mutual_tls_round_trip_uses_only_explicit_pairing_package() {
    let server = LocalServer::bind(ID).unwrap();
    let package = server.export_package().unwrap();
    let worker = std::thread::spawn(move || {
        let mut channel = server.accept().unwrap();
        let request = read_frame(&mut channel).unwrap().unwrap();
        assert_eq!(request.as_slice(), b"diagnostic-request");
        write_frame(&mut channel, b"diagnostic-response").unwrap();
    });
    let mut channel = connect(&package, ID).unwrap();
    write_frame(&mut channel, b"diagnostic-request").unwrap();
    assert_eq!(
        read_frame(&mut channel).unwrap().unwrap().as_slice(),
        b"diagnostic-response"
    );
    worker.join().unwrap();
}

#[test]
fn wrong_certificate_or_client_key_cannot_authenticate() {
    for field in [
        "server_certificate",
        "client_certificate",
        "client_key",
        "client_identity",
    ] {
        let server = LocalServer::bind(ID).unwrap();
        let other = LocalServer::bind(ID).unwrap();
        let mut package: serde_json::Value =
            serde_json::from_slice(&server.export_package().unwrap()).unwrap();
        let other_package: serde_json::Value =
            serde_json::from_slice(&other.export_package().unwrap()).unwrap();
        if field == "client_identity" {
            package["client_certificate"] = other_package["client_certificate"].clone();
            package["client_key"] = other_package["client_key"].clone();
        } else {
            package[field] = other_package[field].clone();
        }
        let worker = std::thread::spawn(move || server.accept().is_err());
        let attempt = connect(&serde_json::to_vec(&package).unwrap(), ID);
        // A TLS client may observe rejection only on its first application read.
        let rejected = match attempt {
            Err(_) => true,
            Ok(mut channel) => read_frame(&mut channel).is_err(),
        };
        assert!(rejected, "{field}");
        assert!(worker.join().unwrap(), "{field}");
    }
}

#[test]
fn revocation_stops_active_channel_and_discards_buffered_requests() {
    use std::sync::{mpsc, Arc};
    let server = Arc::new(LocalServer::bind(ID).unwrap());
    let package = server.export_package().unwrap();
    let owned = server.clone();
    let (ready_tx, ready_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let mut channel = owned.accept().unwrap();
        assert_eq!(
            read_frame(&mut channel).unwrap().unwrap().as_slice(),
            b"first"
        );
        ready_tx.send(()).unwrap();
        go_rx.recv().unwrap();
        assert!(read_frame(&mut channel).is_err());
        assert!(write_frame(&mut channel, b"denied").is_err());
    });
    let mut client = connect(&package, ID).unwrap();
    write_frame(&mut client, b"first").unwrap();
    write_frame(&mut client, b"must-not-release").unwrap();
    ready_rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    server.revoke();
    server.revoke(); // Idempotent.
    assert!(server.export_package().is_err());
    assert!(server.accept().is_err());
    go_tx.send(()).unwrap();
    worker.join().unwrap();
    drop(server);
    assert!(connect(&package, ID).is_err());
}

#[test]
fn package_is_bounded_versioned_and_extension_specific() {
    assert!(LocalServer::bind("not-an-extension-id").is_err());
    assert!(connect(&vec![0; 16385], ID).is_err());
    let server = LocalServer::bind(ID).unwrap();
    let package = server.export_package().unwrap();
    assert!(connect(&package, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").is_err());
    for (field, value) in [
        ("version", serde_json::json!(2)),
        ("port", serde_json::json!(0)),
        ("extra", serde_json::json!(true)),
    ] {
        let mut modified: serde_json::Value = serde_json::from_slice(&package).unwrap();
        modified[field] = value;
        assert!(connect(&serde_json::to_vec(&modified).unwrap(), ID).is_err());
    }
}

#[test]
fn plaintext_connection_is_not_an_application_request() {
    use std::io::Write;
    let server = LocalServer::bind(ID).unwrap();
    let package: serde_json::Value =
        serde_json::from_slice(&server.export_package().unwrap()).unwrap();
    let port = package["port"].as_u64().unwrap() as u16;
    let worker = std::thread::spawn(move || server.accept().is_err());
    let mut socket = std::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).unwrap();
    socket
        .write_all(b"GET /status HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    drop(socket);
    assert!(worker.join().unwrap());
}
