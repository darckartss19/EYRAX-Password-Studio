//! Paired loopback mTLS broker. Credentials require an approved desktop review.
#![forbid(unsafe_code)]
use eyrax_desktop_session::native_messaging::{read_frame, write_frame};
use serde::{Deserialize, Serialize};
use std::io;
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Status {
        version: u8,
    },
    BridgeStatus {
        version: u8,
        pairing: String,
    },
    PrepareFill {
        version: u8,
        pairing: String,
        #[zeroize(skip)]
        page: eyrax_desktop_session::browser_requests::PageContext,
    },
    CancelFill {
        version: u8,
        pairing: String,
        request_id: String,
    },
    FetchFill {
        version: u8,
        pairing: String,
        request_id: String,
        #[zeroize(skip)]
        page: eyrax_desktop_session::browser_requests::PageContext,
    },
}

#[derive(Deserialize, Serialize, Zeroize, ZeroizeOnDrop)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
enum FetchReply {
    PendingOwner {
        version: u8,
        request_id: String,
    },
    Credential {
        version: u8,
        request_id: String,
        username: String,
        password: String,
    },
}

impl FetchReply {
    fn valid_for(&self, expected: &str) -> bool {
        let valid_field = |value: &str| value.len() <= 1024 && !value.chars().any(char::is_control);
        match self {
            Self::PendingOwner {
                version,
                request_id,
            } => *version == 1 && request_id == expected,
            Self::Credential {
                version,
                request_id,
                username,
                password,
            } => {
                *version == 1
                    && request_id == expected
                    && valid_field(username)
                    && !password.is_empty()
                    && valid_field(password)
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PendingReply {
    version: u8,
    state: String,
    request_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CancelReply {
    version: u8,
    state: String,
    cancelled: bool,
}

fn exchange(
    pairing: &str,
    extension_id: &str,
    request: &serde_json::Value,
) -> io::Result<zeroize::Zeroizing<Vec<u8>>> {
    let mut channel =
        eyrax_desktop_session::browser_channel::connect(pairing.as_bytes(), extension_id)?;
    write_frame(
        &mut channel,
        &serde_json::to_vec(request).map_err(|_| io::ErrorKind::InvalidData)?,
    )?;
    read_frame(&mut channel)?.ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
}

fn valid_request_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BridgeReply {
    version: u8,
    state: String,
    vault_connected: bool,
}

fn check_bridge(pairing: &str, extension_id: &str) -> io::Result<bool> {
    let mut channel =
        eyrax_desktop_session::browser_channel::connect(pairing.as_bytes(), extension_id)?;
    write_frame(&mut channel, br#"{"action":"status","version":1}"#)?;
    let reply = read_frame(&mut channel)?.ok_or(io::ErrorKind::UnexpectedEof)?;
    let reply: BridgeReply =
        serde_json::from_slice(&reply).map_err(|_| io::ErrorKind::InvalidData)?;
    let valid_mode = (reply.state == "paired_diagnostic" && !reply.vault_connected)
        || (reply.state == "paired_bridge" && reply.vault_connected);
    if reply.version != 1 || !valid_mode {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(reply.vault_connected)
}

fn allowed(origin: &str, id: Option<&str>) -> bool {
    let Some(id) = id else { return false };
    id.len() == 32
        && id.bytes().all(|byte| (b'a'..=b'p').contains(&byte))
        && origin == format!("chrome-extension://{id}/")
}

fn serve(
    input: &mut impl io::Read,
    output: &mut impl io::Write,
    extension_id: &str,
) -> io::Result<()> {
    // A persistent port is bounded as well as each message. Reconnect explicitly.
    for _ in 0..64 {
        let Some(payload) = read_frame(input)? else {
            return Ok(());
        };
        let request: Request =
            serde_json::from_slice(&payload).map_err(|_| io::ErrorKind::InvalidData)?;
        match &request {
            Request::FetchFill {
                version: 1,
                pairing,
                request_id,
                page,
            } => {
                if !valid_request_id(request_id) {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                let payload = exchange(
                    pairing,
                    extension_id,
                    &serde_json::json!({"action":"fetch_fill","version":1,"request_id":request_id,"page":page}),
                )?;
                let reply: FetchReply =
                    serde_json::from_slice(&payload).map_err(|_| io::ErrorKind::InvalidData)?;
                if !reply.valid_for(request_id) {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                // Deserialize and reserialize the strict schema; never relay the raw peer buffer.
                let encoded = zeroize::Zeroizing::new(
                    serde_json::to_vec(&reply).map_err(|_| io::ErrorKind::InvalidData)?,
                );
                write_frame(output, &encoded)?;
            }
            Request::PrepareFill {
                version: 1,
                pairing,
                page,
            } => {
                let reply = exchange(
                    pairing,
                    extension_id,
                    &serde_json::json!({"action":"prepare_fill","version":1,"page":page}),
                )?;
                let reply: PendingReply =
                    serde_json::from_slice(&reply).map_err(|_| io::ErrorKind::InvalidData)?;
                if reply.version != 1
                    || reply.state != "pending_owner"
                    || !valid_request_id(&reply.request_id)
                {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                write_frame(output,&serde_json::to_vec(&serde_json::json!({"version":1,"state":"pending_owner","request_id":reply.request_id})).map_err(|_|io::ErrorKind::InvalidData)?)?;
            }
            Request::CancelFill {
                version: 1,
                pairing,
                request_id,
            } => {
                if !valid_request_id(request_id) {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                let reply = exchange(
                    pairing,
                    extension_id,
                    &serde_json::json!({"action":"cancel_fill","version":1,"request_id":request_id}),
                )?;
                let reply: CancelReply =
                    serde_json::from_slice(&reply).map_err(|_| io::ErrorKind::InvalidData)?;
                if reply.version != 1 || reply.state != "cancelled" {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                write_frame(output,&serde_json::to_vec(&serde_json::json!({"version":1,"state":"cancelled","cancelled":reply.cancelled})).map_err(|_|io::ErrorKind::InvalidData)?)?;
            }
            Request::Status { version: 1 } => write_frame(
                output,
                br#"{"version":1,"state":"diagnostic_only","vault_connected":false}"#,
            )?,
            Request::BridgeStatus {
                version: 1,
                pairing,
            } => {
                let shared = check_bridge(pairing, extension_id)?;
                // Never relay arbitrary data or secrets received from the peer.
                write_frame(
                    output,
                    if shared {
                        br#"{"version":1,"state":"paired_bridge","vault_connected":true}"#
                    } else {
                        br#"{"version":1,"state":"paired_diagnostic","vault_connected":false}"#
                    },
                )?;
            }
            _ => return Err(io::ErrorKind::InvalidData.into()),
        }
    }
    Ok(())
}

fn main() {
    let origin = std::env::args().nth(1).unwrap_or_default();
    // No default extension ID. Build for one explicitly selected installation.
    if !allowed(&origin, option_env!("EYRAX_EXTENSION_ID")) {
        std::process::exit(1);
    }
    // Native pipes have no portable read deadline. Bound the whole disposable
    // host process, including partial input, TLS and a blocked output pipe.
    let (completed, result) = std::sync::mpsc::sync_channel(1);
    let worker = std::thread::Builder::new()
        .name("eyrax-native-request".into())
        .spawn(move || {
            let outcome = serve(
                &mut io::stdin().lock(),
                &mut io::stdout().lock(),
                option_env!("EYRAX_EXTENSION_ID").unwrap_or_default(),
            );
            let _ = completed.send(outcome);
        });
    let Ok(worker) = worker else {
        std::process::exit(1)
    };
    if !matches!(
        result.recv_timeout(std::time::Duration::from_secs(10)),
        Ok(Ok(()))
    ) {
        // A stalled OS pipe cannot be cancelled portably; terminate its worker
        // with this process. Never echo payloads or unframed diagnostics.
        std::process::exit(1);
    }
    let _ = worker.join();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const TEST_ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn fetch_response_is_strict_correlated_and_never_reflects_unexpected_fields() {
        use eyrax_desktop_session::browser_channel::LocalServer;
        let ticket = "a".repeat(32);
        let valid = serde_json::json!({"version":1,"state":"credential","request_id":ticket,"username":"synthetic-user","password":"fictitious-password"});
        let pending = serde_json::json!({"version":1,"state":"pending_owner","request_id":ticket});
        let mut cases = vec![(valid.clone(), true), (pending.clone(), true)];
        for (key, value) in [
            ("version", serde_json::json!(2)),
            ("request_id", serde_json::json!("b".repeat(32))),
            ("approved", serde_json::json!(true)),
            ("master", serde_json::json!("fictitious-master")),
            ("password", serde_json::json!("")),
            ("password", serde_json::json!("x".repeat(1025))),
            ("password", serde_json::json!("bad\nvalue")),
            ("username", serde_json::json!(42)),
        ] {
            let mut changed = valid.clone();
            changed[key] = value;
            cases.push((changed, false));
        }
        let mut injected = pending;
        injected["password"] = serde_json::json!("fictitious-password");
        cases.push((injected, false));
        for (response, accepted) in cases {
            let server = LocalServer::bind(TEST_ID).unwrap();
            let package = server.export_package().unwrap();
            let request = serde_json::json!({"action":"fetch_fill","version":1,"pairing":std::str::from_utf8(&package).unwrap(),"request_id":ticket,
                "page":{"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
                "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}});
            let expected = response.clone();
            let worker = std::thread::spawn(move || {
                let mut channel = server.accept().unwrap();
                let forwarded = read_frame(&mut channel).unwrap().unwrap();
                let forwarded: serde_json::Value = serde_json::from_slice(&forwarded).unwrap();
                assert_eq!(forwarded["action"], "fetch_fill");
                assert!(forwarded.get("pairing").is_none());
                write_frame(&mut channel, &serde_json::to_vec(&response).unwrap()).unwrap();
            });
            let mut input = Vec::new();
            write_frame(&mut input, &serde_json::to_vec(&request).unwrap()).unwrap();
            let mut output = Vec::new();
            let result = serve(&mut Cursor::new(input), &mut output, TEST_ID);
            assert_eq!(result.is_ok(), accepted);
            if accepted {
                let reply = read_frame(&mut Cursor::new(output)).unwrap().unwrap();
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&reply).unwrap(),
                    expected
                );
            } else {
                assert!(output.is_empty());
            }
            worker.join().unwrap();
        }
    }

    #[test]
    fn metadata_host_does_not_forward_unexpected_peer_data() {
        use eyrax_desktop_session::browser_channel::LocalServer;
        for response in [
            serde_json::json!({"version":1,"state":"pending_owner","request_id":"a".repeat(32),"password":"fictitious"}),
            serde_json::json!({"version":2,"state":"pending_owner","request_id":"a".repeat(32)}),
            serde_json::json!({"version":1,"state":"approved","request_id":"a".repeat(32)}),
            serde_json::json!({"version":1,"state":"pending_owner","request_id":"bad-id"}),
        ] {
            let server = LocalServer::bind(TEST_ID).unwrap();
            let package = server.export_package().unwrap();
            let request = serde_json::json!({"action":"prepare_fill","version":1,"pairing":std::str::from_utf8(&package).unwrap(),
                "page":{"tabId":1,"windowId":1,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
                "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}});
            let worker = std::thread::spawn(move || {
                let mut channel = server.accept().unwrap();
                read_frame(&mut channel).unwrap().unwrap();
                write_frame(&mut channel, &serde_json::to_vec(&response).unwrap()).unwrap();
            });
            let mut input = Vec::new();
            write_frame(&mut input, &serde_json::to_vec(&request).unwrap()).unwrap();
            let mut output = Vec::new();
            assert!(serve(&mut Cursor::new(input), &mut output, TEST_ID).is_err());
            assert!(output.is_empty());
            worker.join().unwrap();
        }
    }

    #[test]
    fn metadata_prepare_and_cancel_cross_host_without_credential_fields() {
        use eyrax_desktop_session::browser_channel::DiagnosticBridge;
        let bridge = DiagnosticBridge::start(TEST_ID).unwrap();
        let package = bridge.export_package().unwrap();
        let pairing = std::str::from_utf8(&package).unwrap();
        let page = serde_json::json!({"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
            "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}});
        let transact = |request: serde_json::Value| {
            let mut input = Vec::new();
            write_frame(&mut input, &serde_json::to_vec(&request).unwrap()).unwrap();
            let mut output = Vec::new();
            let result = serve(&mut Cursor::new(input), &mut output, TEST_ID);
            (result, output)
        };
        let (result, output) = transact(
            serde_json::json!({"action":"prepare_fill","version":1,"pairing":pairing,"page":page}),
        );
        result.unwrap();
        let reply: serde_json::Value =
            serde_json::from_slice(&read_frame(&mut Cursor::new(output)).unwrap().unwrap())
                .unwrap();
        assert_eq!(reply["state"], "pending_owner");
        let id = reply["request_id"].as_str().unwrap();
        assert_eq!(bridge.pending_request().unwrap().id, id);
        assert_eq!(reply.as_object().unwrap().len(), 3);
        let mut injected = page.clone();
        injected["confirmed"] = serde_json::json!(true);
        assert!(transact(serde_json::json!({"action":"prepare_fill","version":1,"pairing":pairing,"page":injected})).0.is_err());
        let (result, output) = transact(
            serde_json::json!({"action":"cancel_fill","version":1,"pairing":pairing,"request_id":id}),
        );
        result.unwrap();
        let reply: serde_json::Value =
            serde_json::from_slice(&read_frame(&mut Cursor::new(output)).unwrap().unwrap())
                .unwrap();
        assert_eq!(
            reply,
            serde_json::json!({"version":1,"state":"cancelled","cancelled":true})
        );
        assert!(bridge.pending_request().is_none());
    }

    #[test]
    fn paired_status_crosses_real_tls_and_rejects_non_diagnostic_responses() {
        use eyrax_desktop_session::browser_channel::LocalServer;
        for (response, accepted) in [
            (br#"{"version":1,"state":"paired_diagnostic","vault_connected":false}"#.as_slice(),true),
            (br#"{"version":1,"state":"paired_bridge","vault_connected":true}"#,true),
            (br#"{"version":2,"state":"paired_diagnostic","vault_connected":false}"#,false),
            (br#"{"version":1,"state":"paired_diagnostic","vault_connected":true}"#,false),
            (br#"{"version":1,"state":"paired_diagnostic","vault_connected":false,"password":"fictitious"}"#,false),
        ] {
            let server=LocalServer::bind(TEST_ID).unwrap();
            let package=server.export_package().unwrap();
            let request=serde_json::to_vec(&serde_json::json!({"action":"bridge_status","version":1,
                "pairing":std::str::from_utf8(&package).unwrap()})).unwrap();
            let worker=std::thread::spawn(move||{
                let mut channel=server.accept().unwrap();
                assert_eq!(read_frame(&mut channel).unwrap().unwrap().as_slice(),br#"{"action":"status","version":1}"#);
                write_frame(&mut channel,response).unwrap();
            });
            let mut input=Vec::new();write_frame(&mut input,&request).unwrap();
            let mut output=Vec::new();
            assert_eq!(serve(&mut Cursor::new(input),&mut output,TEST_ID).is_ok(),accepted);
            if accepted {
                assert_eq!(read_frame(&mut Cursor::new(output)).unwrap().unwrap().as_slice(),response);
            } else {assert!(output.is_empty());}
            worker.join().unwrap();
        }
    }

    #[test]
    fn origin_is_exact_and_defaults_to_denied() {
        let id = "a".repeat(32);
        let origin = format!("chrome-extension://{id}/");
        assert!(!allowed(&origin, None));
        assert!(allowed(&origin, Some(&id)));
        for other in [
            format!("{origin}path"),
            format!("{origin}?x"),
            origin.replace("chrome", "https"),
            format!("chrome-extension://{}/", "b".repeat(32)),
            origin.trim_end_matches('/').to_owned(),
        ] {
            assert!(!allowed(&other, Some(&id)));
        }
        assert!(!allowed(&origin, Some(&"z".repeat(32))));
    }

    #[test]
    fn protocol_only_accepts_versioned_status_and_returns_no_credentials() {
        let mut input = Vec::new();
        write_frame(&mut input, br#"{"action":"status","version":1}"#).unwrap();
        let mut output = Vec::new();
        serve(&mut Cursor::new(input), &mut output, TEST_ID).unwrap();
        let reply = read_frame(&mut Cursor::new(output)).unwrap().unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&reply).unwrap(),
            serde_json::json!({"version":1,"state":"diagnostic_only","vault_connected":false})
        );
        for request in [
            br#"{"action":"status","version":2}"#.as_slice(),
            br#"{"action":"status","version":1,"path":"vault.eyrax"}"#,
            br#"{"action":"reveal","version":1}"#,
            br#"{"action":"bridge_status","version":1,"pairing":"{}"}"#,
            br#"{"action":"bridge_status","version":2,"pairing":"{}"}"#,
            b"not json",
            b"\xff",
        ] {
            let mut input = Vec::new();
            write_frame(&mut input, request).unwrap();
            let mut output = Vec::new();
            assert!(serve(&mut Cursor::new(input), &mut output, TEST_ID).is_err());
            assert!(output.is_empty());
        }
    }
}
