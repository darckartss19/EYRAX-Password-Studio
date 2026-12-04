//! Ephemeral loopback-only mTLS transport. Not yet started by Tauri or the host.
use crate::native_messaging::MAX_MESSAGE;
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, Weak,
    },
    time::{Duration, Instant},
};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Deserialize, Serialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
struct Package {
    version: u8,
    extension_id: String,
    port: u16,
    server_certificate: Vec<u8>,
    client_certificate: Vec<u8>,
    client_key: Vec<u8>,
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid local pairing or TLS channel",
    )
}
fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

pub struct LocalServer {
    listener: TcpListener,
    tls: Arc<rustls::ServerConfig>,
    package: Mutex<Package>,
    revoked: Arc<AtomicBool>,
    sockets: Mutex<Vec<Weak<TcpStream>>>,
}

impl LocalServer {
    pub fn bind(extension_id: &str) -> io::Result<Self> {
        if !valid_id(extension_id) {
            return Err(invalid());
        }
        let server =
            rcgen::generate_simple_self_signed(vec!["localhost".into()]).map_err(|_| invalid())?;
        let client = rcgen::generate_simple_self_signed(vec!["eyrax-local-client".into()])
            .map_err(|_| invalid())?;
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(client.cert.der().clone())
            .map_err(|_| invalid())?;
        let verifier = rustls::server::WebPkiClientVerifier::builder(Arc::new(roots))
            .build()
            .map_err(|_| invalid())?;
        let mut tls =
            rustls::ServerConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
                .with_client_cert_verifier(verifier)
                .with_single_cert(
                    vec![server.cert.der().clone()],
                    PrivatePkcs8KeyDer::from(server.signing_key.serialize_der()).into(),
                )
                .map_err(|_| invalid())?;
        tls.alpn_protocols = vec![b"eyrax-local-v1".to_vec()];
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let package = Package {
            version: 1,
            extension_id: extension_id.into(),
            port: listener.local_addr()?.port(),
            server_certificate: server.cert.der().to_vec(),
            client_certificate: client.cert.der().to_vec(),
            client_key: client.signing_key.serialize_der(),
        };
        Ok(Self {
            listener,
            tls: Arc::new(tls),
            package: Mutex::new(package),
            revoked: Arc::new(AtomicBool::new(false)),
            sockets: Mutex::new(Vec::new()),
        })
    }

    /// Contains a private client key: transfer only via explicit trusted pairing UI.
    pub fn export_package(&self) -> io::Result<Zeroizing<Vec<u8>>> {
        let package = self.package.lock().map_err(|_| invalid())?;
        if self.revoked.load(Ordering::SeqCst) {
            return Err(invalid());
        }
        let bytes = Zeroizing::new(serde_json::to_vec(&*package).map_err(|_| invalid())?);
        if bytes.len() > MAX_MESSAGE {
            return Err(invalid());
        }
        Ok(bytes)
    }

    /// Invalidate future accepts and abort active sockets, including buffered reads.
    pub fn revoke(&self) {
        self.revoked.store(true, Ordering::SeqCst);
        let sockets = self
            .sockets
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        for socket in sockets.iter().filter_map(Weak::upgrade) {
            let _ = socket.shutdown(Shutdown::Both);
        }
        self.package
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .zeroize();
    }

    pub fn accept(&self) -> io::Result<impl Read + Write> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let socket = loop {
            if self.revoked.load(Ordering::SeqCst) {
                return Err(invalid());
            }
            match self.listener.accept() {
                Ok((socket, peer)) if peer.ip().is_loopback() => break socket,
                Ok(_) => return Err(invalid()),
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    std::thread::sleep(Duration::from_millis(5))
                }
                Err(error) => return Err(error),
            }
        };
        socket.set_nonblocking(false)?;
        let socket = Arc::new(socket);
        {
            let mut sockets = self.sockets.lock().map_err(|_| invalid())?;
            sockets.retain(|socket| socket.strong_count() > 0);
            if self.revoked.load(Ordering::SeqCst) || sockets.len() >= 4 {
                return Err(invalid());
            }
            sockets.push(Arc::downgrade(&socket));
        }
        let mut io = DeadlineSocket::new(socket);
        let mut tls = rustls::ServerConnection::new(self.tls.clone()).map_err(|_| invalid())?;
        while tls.is_handshaking() {
            tls.complete_io(&mut io)?;
        }
        io.deadline = Instant::now() + Duration::from_secs(35);
        if tls.alpn_protocol() != Some(b"eyrax-local-v1") {
            return Err(invalid());
        }
        if self.revoked.load(Ordering::SeqCst) {
            return Err(invalid());
        }
        Ok(Revocable {
            stream: rustls::StreamOwned::new(tls, io),
            revoked: self.revoked.clone(),
        })
    }
}

impl Drop for LocalServer {
    fn drop(&mut self) {
        self.revoke();
    }
}

struct Revocable<T> {
    stream: T,
    revoked: Arc<AtomicBool>,
}
impl<T> Revocable<T> {
    fn check(&self) -> io::Result<()> {
        if self.revoked.load(Ordering::SeqCst) {
            Err(invalid())
        } else {
            Ok(())
        }
    }
}
impl<T: Read> Read for Revocable<T> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.check()?;
        let result = self.stream.read(buffer);
        if let Err(error) = self.check() {
            buffer.fill(0);
            return Err(error);
        }
        result
    }
}
impl<T: Write> Write for Revocable<T> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.check()?;
        self.stream.write(buffer)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.check()?;
        self.stream.flush()
    }
}

pub fn connect(package: &[u8], expected_extension_id: &str) -> io::Result<impl Read + Write> {
    if package.len() > MAX_MESSAGE || !valid_id(expected_extension_id) {
        return Err(invalid());
    }
    let package: Package = serde_json::from_slice(package).map_err(|_| invalid())?;
    if package.version != 1
        || package.extension_id != expected_extension_id
        || package.port == 0
        || package.server_certificate.len() > 4096
        || package.client_certificate.len() > 4096
        || package.client_key.len() > 512
    {
        return Err(invalid());
    }
    let mut roots = rustls::RootCertStore::empty();
    roots
        .add(CertificateDer::from(package.server_certificate.clone()))
        .map_err(|_| invalid())?;
    let mut config =
        rustls::ClientConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
            .with_root_certificates(roots)
            .with_client_auth_cert(
                vec![CertificateDer::from(package.client_certificate.clone())],
                PrivatePkcs8KeyDer::from(package.client_key.clone()).into(),
            )
            .map_err(|_| invalid())?;
    config.alpn_protocols = vec![b"eyrax-local-v1".to_vec()];
    let socket = TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, package.port)),
        Duration::from_secs(3),
    )?;
    let mut io = DeadlineSocket::new(Arc::new(socket));
    let mut tls = rustls::ClientConnection::new(
        Arc::new(config),
        ServerName::try_from("localhost").map_err(|_| invalid())?,
    )
    .map_err(|_| invalid())?;
    while tls.is_handshaking() {
        tls.complete_io(&mut io)?;
    }
    io.deadline = Instant::now() + Duration::from_secs(35);
    if tls.alpn_protocol() != Some(b"eyrax-local-v1") {
        return Err(invalid());
    }
    Ok(rustls::StreamOwned::new(tls, io))
}

struct DeadlineSocket {
    socket: Arc<TcpStream>,
    deadline: Instant,
}
impl DeadlineSocket {
    fn new(socket: Arc<TcpStream>) -> Self {
        Self {
            socket,
            deadline: Instant::now() + Duration::from_secs(3),
        }
    }
    fn remaining(&self) -> io::Result<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
    }
}

pub(crate) type DeliveryDispatcher = dyn Fn(
        &str,
        &crate::browser_requests::PageContext,
    ) -> io::Result<Option<eyrax_vault::browser_fill::Credential>>
    + Send
    + Sync;

/// Owns the authenticated worker. Credential collection requires an explicitly
/// installed owner-session dispatcher; the default bridge remains metadata-only.
pub struct DiagnosticBridge {
    server: Arc<LocalServer>,
    inbox: Arc<Mutex<crate::browser_requests::Inbox>>,
    worker: Option<std::thread::JoinHandle<()>>,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum DiagnosticRequest {
    Status {
        version: u8,
    },
    PrepareFill {
        version: u8,
        page: crate::browser_requests::PageContext,
    },
    CancelFill {
        version: u8,
        request_id: String,
    },
    FetchFill {
        version: u8,
        request_id: String,
        page: crate::browser_requests::PageContext,
    },
}

fn serve_browser_request<S: Read + Write>(
    channel: &mut S,
    extension_id: &str,
    inbox: &Mutex<crate::browser_requests::Inbox>,
    delivery: Option<&DeliveryDispatcher>,
) -> io::Result<()> {
    let request =
        crate::native_messaging::read_frame(channel)?.ok_or(io::ErrorKind::UnexpectedEof)?;
    match serde_json::from_slice::<DiagnosticRequest>(&request).map_err(|_| invalid())? {
        DiagnosticRequest::FetchFill {
            version: 1,
            request_id,
            page,
        } => {
            // Do not hold the inbox mutex while consulting the owner session.
            let credential = delivery.ok_or_else(invalid)?(&request_id, &page)?;
            if let Some(credential) = credential {
                #[derive(Serialize)]
                struct Reply<'a> {
                    version: u8,
                    state: &'static str,
                    request_id: &'a str,
                    username: &'a str,
                    password: &'a str,
                }
                let reply = Zeroizing::new(
                    serde_json::to_vec(&Reply {
                        version: 1,
                        state: "credential",
                        request_id: &request_id,
                        username: &credential.username,
                        password: &credential.password,
                    })
                    .map_err(|_| invalid())?,
                );
                crate::native_messaging::write_frame(channel, &reply)
            } else {
                let reply=serde_json::to_vec(&serde_json::json!({"version":1,"state":"pending_owner","request_id":request_id})).map_err(|_|invalid())?;
                crate::native_messaging::write_frame(channel, &reply)
            }
        }
        DiagnosticRequest::Status { version: 1 } => crate::native_messaging::write_frame(
            channel,
            if delivery.is_some() {
                br#"{"version":1,"state":"paired_bridge","vault_connected":true}"#
            } else {
                br#"{"version":1,"state":"paired_diagnostic","vault_connected":false}"#
            },
        ),
        DiagnosticRequest::PrepareFill { version: 1, page } => {
            let view =
                inbox
                    .lock()
                    .map_err(|_| invalid())?
                    .enqueue(extension_id, page, Instant::now())?;
            let reply = serde_json::to_vec(
                &serde_json::json!({"version":1,"state":"pending_owner","request_id":view.id}),
            )
            .map_err(|_| invalid())?;
            crate::native_messaging::write_frame(channel, &reply)
        }
        DiagnosticRequest::CancelFill {
            version: 1,
            request_id,
        } => {
            let cancelled = inbox
                .lock()
                .map_err(|_| invalid())?
                .cancel(&request_id, Instant::now());
            let reply = serde_json::to_vec(
                &serde_json::json!({"version":1,"state":"cancelled","cancelled":cancelled}),
            )
            .map_err(|_| invalid())?;
            crate::native_messaging::write_frame(channel, &reply)
        }
        _ => Err(invalid()),
    }
}

impl DiagnosticBridge {
    pub fn start(extension_id: &str) -> io::Result<Self> {
        Self::start_with_dispatcher(extension_id, None)
    }

    pub(crate) fn start_with_dispatcher(
        extension_id: &str,
        delivery: Option<Arc<DeliveryDispatcher>>,
    ) -> io::Result<Self> {
        let server = Arc::new(LocalServer::bind(extension_id)?);
        let owned = server.clone();
        let inbox = Arc::new(Mutex::new(crate::browser_requests::Inbox::default()));
        let incoming = inbox.clone();
        let expected_extension = extension_id.to_owned();
        let worker = std::thread::Builder::new()
            .name("eyrax-browser-diagnostic".into())
            .spawn(move || {
                while !owned.revoked.load(Ordering::SeqCst) {
                    if let Ok(mut channel) = owned.accept() {
                        let _ = serve_browser_request(
                            &mut channel,
                            &expected_extension,
                            &incoming,
                            delivery.as_deref(),
                        );
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            })?;
        Ok(Self {
            server,
            inbox,
            worker: Some(worker),
        })
    }

    pub fn export_package(&self) -> io::Result<Zeroizing<Vec<u8>>> {
        self.server.export_package()
    }

    pub fn pending_request(&self) -> Option<crate::browser_requests::RequestView> {
        self.inbox.lock().ok()?.pending(Instant::now())
    }

    pub fn cancel_request(&self, id: &str) -> bool {
        self.inbox
            .lock()
            .is_ok_and(|mut inbox| inbox.cancel(id, Instant::now()))
    }

    pub(crate) fn context_for_owner(
        &self,
        id: &str,
        now: Instant,
    ) -> Option<eyrax_vault::browser_fill::Context> {
        self.inbox.lock().ok()?.context_for_owner(id, now)
    }
}

impl Drop for DiagnosticBridge {
    fn drop(&mut self) {
        self.server.revoke();
        *self.inbox.lock().unwrap_or_else(|error| error.into_inner()) =
            crate::browser_requests::Inbox::default();
        if let Some(worker) = self.worker.take() {
            // A Weak dispatcher can temporarily own the final Session Arc.
            // Its destruction on this worker must revoke without joining itself.
            if worker.thread().id() != std::thread::current().id() {
                let _ = worker.join();
            }
        }
    }
}
impl Read for DeadlineSocket {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.socket.set_read_timeout(Some(self.remaining()?))?;
        (&*self.socket).read(buffer)
    }
}
impl Write for DeadlineSocket {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.socket.set_write_timeout(Some(self.remaining()?))?;
        (&*self.socket).write(buffer)
    }
    fn flush(&mut self) -> io::Result<()> {
        (&*self.socket).flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatcher_can_drop_its_bridge_on_worker_without_joining_itself() {
        let holder = Arc::new(Mutex::new(None::<DiagnosticBridge>));
        let weak = Arc::downgrade(&holder);
        let finished = Arc::new(AtomicBool::new(false));
        let observed = finished.clone();
        let dispatcher: Arc<DeliveryDispatcher> = Arc::new(move |_, _| {
            weak.upgrade().unwrap().lock().unwrap().take();
            observed.store(true, Ordering::SeqCst);
            Ok(None)
        });
        let id = "a".repeat(32);
        let bridge = DiagnosticBridge::start_with_dispatcher(&id, Some(dispatcher)).unwrap();
        let package = bridge.export_package().unwrap();
        *holder.lock().unwrap() = Some(bridge);
        let mut channel = connect(&package, &id).unwrap();
        crate::native_messaging::write_frame(&mut channel,&serde_json::to_vec(&serde_json::json!({"action":"fetch_fill","version":1,"request_id":"a".repeat(32),
            "page":{"tabId":7,"windowId":2,"frameId":0,"documentId":"doc-1","origin":"https://example.invalid",
            "form":{"formIndex":0,"usernameIndex":0,"passwordIndex":1,"action":"https://example.invalid/login","method":"post"}}})).unwrap()).unwrap();
        assert!(crate::native_messaging::read_frame(&mut channel).is_err());
        let deadline = Instant::now() + Duration::from_secs(2);
        while !finished.load(Ordering::SeqCst) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(finished.load(Ordering::SeqCst));
        assert!(holder.lock().unwrap().is_none());
    }

    #[test]
    fn deadline_rejects_reads_and_writes_without_waiting_for_peer() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let socket = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let mut stream = DeadlineSocket::new(Arc::new(socket));
        stream.deadline = Instant::now() - Duration::from_secs(1);
        assert_eq!(
            stream.read(&mut [0; 1]).unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        assert_eq!(
            stream.write(b"not-sent").unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
    }
}
