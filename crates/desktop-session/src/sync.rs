use crate::{Result, Session, SessionError};
use eyrax_vault::{sync_http::SyncClient, sync_transfer};
use serde::Serialize;
use std::path::Path;
use zeroize::Zeroizing;

pub struct SyncAccess {
    client: SyncClient,
    token: Zeroizing<String>,
    vault_id: [u8; 16],
    device_id: [u8; 16],
    code: Zeroizing<[u8; 32]>,
}

/// Remote single-entry access; never adopts a vault or its synchronization key.
pub struct ShareAccess {
    client: SyncClient,
    token: Zeroizing<String>,
    share_id: [u8; 16],
}

pub struct ShareTarget {
    vault_id: [u8; 16],
    recipient: [u8; 16],
    expires_at: String,
}

impl ShareTarget {
    pub fn new(vault_id: &str, recipient: &str, expires_at: &str) -> Result<Self> {
        use time::{format_description::well_known::Rfc3339, OffsetDateTime};
        if expires_at.len() > 64 {
            return Err(SessionError::SyncConfiguration);
        }
        let expiry = OffsetDateTime::parse(expires_at, &Rfc3339)
            .map_err(|_| SessionError::SyncConfiguration)?;
        let remaining = expiry - OffsetDateTime::now_utc();
        if remaining <= time::Duration::ZERO || remaining > time::Duration::days(7) {
            return Err(SessionError::SyncConfiguration);
        }
        Ok(Self {
            vault_id: parse_id(vault_id)?,
            recipient: parse_id(recipient)?,
            expires_at: expiry
                .format(&Rfc3339)
                .map_err(|_| SessionError::SyncConfiguration)?,
        })
    }
}

fn share_code(code: &str) -> Result<Zeroizing<[u8; 32]>> {
    if code.len() != 64 {
        return Err(SessionError::ShareCode);
    }
    let mut key = Zeroizing::new([0; 32]);
    data_encoding::HEXLOWER_PERMISSIVE
        .decode_mut(code.as_bytes(), key.as_mut())
        .map_err(|_| SessionError::ShareCode)?;
    Ok(key)
}

impl ShareAccess {
    pub fn new(origin: &str, token: &str, share_id: &str) -> Result<Self> {
        Ok(Self {
            client: authenticated_client(origin, token)?,
            token: Zeroizing::new(token.to_owned()),
            share_id: parse_id(share_id)?,
        })
    }

    pub fn read(&self, code: &str) -> Result<crate::SharedEntry> {
        let key = share_code(code)?;
        Ok(self.client.read_share(&self.token, self.share_id, &key)?)
    }

    /// Publishes an existing recoverable copy; never creates a new sharing code.
    pub fn publish_file(
        &self,
        target: &ShareTarget,
        path: &Path,
        code: &str,
        confirmed: bool,
    ) -> Result<()> {
        if !confirmed {
            return Err(SessionError::ConfirmationRequired);
        }
        let key = share_code(code)?;
        let envelope = eyrax_vault::share::authenticated_envelope(path, &key)?;
        Ok(self.client.publish_share(
            &self.token,
            self.share_id,
            target.vault_id,
            target.recipient,
            &envelope,
            &target.expires_at,
        )?)
    }

    pub fn revoke(&self, confirmed: bool) -> Result<()> {
        if !confirmed {
            return Err(SessionError::ConfirmationRequired);
        }
        Ok(self.client.revoke_share(&self.token, self.share_id)?)
    }
}

pub struct PackageTarget {
    vault_id: [u8; 16],
    device_id: [u8; 16],
}

impl PackageTarget {
    pub fn new(vault_id: &str, device_id: &str) -> Result<Self> {
        Ok(Self {
            vault_id: parse_id(vault_id)?,
            device_id: parse_id(device_id)?,
        })
    }
}

pub struct PackageAccess {
    target: PackageTarget,
    code: Zeroizing<[u8; 32]>,
}

impl PackageAccess {
    pub fn new(vault_id: &str, device_id: &str, code: &str) -> Result<Self> {
        if code.len() != 64 {
            return Err(SessionError::SyncConfiguration);
        }
        let mut decoded = Zeroizing::new([0; 32]);
        data_encoding::HEXLOWER_PERMISSIVE
            .decode_mut(code.as_bytes(), decoded.as_mut())
            .map_err(|_| SessionError::SyncConfiguration)?;
        Ok(Self {
            target: PackageTarget::new(vault_id, device_id)?,
            code: decoded,
        })
    }
}

pub struct DeviceAccess {
    client: SyncClient,
    token: Zeroizing<String>,
    device_id: [u8; 16],
}

fn authenticated_client(origin: &str, token: &str) -> Result<SyncClient> {
    if origin.len() > 2048
        || token.is_empty()
        || token.len() > 16384
        || !token.bytes().all(|byte| byte.is_ascii_graphic())
    {
        return Err(SessionError::SyncConfiguration);
    }
    Ok(SyncClient::new(origin)?)
}

impl DeviceAccess {
    pub fn new(origin: &str, token: &str, device_id: &str) -> Result<Self> {
        Ok(Self {
            client: authenticated_client(origin, token)?,
            token: Zeroizing::new(token.to_owned()),
            device_id: parse_id(device_id)?,
        })
    }

    pub fn apply(&self, revoke: bool, confirmed: bool) -> Result<()> {
        if revoke && !confirmed {
            return Err(SessionError::ConfirmationRequired);
        }
        if revoke {
            self.client.revoke_device(&self.token, self.device_id)?;
        } else {
            self.client.register_device(&self.token, self.device_id)?;
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct DownloadReport {
    pub remote_revision: u64,
    pub more: bool,
    pub created_copy: bool,
}

fn parse_id(text: &str) -> Result<[u8; 16]> {
    if text.len() != 36
        || !text.bytes().enumerate().all(|(index, byte)| {
            if [8, 13, 18, 23].contains(&index) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
    {
        return Err(SessionError::SyncConfiguration);
    }
    let hex: String = text.chars().filter(|character| *character != '-').collect();
    let mut id = [0; 16];
    data_encoding::HEXLOWER_PERMISSIVE
        .decode_mut(hex.as_bytes(), &mut id)
        .map_err(|_| SessionError::SyncConfiguration)?;
    if id == [0; 16] {
        return Err(SessionError::SyncConfiguration);
    }
    Ok(id)
}

impl SyncAccess {
    pub fn new(
        origin: &str,
        token: &str,
        vault_id: &str,
        device_id: &str,
        code: &str,
    ) -> Result<Self> {
        let package = PackageAccess::new(vault_id, device_id, code)?;
        Ok(Self {
            client: authenticated_client(origin, token)?,
            token: Zeroizing::new(token.to_owned()),
            vault_id: package.target.vault_id,
            device_id: package.target.device_id,
            code: package.code,
        })
    }
}

impl Session {
    pub fn download_conflict_transfer(
        &self,
        access: &SyncAccess,
        package: &Path,
        destination: &Path,
    ) -> Result<DownloadReport> {
        let vault = self.vault()?;
        let checkpoint = vault
            .sync_checkpoint()
            .ok_or(SessionError::NoSyncCheckpoint)?;
        if checkpoint.vault_id != access.vault_id {
            return Err(SessionError::SyncConflict);
        }
        if destination
            .try_exists()
            .map_err(eyrax_vault::Error::Storage)?
        {
            return Err(eyrax_vault::Error::Storage(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "El destino debe ser nuevo.",
            ))
            .into());
        }
        let key = sync_transfer::import(package, access.vault_id, access.device_id, &access.code)?;
        let (remote_revision, more) =
            access
                .client
                .download_latest_conflict_copy(vault, &access.token, &key, destination)?;
        Ok(DownloadReport {
            remote_revision,
            more,
            created_copy: remote_revision != checkpoint.remote_revision,
        })
    }

    pub fn create_sync_package(
        &self,
        target: &PackageTarget,
        destination: &Path,
        confirmed: bool,
    ) -> Result<Zeroizing<String>> {
        let vault = self.vault()?;
        if !confirmed {
            return Err(SessionError::NewSyncKeyConfirmation);
        }
        if vault.sync_checkpoint().is_some() {
            return Err(SessionError::ExistingSyncKey);
        }
        let key = eyrax_vault::sync_envelope::generate_key()?;
        let code = sync_transfer::export(destination, target.vault_id, target.device_id, &key)?;
        Ok(Zeroizing::new(
            data_encoding::HEXLOWER.encode(code.as_ref()),
        ))
    }

    pub fn transfer_sync_package(
        &self,
        access: &PackageAccess,
        source: &Path,
        target: &PackageTarget,
        destination: &Path,
    ) -> Result<Zeroizing<String>> {
        let vault = self.vault()?;
        if target.vault_id != access.target.vault_id
            || vault
                .sync_checkpoint()
                .is_some_and(|checkpoint| checkpoint.vault_id != target.vault_id)
        {
            return Err(SessionError::SyncConflict);
        }
        let key = sync_transfer::import(
            source,
            access.target.vault_id,
            access.target.device_id,
            &access.code,
        )?;
        let code = sync_transfer::export(destination, target.vault_id, target.device_id, &key)?;
        Ok(Zeroizing::new(
            data_encoding::HEXLOWER.encode(code.as_ref()),
        ))
    }

    pub fn upload_transfer(
        &mut self,
        access: &SyncAccess,
        package: &Path,
        pending_path: &Path,
        destination: &Path,
        retry: bool,
    ) -> Result<u64> {
        self.vault()?;
        if self.dirty {
            return Err(SessionError::Unsaved);
        }
        if pending_path == destination {
            return Err(SessionError::SyncConfiguration);
        }
        let key = sync_transfer::import(package, access.vault_id, access.device_id, &access.code)?;
        let prepared = if retry {
            eyrax_vault::sync_http::PreparedPush::resume(
                pending_path,
                &key,
                access.vault_id,
                access.device_id,
            )?
        } else {
            let random = eyrax_vault::sync_envelope::generate_key()?;
            let mut operation_id = [0; 16];
            operation_id.copy_from_slice(&random[..16]);
            operation_id[6] = (operation_id[6] & 0x0f) | 0x40;
            operation_id[8] = (operation_id[8] & 0x3f) | 0x80;
            let context = eyrax_vault::sync_envelope::OperationContext {
                vault_id: access.vault_id,
                device_id: access.device_id,
                operation_id,
                base_revision: self
                    .vault()?
                    .sync_checkpoint()
                    .map_or(0, |saved| saved.remote_revision),
            };
            let prepared =
                eyrax_vault::sync_http::PreparedPush::new(self.vault()?, &key, &context)?;
            prepared.save_new(pending_path)?;
            prepared
        };
        if destination
            .try_exists()
            .map_err(eyrax_vault::Error::Storage)?
        {
            return Err(eyrax_vault::Error::Storage(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "El destino debe ser nuevo.",
            ))
            .into());
        }
        let revision = access
            .client
            .push_and_save(
                self.vault.as_mut().ok_or(SessionError::Locked)?,
                &access.token,
                &key,
                &prepared,
                destination,
            )
            .map_err(|error| match error {
                eyrax_vault::sync_http::DownloadError::Vault(eyrax_vault::Error::Stale) => {
                    SessionError::SyncConflict
                }
                error => SessionError::Sync(error),
            })?;
        self.pending = None;
        self.dirty = false;
        self.resolution_plan = None;
        Ok(revision)
    }

    pub fn download_transfer(
        &mut self,
        access: &SyncAccess,
        package: &Path,
        destination: &Path,
    ) -> Result<DownloadReport> {
        self.vault()?;
        if self.dirty {
            return Err(SessionError::Unsaved);
        }
        if destination
            .try_exists()
            .map_err(eyrax_vault::Error::Storage)?
        {
            return Err(eyrax_vault::Error::Storage(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "El destino debe ser nuevo.",
            ))
            .into());
        }
        let key = sync_transfer::import(package, access.vault_id, access.device_id, &access.code)?;
        let previous = self
            .vault()?
            .sync_checkpoint()
            .map_or(0, |saved| saved.remote_revision);
        let (remote_revision, more) = access
            .client
            .pull_latest(
                self.vault.as_mut().ok_or(SessionError::Locked)?,
                &access.token,
                &key,
                access.vault_id,
                destination,
            )
            .map_err(|error| match error {
                eyrax_vault::sync_http::DownloadError::Vault(eyrax_vault::Error::Stale) => {
                    SessionError::SyncConflict
                }
                error => SessionError::Sync(error),
            })?;
        let created_copy = remote_revision != previous;
        if created_copy {
            self.pending = None;
            self.dirty = false;
            self.resolution_plan = None;
        }
        Ok(DownloadReport {
            remote_revision,
            more,
            created_copy,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    const ID: &str = "01010101-0101-0101-0101-010101010101";

    #[test]
    #[ignore = "requires the isolated ASP.NET/PostgreSQL HTTPS test harness"]
    fn shares_against_api() {
        use eyrax_vault::sync_http::DownloadError;
        use time::{format_description::well_known::Rfc3339, OffsetDateTime};
        let origin = std::env::var("EYRAX_SYNC_ORIGIN").unwrap();
        let certificate = data_encoding::BASE64
            .decode(std::env::var("EYRAX_SYNC_TEST_CERT").unwrap().as_bytes())
            .unwrap();
        let owner_token = Zeroizing::new(std::env::var("EYRAX_SYNC_SENDER").unwrap());
        let guest_token = Zeroizing::new(std::env::var("EYRAX_SHARE_GUEST").unwrap());
        let access = |token: &str, id: &str| {
            let mut access = ShareAccess::new(&origin, token, id).unwrap();
            access.client = access
                .client
                .with_local_test_certificate(&certificate)
                .unwrap();
            access
        };
        let vault_id = "00000000-0000-4000-8000-000000000001";
        let recipient = "00000000-0000-4000-8000-000000000006";
        let share_id = "00000000-0000-4000-8000-000000000031";
        let folder = tempfile::tempdir().unwrap();
        let mut session = Session::default();
        session
            .create(
                &folder.path().join("owner.eyrax"),
                b"synthetic-https-owner-master",
            )
            .unwrap();
        session
            .add_login(
                "API shared entry",
                "synthetic-user",
                "https://example.invalid",
                "fictitious-api-password",
            )
            .unwrap();
        session
            .add_login(
                "Unshared entry",
                "other",
                "https://other.invalid",
                "never-published-password",
            )
            .unwrap();
        let id = session.summary().unwrap().entries[0].id;
        let before = serde_json::to_value(session.summary().unwrap()).unwrap();
        let path = folder.path().join("retained.eyrax-share");
        let code = session.export_share(id, &path).unwrap();
        let original = std::fs::read(&path).unwrap();
        let future = (OffsetDateTime::now_utc() + time::Duration::hours(1))
            .format(&Rfc3339)
            .unwrap();
        let target = ShareTarget::new(vault_id, recipient, &future).unwrap();
        let owner = access(&owner_token, share_id);
        let guest = access(&guest_token, share_id);
        let private_mode = std::env::var("Sync__PrivateOwnerId").is_ok();
        let guest_publish_status = if private_mode { 401 } else { 409 };
        assert!(matches!(
            guest.publish_file(&target, &path, &code, true),
            Err(SessionError::Sync(DownloadError::Status(status))) if status == guest_publish_status
        ));
        assert!(matches!(
            owner.publish_file(&target, &path, &code, false),
            Err(SessionError::ConfirmationRequired)
        ));
        owner.publish_file(&target, &path, &code, true).unwrap();
        assert!(matches!(
            owner.publish_file(&target, &path, &code, true),
            Err(SessionError::Sync(DownloadError::Status(409)))
        ));
        assert!(matches!(
            owner.read(&code),
            Err(SessionError::Sync(DownloadError::Status(404)))
        ));
        let shared = guest.read(&code).unwrap();
        assert_eq!(shared.title, "API shared entry");
        assert_eq!(shared.password, "fictitious-api-password");
        assert!(!serde_json::to_string(&shared)
            .unwrap()
            .contains("never-published-password"));
        assert!(guest.read(&"00".repeat(32)).is_err());
        let guest_revoke_status = if private_mode { 401 } else { 404 };
        assert!(matches!(
            guest.revoke(true),
            Err(SessionError::Sync(DownloadError::Status(status))) if status == guest_revoke_status
        ));
        owner.revoke(true).unwrap();
        assert!(matches!(
            guest.read(&code),
            Err(SessionError::Sync(DownloadError::Status(404)))
        ));
        let expiring_id = "00000000-0000-4000-8000-000000000032";
        let expiry = OffsetDateTime::now_utc() + time::Duration::seconds(15);
        let target =
            ShareTarget::new(vault_id, recipient, &expiry.format(&Rfc3339).unwrap()).unwrap();
        access(&owner_token, expiring_id)
            .publish_file(&target, &path, &code, true)
            .unwrap();
        let expiring_guest = access(&guest_token, expiring_id);
        assert_eq!(
            expiring_guest.read(&code).unwrap().username,
            "synthetic-user"
        );
        let wait = (expiry + time::Duration::seconds(1) - OffsetDateTime::now_utc())
            .max(time::Duration::ZERO);
        std::thread::sleep(wait.unsigned_abs());
        assert!(matches!(
            expiring_guest.read(&code),
            Err(SessionError::Sync(DownloadError::Status(404)))
        ));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(
            serde_json::to_value(session.summary().unwrap()).unwrap(),
            before
        );
    }

    #[test]
    fn share_publication_requires_confirmation_valid_expiry_and_an_authenticated_copy() {
        let future = (time::OffsetDateTime::now_utc() + time::Duration::hours(1))
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();
        for expiry in ["invalid", "2000-01-01T00:00:00Z", "9999-01-01T00:00:00Z"] {
            assert!(ShareTarget::new(ID, ID, expiry).is_err());
        }
        let target = ShareTarget::new(ID, ID, &future).unwrap();
        let access = ShareAccess::new("https://example.invalid", "synthetic-token", ID).unwrap();
        let path = Path::new("nonexistent-share-file");
        assert!(matches!(
            access.publish_file(&target, path, &"00".repeat(32), false),
            Err(SessionError::ConfirmationRequired)
        ));
        assert!(matches!(
            access.publish_file(&target, path, "invalid", true),
            Err(SessionError::ShareCode)
        ));
    }

    #[test]
    fn share_access_validates_before_network_and_requires_revocation_confirmation() {
        for (origin, token, id) in [
            ("http://example.invalid", "token", ID),
            ("https://example.invalid", "", ID),
            ("https://example.invalid", "token\r\ninvalid", ID),
            (
                "https://example.invalid",
                "token",
                "00000000-0000-0000-0000-000000000000",
            ),
        ] {
            assert!(ShareAccess::new(origin, token, id).is_err());
        }
        let access = ShareAccess::new("https://example.invalid", "synthetic-token", ID).unwrap();
        assert!(matches!(
            access.revoke(false),
            Err(SessionError::ConfirmationRequired)
        ));
        for code in ["invalid", &"g".repeat(64)] {
            assert!(matches!(access.read(code), Err(SessionError::ShareCode)));
        }
    }

    #[test]
    fn remote_share_reads_one_entry_over_tls_and_revokes_without_adopting_a_vault() {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
            sync::Arc,
            time::{Duration, Instant},
        };
        let folder = tempfile::tempdir().unwrap();
        let mut vault = eyrax_vault::Vault::empty(b"synthetic-share-master").unwrap();
        let id = vault
            .add_login(
                "Synthetic shared",
                "reader",
                "https://example.invalid",
                "fictitious-password",
            )
            .unwrap();
        vault
            .add_login(
                "Never shared",
                "other",
                "https://other.invalid",
                "different-secret",
            )
            .unwrap();
        let share_path = folder.path().join("recoverable.eyrax-share");
        let code = vault.share_entry(id, &share_path).unwrap();
        let envelope = std::fs::read(&share_path).unwrap();
        let original = envelope.clone();
        let upload_expected = data_encoding::BASE64.encode(&envelope);
        let secret_code = data_encoding::HEXLOWER.encode(code.as_ref());
        let cert = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let der = cert.cert.der().clone();
        let tls = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![der.clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der())
                    .into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("https://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let tls = Arc::new(tls);
            for (method, status, body) in [
                ("PUT", "201 Created", Vec::new()),
                ("PUT", "409 Conflict", Vec::new()),
                ("GET", "200 OK", envelope.clone()),
                ("GET", "200 OK", envelope),
                ("DELETE", "204 No Content", Vec::new()),
                ("GET", "404 Not Found", Vec::new()),
                ("DELETE", "403 Forbidden", Vec::new()),
            ] {
                let deadline = Instant::now() + Duration::from_secs(10);
                let socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            std::thread::sleep(Duration::from_millis(10))
                        }
                        Err(error) => panic!("TLS share fixture: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                socket
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut stream = BufReader::new(rustls::StreamOwned::new(
                    rustls::ServerConnection::new(tls.clone()).unwrap(),
                    socket,
                ));
                let mut headers = String::new();
                while !headers.ends_with("\r\n\r\n") {
                    assert!(stream.read_line(&mut headers).unwrap() > 0);
                }
                assert!(headers.starts_with(&format!("{method} /v1/shares/{ID} ")));
                assert!(headers
                    .to_ascii_lowercase()
                    .contains("authorization: bearer synthetic-share-token\r\n"));
                assert!(!headers.contains("fictitious-password"));
                if method == "PUT" {
                    let size: usize = headers
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|value| value.trim().parse().unwrap())
                        })
                        .unwrap();
                    assert!(size < 1048576);
                    let mut uploaded = vec![0; size];
                    stream.read_exact(&mut uploaded).unwrap();
                    let value: serde_json::Value = serde_json::from_slice(&uploaded).unwrap();
                    assert_eq!(value["envelope"], upload_expected);
                    assert_eq!(value["vaultId"], ID);
                    assert_eq!(value["recipient"], ID);
                    assert_eq!(value.as_object().unwrap().len(), 4);
                    let text = String::from_utf8(uploaded).unwrap();
                    assert!(!text.contains(&secret_code));
                    assert!(!text.contains("fictitious-password"));
                }
                write!(
                    stream.get_mut(),
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                    body.len()
                )
                .unwrap();
                stream.get_mut().write_all(&body).unwrap();
                stream.get_mut().flush().unwrap();
            }
        });
        let mut access = ShareAccess::new(&origin, "synthetic-share-token", ID).unwrap();
        access.client = access.client.with_local_test_certificate(&der).unwrap();
        let encoded = Zeroizing::new(data_encoding::HEXLOWER.encode(code.as_ref()));
        let future = (time::OffsetDateTime::now_utc() + time::Duration::hours(1))
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();
        let target = ShareTarget::new(ID, ID, &future).unwrap();
        assert!(access
            .publish_file(&target, &share_path, &"00".repeat(32), true)
            .is_err());
        access
            .publish_file(&target, &share_path, &encoded, true)
            .unwrap();
        assert!(matches!(
            access.publish_file(&target, &share_path, &encoded, true),
            Err(SessionError::Sync(
                eyrax_vault::sync_http::DownloadError::Status(409)
            ))
        ));
        assert_eq!(std::fs::read(&share_path).unwrap(), original);
        let mut session = Session::default();
        session
            .create(
                &folder.path().join("local.eyrax"),
                b"synthetic-local-master",
            )
            .unwrap();
        let before = serde_json::to_value(session.summary().unwrap()).unwrap();
        let shared = access.read(&encoded).unwrap();
        assert_eq!(shared.title, "Synthetic shared");
        assert_eq!(shared.password, "fictitious-password");
        assert!(!serde_json::to_string(&shared)
            .unwrap()
            .contains("different-secret"));
        assert!(access.read(&"00".repeat(32)).is_err());
        assert!(matches!(
            access.revoke(false),
            Err(SessionError::ConfirmationRequired)
        ));
        access.revoke(true).unwrap();
        assert!(matches!(
            access.read(&encoded),
            Err(SessionError::Sync(
                eyrax_vault::sync_http::DownloadError::Status(404)
            ))
        ));
        assert!(matches!(
            access.revoke(true),
            Err(SessionError::Sync(
                eyrax_vault::sync_http::DownloadError::Status(403)
            ))
        ));
        assert_eq!(
            serde_json::to_value(session.summary().unwrap()).unwrap(),
            before
        );
        session.lock(false).unwrap();
        assert!(session.summary().is_err());
        server.join().unwrap();
    }

    #[test]
    fn conflict_copy_requires_a_checkpoint_before_network_or_package_access() {
        let folder = tempfile::tempdir().unwrap();
        let mut session = Session::default();
        let access = SyncAccess::new(
            "https://example.invalid",
            "synthetic-token",
            ID,
            ID,
            &"07".repeat(32),
        )
        .unwrap();
        let missing = folder.path().join("missing.eyrax-key");
        let destination = folder.path().join("remote.eyrax");
        assert!(session
            .download_conflict_transfer(&access, &missing, &destination)
            .is_err());
        session
            .create(
                &folder.path().join("initial.eyrax"),
                b"fictitious-conflict-master",
            )
            .unwrap();
        assert!(matches!(
            session.download_conflict_transfer(&access, &missing, &destination),
            Err(SessionError::NoSyncCheckpoint)
        ));
        assert!(!destination.exists());
    }

    #[test]
    fn sync_packages_preserve_state_and_transfer_existing_key_with_fresh_code() {
        let folder = tempfile::tempdir().unwrap();
        let target = PackageTarget::new(ID, "02020202-0202-0202-0202-020202020202").unwrap();
        let second = PackageTarget::new(ID, "03030303-0303-0303-0303-030303030303").unwrap();
        assert!(PackageTarget::new("invalid", ID).is_err());
        let source = folder.path().join("source.eyrax-key");
        let destination = folder.path().join("destination.eyrax-key");
        let mut session = Session::default();
        assert!(session.create_sync_package(&target, &source, true).is_err());
        session
            .create(
                &folder.path().join("vault.eyrax"),
                b"fictitious-package-master",
            )
            .unwrap();
        session
            .add_login("Conservar", "", "", "fictitious-only")
            .unwrap();
        let before = serde_json::to_value(session.summary().unwrap()).unwrap();
        assert!(session
            .create_sync_package(&target, &source, false)
            .is_err());
        assert!(!source.exists());
        let code = session.create_sync_package(&target, &source, true).unwrap();
        assert_eq!(code.len(), 64);
        let access = PackageAccess::new(ID, "02020202-0202-0202-0202-020202020202", &code).unwrap();
        let key = sync_transfer::import(&source, target.vault_id, target.device_id, &access.code)
            .unwrap();
        let source_bytes = std::fs::read(&source).unwrap();
        let new_code = session
            .transfer_sync_package(&access, &source, &second, &destination)
            .unwrap();
        assert_ne!(code.as_str(), new_code.as_str());
        let new_access =
            PackageAccess::new(ID, "03030303-0303-0303-0303-030303030303", &new_code).unwrap();
        assert_eq!(
            *sync_transfer::import(
                &destination,
                second.vault_id,
                second.device_id,
                &new_access.code
            )
            .unwrap(),
            *key
        );
        assert!(sync_transfer::import(
            &destination,
            target.vault_id,
            target.device_id,
            &new_access.code
        )
        .is_err());
        let saved = std::fs::read(&destination).unwrap();
        assert!(session
            .transfer_sync_package(&access, &source, &second, &destination)
            .is_err());
        assert_eq!(std::fs::read(&destination).unwrap(), saved);
        let wrong =
            PackageAccess::new(ID, "02020202-0202-0202-0202-020202020202", &"00".repeat(32))
                .unwrap();
        let failed = folder.path().join("failed.eyrax-key");
        assert!(session
            .transfer_sync_package(&wrong, &source, &second, &failed)
            .is_err());
        assert!(!failed.exists());
        assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
        assert_eq!(
            serde_json::to_value(session.summary().unwrap()).unwrap(),
            before
        );
    }

    #[test]
    fn device_access_requires_valid_input_and_explicit_revocation_confirmation() {
        assert!(DeviceAccess::new("http://example.invalid", "synthetic-token", ID).is_err());
        assert!(DeviceAccess::new("https://example.invalid", "", ID).is_err());
        assert!(DeviceAccess::new(
            "https://example.invalid",
            "synthetic-token",
            "00000000-0000-0000-0000-000000000000"
        )
        .is_err());
        let access = DeviceAccess::new("https://example.invalid", "synthetic-token", ID).unwrap();
        assert!(matches!(
            access.apply(true, false),
            Err(SessionError::ConfirmationRequired)
        ));
    }

    #[test]
    fn device_management_uses_tls_and_accepts_only_expected_statuses() {
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
            sync::Arc,
            time::{Duration, Instant},
        };
        let cert = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let der = cert.cert.der().clone();
        let tls = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![der.clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der())
                    .into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("https://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let tls = Arc::new(tls);
            for (method, status) in [
                ("POST", "201 Created"),
                ("DELETE", "204 No Content"),
                ("POST", "403 Forbidden"),
                ("POST", "409 Conflict"),
                ("DELETE", "404 Not Found"),
            ] {
                let deadline = Instant::now() + Duration::from_secs(10);
                let socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            std::thread::sleep(Duration::from_millis(10))
                        }
                        Err(error) => panic!("TLS device fixture: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut stream = BufReader::new(rustls::StreamOwned::new(
                    rustls::ServerConnection::new(tls.clone()).unwrap(),
                    socket,
                ));
                let mut headers = String::new();
                while !headers.ends_with("\r\n\r\n") {
                    assert!(stream.read_line(&mut headers).unwrap() > 0);
                }
                assert!(headers.starts_with(&format!(
                    "{method} /v1/devices/01010101-0101-0101-0101-010101010101 "
                )));
                assert!(headers
                    .to_ascii_lowercase()
                    .contains("authorization: bearer synthetic-admin-token\r\n"));
                write!(
                    stream.get_mut(),
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
                )
                .unwrap();
                stream.get_mut().flush().unwrap();
            }
        });
        let mut access = DeviceAccess::new(&origin, "synthetic-admin-token", ID).unwrap();
        access.client = access.client.with_local_test_certificate(&der).unwrap();
        assert!(matches!(
            access.apply(true, false),
            Err(SessionError::ConfirmationRequired)
        ));
        access.apply(false, false).unwrap();
        access.apply(true, true).unwrap();
        for (revoke, status) in [(false, 403), (false, 409), (true, 404)] {
            assert!(
                matches!(access.apply(revoke,true),Err(SessionError::Sync(eyrax_vault::sync_http::DownloadError::Status(actual))) if actual==status)
            );
        }
        server.join().unwrap();
    }

    #[test]
    fn uploads_require_saved_vault_and_preserve_pending_paths() {
        let folder = tempfile::tempdir().unwrap();
        let access = SyncAccess::new(
            "https://example.invalid",
            "synthetic-token",
            ID,
            ID,
            &"07".repeat(32),
        )
        .unwrap();
        let package = folder.path().join("missing.eyrax-key");
        let pending = folder.path().join("pending.eyrax-push");
        let destination = folder.path().join("synced.eyrax");
        let mut session = Session::default();
        assert!(session
            .upload_transfer(&access, &package, &pending, &destination, false)
            .is_err());
        session
            .create(
                &folder.path().join("initial.eyrax"),
                b"fictitious-upload-master",
            )
            .unwrap();
        session
            .add_login("Pendiente", "", "", "fictitious-only")
            .unwrap();
        assert!(matches!(
            session.upload_transfer(&access, &package, &pending, &destination, false),
            Err(SessionError::Unsaved)
        ));
        assert!(!pending.exists());
        assert!(!destination.exists());
    }

    #[test]
    fn upload_retries_identical_pending_after_restart_and_local_write_failure() {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
            sync::Arc,
            time::{Duration, Instant},
        };
        let folder = tempfile::tempdir().unwrap();
        let master = b"fictitious-upload-local-master";
        let cert = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let der = cert.cert.der().clone();
        let tls = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![der.clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der())
                    .into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("https://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let tls = Arc::new(tls);
            let mut first = None;
            for (index, status) in ["201 Created", "200 OK", "409 Conflict"]
                .into_iter()
                .enumerate()
            {
                let deadline = Instant::now() + Duration::from_secs(20);
                let socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            std::thread::sleep(Duration::from_millis(10))
                        }
                        Err(error) => panic!("TLS upload fixture: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let stream = rustls::StreamOwned::new(
                    rustls::ServerConnection::new(tls.clone()).unwrap(),
                    socket,
                );
                let mut stream = BufReader::new(stream);
                let mut headers = String::new();
                while !headers.ends_with("\r\n\r\n") {
                    assert!(stream.read_line(&mut headers).unwrap() > 0);
                }
                assert!(headers.starts_with(
                    "POST /v1/vaults/01010101-0101-0101-0101-010101010101/operations "
                ));
                let headers = headers.to_ascii_lowercase();
                assert!(headers.contains("authorization: bearer synthetic-token\r\n"));
                let length: usize = headers
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length: "))
                    .unwrap()
                    .parse()
                    .unwrap();
                assert!(length < 2 * 1024 * 1024);
                let mut body = vec![0; length];
                stream.read_exact(&mut body).unwrap();
                if index == 0 {
                    first = Some(body.clone());
                } else if index == 1 {
                    assert_eq!(first.as_ref().unwrap(), &body);
                }
                let operation: serde_json::Value = serde_json::from_slice(&body).unwrap();
                let receipt=serde_json::json!({"operationId":operation["operationId"],"revision":if index<2 {1}else{2}}).to_string();
                write!(
                    stream.get_mut(),
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{receipt}",
                    receipt.len()
                )
                .unwrap();
                stream.get_mut().flush().unwrap();
            }
        });
        let package = folder.path().join("transfer.eyrax-key");
        let code = sync_transfer::export(&package, [1; 16], [2; 16], &[7; 32]).unwrap();
        let code = data_encoding::HEXLOWER.encode(code.as_ref());
        let mut access = SyncAccess::new(
            &origin,
            "synthetic-token",
            ID,
            "02020202-0202-0202-0202-020202020202",
            &code,
        )
        .unwrap();
        access.client = access.client.with_local_test_certificate(&der).unwrap();
        let initial = folder.path().join("initial.eyrax");
        let source = folder.path().join("saved.eyrax");
        let queue = folder.path().join("pending.eyrax-push");
        let destination = folder.path().join("synced.eyrax");
        let mut session = Session::default();
        session.create(&initial, master).unwrap();
        session
            .add_login("Enviar", "", "", "fictitious-upload-password")
            .unwrap();
        session.save(&source).unwrap();
        assert!(session
            .upload_transfer(
                &access,
                &package,
                &queue,
                &folder.path().join("missing/ack.eyrax"),
                false
            )
            .is_err());
        assert!(session.vault().unwrap().sync_checkpoint().is_none());
        let bytes = std::fs::read(&queue).unwrap();
        assert!(!bytes
            .windows(b"fictitious-upload-password".len())
            .any(|chunk| chunk == b"fictitious-upload-password"));
        drop(session);
        let mut session = Session::default();
        session.open(&source, master).unwrap();
        assert_eq!(
            session
                .upload_transfer(&access, &package, &queue, &destination, true)
                .unwrap(),
            1
        );
        assert_eq!(std::fs::read(&queue).unwrap(), bytes);
        assert_eq!(
            eyrax_vault::Vault::open(&destination, master)
                .unwrap()
                .sync_checkpoint()
                .unwrap()
                .remote_revision,
            1
        );
        let conflict = folder.path().join("conflict.eyrax");
        let conflict_queue = folder.path().join("conflict.eyrax-push");
        assert!(matches!(
            session.upload_transfer(&access, &package, &conflict_queue, &conflict, false),
            Err(SessionError::Sync(
                eyrax_vault::sync_http::DownloadError::Status(409)
            ))
        ));
        assert!(conflict_queue.exists());
        assert!(!conflict.exists());
        assert_eq!(
            session
                .vault()
                .unwrap()
                .sync_checkpoint()
                .unwrap()
                .remote_revision,
            1
        );
        server.join().unwrap();
        session
            .add_login("Cambio posterior", "", "", "fictitious-later-password")
            .unwrap();
        session.save(&folder.path().join("later.eyrax")).unwrap();
        let replacement = folder.path().join("replacement.eyrax-key");
        let target = PackageTarget::new(ID, "02020202-0202-0202-0202-020202020202").unwrap();
        assert!(matches!(
            session.create_sync_package(&target, &replacement, true),
            Err(SessionError::ExistingSyncKey)
        ));
        assert!(!replacement.exists());
        assert!(matches!(
            session.upload_transfer(&access, &package, &queue, &conflict, true),
            Err(SessionError::SyncConflict)
        ));
        assert!(!conflict.exists());
        assert_eq!(std::fs::read(&queue).unwrap(), bytes);
    }

    #[test]
    fn rejects_invalid_sync_access_and_preserves_dirty_or_locked_session() {
        let code = "07".repeat(32);
        for origin in [
            "http://example.invalid",
            "https://example.invalid/path",
            "https://x@example.invalid",
        ] {
            assert!(SyncAccess::new(origin, "synthetic-token", ID, ID, &code).is_err());
        }
        for token in ["", "line\r\nbreak"] {
            assert!(SyncAccess::new("https://example.invalid", token, ID, ID, &code).is_err());
        }
        for id in ["invalid", "00000000-0000-0000-0000-000000000000"] {
            assert!(
                SyncAccess::new("https://example.invalid", "synthetic-token", id, ID, &code)
                    .is_err()
            );
        }
        assert!(SyncAccess::new(
            "https://example.invalid",
            "synthetic-token",
            ID,
            ID,
            "invalid"
        )
        .is_err());
        let access =
            SyncAccess::new("https://example.invalid", "synthetic-token", ID, ID, &code).unwrap();
        let folder = tempfile::tempdir().unwrap();
        let mut session = Session::default();
        let destination = folder.path().join("download.eyrax");
        let missing = folder.path().join("missing.eyrax-key");
        assert!(session
            .download_transfer(&access, &missing, &destination)
            .is_err());
        session
            .create(
                &folder.path().join("initial.eyrax"),
                b"fictitious-sync-master",
            )
            .unwrap();
        session
            .add_login("Conservar", "", "", "fictitious-only")
            .unwrap();
        assert!(session
            .download_transfer(&access, &missing, &destination)
            .is_err());
        assert_eq!(session.summary().unwrap().entries[0].title, "Conservar");
        assert!(!destination.exists());
    }

    #[test]
    fn downloads_authenticated_snapshot_over_tls_and_preserves_state_on_error() {
        use eyrax_vault::{sync_envelope::OperationContext, Vault};
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
            sync::Arc,
            time::{Duration, Instant},
        };
        let folder = tempfile::tempdir().unwrap();
        let master = b"fictitious-sync-local-master";
        let mut remote = Vault::empty(b"fictitious-remote-master").unwrap();
        remote
            .add_login(
                "Remota",
                "demo",
                "https://example.invalid",
                "fictitious-downloaded-password",
            )
            .unwrap();
        let context = OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let envelope = remote.seal_sync_snapshot(&[7; 32], &context).unwrap();
        let body = serde_json::to_string(&serde_json::json!({"operations":[{"deviceId":"02020202-0202-0202-0202-020202020202","revision":1,"push":{"operationId":"03030303-0303-0303-0303-030303030303","baseRevision":0,"envelope":data_encoding::BASE64.encode(&envelope)}}],"nextCursor":null})).unwrap();
        remote
            .edit_login_details(1, ["Remota posterior", "demo", "https://example.invalid"])
            .unwrap();
        let context = OperationContext {
            operation_id: [4; 16],
            base_revision: 1,
            ..context
        };
        let envelope = remote.seal_sync_snapshot(&[7; 32], &context).unwrap();
        let conflict_body=serde_json::to_string(&serde_json::json!({"operations":[{"deviceId":"02020202-0202-0202-0202-020202020202","revision":2,"push":{"operationId":"04040404-0404-0404-0404-040404040404","baseRevision":1,"envelope":data_encoding::BASE64.encode(&envelope)}}],"nextCursor":null})).unwrap();
        let cert = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let der = cert.cert.der().clone();
        let tls = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![der.clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der())
                    .into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("https://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let tls = Arc::new(tls);
            for (status, body) in [
                ("200 OK", body),
                ("200 OK", r#"{"operations":[],"nextCursor":null}"#.into()),
                ("401 Unauthorized", String::new()),
                ("200 OK", "invalid".into()),
                ("200 OK", r#"{"operations":[],"nextCursor":null}"#.into()),
                ("200 OK", conflict_body),
                ("401 Unauthorized", String::new()),
                ("200 OK", "invalid".into()),
            ] {
                let deadline = Instant::now() + Duration::from_secs(15);
                let socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            std::thread::sleep(Duration::from_millis(10))
                        }
                        Err(error) => panic!("TLS fixture accept: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let stream = rustls::StreamOwned::new(
                    rustls::ServerConnection::new(tls.clone()).unwrap(),
                    socket,
                );
                let mut stream = BufReader::new(stream);
                let mut headers = String::new();
                while !headers.ends_with("\r\n\r\n") {
                    assert!(stream.read_line(&mut headers).unwrap() > 0);
                }
                assert!(headers.starts_with(
                    "GET /v1/vaults/01010101-0101-0101-0101-010101010101/operations?"
                ));
                assert!(headers
                    .to_ascii_lowercase()
                    .contains("authorization: bearer synthetic-token\r\n"));
                write!(
                    stream.get_mut(),
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
                stream.get_mut().flush().unwrap();
            }
        });
        let package = folder.path().join("transfer.eyrax-key");
        let code = sync_transfer::export(&package, [1; 16], [2; 16], &[7; 32]).unwrap();
        let code = data_encoding::HEXLOWER.encode(code.as_ref());
        let mut access = SyncAccess::new(
            &origin,
            "synthetic-token",
            ID,
            "02020202-0202-0202-0202-020202020202",
            &code,
        )
        .unwrap();
        access.client = access.client.with_local_test_certificate(&der).unwrap();
        let mut session = Session::default();
        session
            .create(&folder.path().join("initial.eyrax"), master)
            .unwrap();
        let destination = folder.path().join("downloaded.eyrax");
        let result = session
            .download_transfer(&access, &package, &destination)
            .unwrap();
        assert!(result.created_copy);
        assert_eq!(result.remote_revision, 1);
        assert!(!result.more);
        assert_eq!(
            session.reveal(1).unwrap().as_str(),
            "fictitious-downloaded-password"
        );
        assert!(!session.summary().unwrap().dirty);
        assert_eq!(Vault::open(&destination, master).unwrap().revision(), 1);
        let unchanged = folder.path().join("no-update.eyrax");
        assert!(
            !session
                .download_transfer(&access, &package, &unchanged)
                .unwrap()
                .created_copy
        );
        assert!(!unchanged.exists());
        let failed = folder.path().join("failed.eyrax");
        assert!(session
            .download_transfer(&access, &package, &failed)
            .is_err());
        assert!(session
            .download_transfer(&access, &package, &failed)
            .is_err());
        assert!(!failed.exists());
        assert_eq!(session.summary().unwrap().entries[0].title, "Remota");
        assert!(session
            .download_transfer(&access, &package, &destination)
            .is_err());
        let wrong = SyncAccess::new(
            &origin,
            "synthetic-token",
            ID,
            "02020202-0202-0202-0202-020202020202",
            &"00".repeat(32),
        )
        .unwrap();
        assert!(session
            .download_transfer(&wrong, &package, &failed)
            .is_err());
        session
            .add_login("Local", "", "", "fictitious-local-change")
            .unwrap();
        let before = serde_json::to_value(session.summary().unwrap()).unwrap();
        let no_copy = folder.path().join("no-conflict.eyrax");
        let empty = session
            .download_conflict_transfer(&access, &package, &no_copy)
            .unwrap();
        assert!(!empty.created_copy);
        assert!(!no_copy.exists());
        let conflict = folder.path().join("remote-conflict.eyrax");
        let result = session
            .download_conflict_transfer(&access, &package, &conflict)
            .unwrap();
        assert!(result.created_copy);
        assert_eq!(result.remote_revision, 2);
        assert!(!result.more);
        let copy = Vault::open(&conflict, master).unwrap();
        assert_eq!(copy.entries().next().unwrap().1.title, "Remota posterior");
        assert_eq!(copy.entries().count(), 1);
        assert!(session
            .download_conflict_transfer(&access, &package, &failed)
            .is_err());
        assert!(session
            .download_conflict_transfer(&access, &package, &failed)
            .is_err());
        assert!(!failed.exists());
        let bytes = std::fs::read(&conflict).unwrap();
        assert!(session
            .download_conflict_transfer(&access, &package, &conflict)
            .is_err());
        assert_eq!(std::fs::read(&conflict).unwrap(), bytes);
        assert_eq!(
            serde_json::to_value(session.summary().unwrap()).unwrap(),
            before
        );
        server.join().unwrap();
        assert!(matches!(
            session.download_transfer(&access, &package, &failed),
            Err(SessionError::Unsaved)
        ));
        session
            .save(&folder.path().join("local-change.eyrax"))
            .unwrap();
        assert!(matches!(
            session.download_transfer(&access, &package, &failed),
            Err(SessionError::SyncConflict)
        ));
        assert_eq!(session.summary().unwrap().entries.len(), 2);
        assert!(!failed.exists());
    }
}
