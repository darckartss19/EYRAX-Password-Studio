use super::*;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

fn response(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n{headers}\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

fn server(replies: Vec<(Vec<u8>, Duration)>) -> (GitLabChannel, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let cert = rcgen::generate_simple_self_signed(vec!["gitlab.com".into()]).unwrap();
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![cert.cert.der().clone()],
            rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der()).into(),
        )
        .unwrap();
    let client = download::test_client_builder()
        .add_root_certificate(reqwest::Certificate::from_der(cert.cert.der()).unwrap())
        .resolve("gitlab.com", address)
        .timeout(Duration::from_secs(4))
        .build()
        .unwrap();
    let handle = thread::spawn(move || {
        let mut requests = Vec::new();
        for (bytes, delay) in replies {
            let deadline = Instant::now() + Duration::from_secs(6);
            let socket: TcpStream = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(e) => panic!("fixture accept: {e}"),
                }
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            let mut stream = rustls::StreamOwned::new(
                rustls::ServerConnection::new(Arc::new(config.clone())).unwrap(),
                socket,
            );
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
                assert!(request.len() < 16384);
            }
            requests.push(String::from_utf8(request).unwrap());
            stream.write_all(&bytes).unwrap();
            stream.flush().unwrap();
            thread::sleep(delay);
            stream.conn.send_close_notify();
            let _ = stream.flush();
        }
        requests
    });
    (download::test_channel(client), handle)
}

fn run(client: &GitLabChannel) -> Result<DownloadedRelease, &'static str> {
    tauri::async_runtime::block_on(client.download_verified(
        tests::builder(),
        "synthetic-access",
        &AtomicBool::new(false),
    ))
}

fn disconnected_client() -> (GitLabChannel, TcpListener) {
    let sink = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = download::test_client_builder()
        .resolve("gitlab.com", sink.local_addr().unwrap())
        .timeout(Duration::from_millis(200))
        .build()
        .unwrap();
    (download::test_channel(client), sink)
}

#[test]
fn rejects_invalid_access_before_network() {
    GitLabChannel::new().unwrap();
    let (client, _sink) = disconnected_client();
    for token in [
        "".into(),
        "has space".into(),
        "line\r\ninjected".into(),
        "é".into(),
        "x".repeat(4097),
    ] {
        let error = tauri::async_runtime::block_on(client.download_verified(
            tests::builder(),
            &token,
            &std::sync::atomic::AtomicBool::new(false),
        ))
        .err()
        .unwrap();
        assert_eq!(error, "invalid access");
    }
}

#[test]
fn cancellation_prevents_any_request() {
    let (client, _sink) = disconnected_client();
    let error = tauri::async_runtime::block_on(client.download_verified(
        tests::builder(),
        "synthetic-access",
        &std::sync::atomic::AtomicBool::new(true),
    ))
    .err()
    .unwrap();
    assert_eq!(error, "cancelled");
}

#[test]
fn downloads_fixed_channel_then_verifies_signed_bytes_over_https() {
    let manifest = serde_json::to_vec(&tests::manifest()).unwrap();
    let (client, handle) = server(vec![
        (response("200 OK", "", &manifest), Duration::ZERO),
        (response("200 OK", "", b"test"), Duration::ZERO),
    ]);
    let package = run(&client).unwrap();
    assert_eq!(package.artifact(), b"test");
    assert_eq!(package.metadata().version, "2.0.0");
    let requests = handle.join().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(requests[0].starts_with("GET /api/v4/projects/89878601/packages/generic/eyrax-update-channel/beta/latest.json HTTP/1.1"));
    assert!(requests[1].starts_with("GET /api/v4/projects/89878601/packages/generic/eyrax-desktop/2.0.0/EYRAX-setup.exe HTTP/1.1"));
    for request in requests {
        let lower = request.to_ascii_lowercase();
        assert!(lower.contains("authorization: bearer synthetic-access\r\n"));
        assert!(lower.contains("accept-encoding: identity\r\n"));
        assert!(!lower.contains("?"));
    }
}

#[test]
fn rejects_tampered_artifact_after_download_and_foreign_url_before_download() {
    let manifest = serde_json::to_vec(&tests::manifest()).unwrap();
    let (client, handle) = server(vec![
        (response("200 OK", "", &manifest), Duration::ZERO),
        (response("200 OK", "", b"altered"), Duration::ZERO),
    ]);
    assert_eq!(run(&client).err().unwrap(), "invalid signature");
    assert_eq!(handle.join().unwrap().len(), 2);
    let mut manifest = tests::manifest();
    manifest["platforms"]["windows-x86_64"]["url"] =
        serde_json::json!("https://foreign.invalid/installer.exe");
    let (client, handle) = server(vec![(
        response("200 OK", "", &serde_json::to_vec(&manifest).unwrap()),
        Duration::ZERO,
    )]);
    assert_eq!(run(&client).err().unwrap(), "package source");
    assert_eq!(handle.join().unwrap().len(), 1);
}

#[test]
fn rejects_redirect_without_contacting_the_location() {
    let sink = TcpListener::bind("127.0.0.1:0").unwrap();
    sink.set_nonblocking(true).unwrap();
    let location = format!(
        "Location: http://{}/capture\r\n",
        sink.local_addr().unwrap()
    );
    let (client, handle) = server(vec![(
        response("302 Found", &location, b""),
        Duration::ZERO,
    )]);
    assert_eq!(run(&client).err().unwrap(), "HTTP status");
    assert_eq!(handle.join().unwrap().len(), 1);
    assert_eq!(
        sink.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn rejects_announced_and_streaming_oversize_and_compression() {
    let cases = vec![
        (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 20\r\n\r\ntest".to_vec(), "network error"),
        (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 65537\r\n\r\n".to_vec(), "download size"),
        (format!("HTTP/1.1 200 OK\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n10001\r\n{}\r\n0\r\n\r\n", "x".repeat(MAX_MANIFEST + 1)).into_bytes(), "download size"),
        (response("200 OK", "Content-Encoding: gzip\r\n", b"fake"), "content encoding"),
        (response("403 Forbidden", "", b"private detail"), "HTTP status"),
        (response("200 OK", "", b""), "download size"),
    ];
    for (reply, expected) in cases {
        let (client, handle) = server(vec![(reply, Duration::ZERO)]);
        assert_eq!(run(&client).err().unwrap(), expected);
        handle.join().unwrap();
    }
}

#[test]
fn cancels_a_stalled_response_body() {
    let partial =
        b"HTTP/1.1 200 OK\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n1\r\nx\r\n"
            .to_vec();
    let (client, handle) = server(vec![(partial, Duration::from_secs(2))]);
    let cancel = Arc::new(AtomicBool::new(false));
    let signal = cancel.clone();
    let trigger = thread::spawn(move || {
        thread::sleep(Duration::from_millis(400));
        signal.store(true, Ordering::Relaxed);
    });
    let start = Instant::now();
    let result = tauri::async_runtime::block_on(client.download_verified(
        tests::builder(),
        "synthetic-access",
        &cancel,
    ));
    assert_eq!(result.err().unwrap(), "cancelled");
    assert!(start.elapsed() < Duration::from_millis(1500));
    trigger.join().unwrap();
    handle.join().unwrap();
}
