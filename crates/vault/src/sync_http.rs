use crate::{sync_envelope, Error, Vault};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path, time::Duration};
use ureq::http::Uri;
use zeroize::Zeroizing;

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("el origen de sincronización debe ser una dirección HTTPS sin ruta ni credenciales")]
    Origin,
    #[error("no se pudo contactar al servidor de sincronización")]
    Transport,
    #[error("el servidor devolvió HTTP {0}")]
    Status(u16),
    #[error(transparent)]
    Vault(#[from] Error),
}

/// Keep this request intact until the server acknowledges it.
pub struct PreparedPush {
    vault_id: [u8; 16],
    context: sync_envelope::OperationContext,
    operation_id: String,
    expected_revision: u64,
    body: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredRequest {
    operation_id: String,
    base_revision: u64,
    envelope: String,
}

impl PreparedPush {
    /// Recovers operation metadata, then authenticates it against the selected device/key.
    pub fn resume(
        path: &Path,
        key: &[u8; 32],
        vault_id: [u8; 16],
        device_id: [u8; 16],
    ) -> Result<Self, Error> {
        let mut body = Vec::new();
        File::open(path)?
            .take((sync_envelope::response_limit(1)? + 1) as u64)
            .read_to_end(&mut body)?;
        if body.len() > sync_envelope::response_limit(1)? {
            return Err(Error::Format);
        }
        let stored: StoredRequest = serde_json::from_slice(&body).map_err(|_| Error::Format)?;
        let hex: String = stored
            .operation_id
            .chars()
            .filter(|character| *character != '-')
            .collect();
        if hex.len() != 32 {
            return Err(Error::Format);
        }
        let mut operation_id = [0; 16];
        data_encoding::HEXLOWER
            .decode_mut(hex.as_bytes(), &mut operation_id)
            .map_err(|_| Error::Format)?;
        if uuid(operation_id) != stored.operation_id {
            return Err(Error::Format);
        }
        Self::reopen(
            path,
            key,
            &sync_envelope::OperationContext {
                vault_id,
                device_id,
                operation_id,
                base_revision: stored.base_revision,
            },
        )
    }

    /// Save only the request metadata and ciphertext. Tokens and keys stay with the caller.
    pub fn save_new(&self, path: &Path) -> Result<(), Error> {
        crate::write_new_file(path, &self.body)
    }

    /// Reopen the exact request and authenticate it against the expected operation.
    pub fn reopen(
        path: &Path,
        key: &[u8; 32],
        context: &sync_envelope::OperationContext,
    ) -> Result<Self, Error> {
        let limit = sync_envelope::response_limit(1)?;
        let mut body = Vec::new();
        File::open(path)?
            .take((limit + 1) as u64)
            .read_to_end(&mut body)?;
        if body.len() > limit
            || context.base_revision >= 9_007_199_254_740_991
            || context.operation_id == [0; 16]
        {
            return Err(Error::Format);
        }
        let request: StoredRequest = serde_json::from_slice(&body).map_err(|_| Error::Format)?;
        if request.operation_id != uuid(context.operation_id)
            || request.base_revision != context.base_revision
        {
            return Err(Error::Format);
        }
        let envelope = data_encoding::BASE64
            .decode(request.envelope.as_bytes())
            .map_err(|_| Error::Format)?;
        sync_envelope::open(key, context, &envelope)?;
        Ok(Self {
            vault_id: context.vault_id,
            context: *context,
            operation_id: request.operation_id,
            expected_revision: context.base_revision + 1,
            body,
        })
    }
    pub fn new(
        vault: &Vault,
        key: &[u8; 32],
        context: &sync_envelope::OperationContext,
    ) -> Result<Self, Error> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Request<'a> {
            operation_id: &'a str,
            base_revision: u64,
            envelope: String,
        }
        match vault.sync_checkpoint() {
            Some(saved)
                if saved.vault_id == context.vault_id
                    && saved.remote_revision == context.base_revision => {}
            None if context.base_revision == 0 => {}
            _ => return Err(Error::Stale),
        }
        if context.base_revision >= 9_007_199_254_740_991 || context.operation_id == [0; 16] {
            return Err(Error::Format);
        }
        let operation_id = uuid(context.operation_id);
        let envelope = vault.seal_sync_snapshot(key, context)?;
        let body = serde_json::to_vec(&Request {
            operation_id: &operation_id,
            base_revision: context.base_revision,
            envelope: data_encoding::BASE64.encode(&envelope),
        })
        .map_err(|_| Error::Format)?;
        Ok(Self {
            vault_id: context.vault_id,
            context: *context,
            operation_id,
            expected_revision: context.base_revision + 1,
            body,
        })
    }

    fn verify_receipt(&self, bytes: &[u8]) -> Result<u64, Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Receipt {
            operation_id: String,
            revision: u64,
        }
        let receipt: Receipt = serde_json::from_slice(bytes).map_err(|_| Error::Format)?;
        if receipt.operation_id != self.operation_id || receipt.revision != self.expected_revision {
            return Err(Error::Format);
        }
        Ok(receipt.revision)
    }

    fn check_snapshot(&self, vault: &Vault, key: &[u8; 32]) -> Result<(), Error> {
        let request: StoredRequest =
            serde_json::from_slice(&self.body).map_err(|_| Error::Format)?;
        let ciphertext = data_encoding::BASE64
            .decode(request.envelope.as_bytes())
            .map_err(|_| Error::Format)?;
        let sent = sync_envelope::open(key, &self.context, &ciphertext)?;
        if sent.as_slice() != vault.sync_snapshot_bytes()?.as_slice() {
            return Err(Error::Stale);
        }
        vault.check_push_base(&self.context)
    }

    fn send_and_record(
        &self,
        vault: &mut Vault,
        key: &[u8; 32],
        destination: &Path,
        send: impl FnOnce(&Self) -> Result<u64, DownloadError>,
    ) -> Result<u64, DownloadError> {
        self.check_snapshot(vault, key)?;
        let revision = send(self)?;
        vault.record_sync_push(&self.context, revision, destination)?;
        Ok(revision)
    }
}

fn uuid(id: [u8; 16]) -> String {
    let h = data_encoding::HEXLOWER.encode(&id);
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

pub struct SyncClient {
    origin: String,
    agent: ureq::Agent,
}

impl SyncClient {
    pub fn publish_share(
        &self,
        token: &str,
        id: [u8; 16],
        vault_id: [u8; 16],
        recipient: [u8; 16],
        envelope: &[u8],
        expires_at: &str,
    ) -> Result<(), DownloadError> {
        let body = serde_json::to_vec(&serde_json::json!({
            "vaultId": uuid(vault_id), "recipient": uuid(recipient),
            "envelope": data_encoding::BASE64.encode(envelope), "expiresAt": expires_at,
        }))
        .map_err(|_| Error::Format)?;
        let authorization = Zeroizing::new(format!("Bearer {token}"));
        let status = self
            .agent
            .put(format!("{}/v1/shares/{}", self.origin, uuid(id)))
            .header("Authorization", authorization.as_str())
            .header("Content-Type", "application/json")
            .send(body.as_slice())
            .map_err(|_| DownloadError::Transport)?
            .status()
            .as_u16();
        if status != 201 {
            return Err(DownloadError::Status(status));
        }
        Ok(())
    }

    pub fn revoke_share(&self, token: &str, id: [u8; 16]) -> Result<(), DownloadError> {
        let authorization = Zeroizing::new(format!("Bearer {token}"));
        let status = self
            .agent
            .delete(format!("{}/v1/shares/{}", self.origin, uuid(id)))
            .header("Authorization", authorization.as_str())
            .call()
            .map_err(|_| DownloadError::Transport)?
            .status()
            .as_u16();
        if status != 204 {
            return Err(DownloadError::Status(status));
        }
        Ok(())
    }

    pub fn read_share(
        &self,
        token: &str,
        id: [u8; 16],
        code: &[u8; 32],
    ) -> Result<crate::share::SharedEntry, DownloadError> {
        if id == [0; 16] {
            return Err(Error::Format.into());
        }
        let authorization = Zeroizing::new(format!("Bearer {token}"));
        let mut response = self
            .agent
            .get(format!("{}/v1/shares/{}", self.origin, uuid(id)))
            .header("Authorization", authorization.as_str())
            .call()
            .map_err(|_| DownloadError::Transport)?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(DownloadError::Status(status));
        }
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((crate::envelope::MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| DownloadError::Transport)?;
        Ok(crate::share::open(&bytes, code)?)
    }

    pub fn register_device(&self, token: &str, device_id: [u8; 16]) -> Result<(), DownloadError> {
        self.change_device(token, device_id, true)
    }

    pub fn revoke_device(&self, token: &str, device_id: [u8; 16]) -> Result<(), DownloadError> {
        self.change_device(token, device_id, false)
    }

    fn change_device(
        &self,
        token: &str,
        device_id: [u8; 16],
        register: bool,
    ) -> Result<(), DownloadError> {
        if device_id == [0; 16] {
            return Err(Error::Format.into());
        }
        let url = format!("{}/v1/devices/{}", self.origin, uuid(device_id));
        let authorization = Zeroizing::new(format!("Bearer {token}"));
        let status = if register {
            self.agent
                .post(url)
                .header("Authorization", authorization.as_str())
                .send_empty()
                .map_err(|_| DownloadError::Transport)?
                .status()
                .as_u16()
        } else {
            self.agent
                .delete(url)
                .header("Authorization", authorization.as_str())
                .call()
                .map_err(|_| DownloadError::Transport)?
                .status()
                .as_u16()
        };
        if status != if register { 201 } else { 204 } {
            return Err(DownloadError::Status(status));
        }
        Ok(())
    }
    #[cfg(feature = "sync-local-test")]
    pub fn with_local_test_certificate(mut self, der: &[u8]) -> Result<Self, DownloadError> {
        use ureq::tls::{Certificate, RootCerts, TlsConfig};
        let uri: Uri = self.origin.parse().map_err(|_| DownloadError::Origin)?;
        if uri.host() != Some("127.0.0.1") {
            return Err(DownloadError::Origin);
        }
        self.agent = Self::config(
            TlsConfig::builder()
                .root_certs(RootCerts::from(vec![Certificate::from_der(der).to_owned()]))
                .build(),
        )
        .into();
        Ok(self)
    }

    /// A failed local save leaves the same prepared operation available for retry.
    pub fn push_and_save(
        &self,
        vault: &mut Vault,
        token: &str,
        key: &[u8; 32],
        pending: &PreparedPush,
        destination: &Path,
    ) -> Result<u64, DownloadError> {
        pending.send_and_record(vault, key, destination, |operation| {
            self.push(token, operation)
        })
    }

    pub fn new(origin: &str) -> Result<Self, DownloadError> {
        let uri: Uri = origin.parse().map_err(|_| DownloadError::Origin)?;
        let authority = uri.authority().ok_or(DownloadError::Origin)?;
        if uri.scheme_str() != Some("https")
            || authority.as_str().contains('@')
            || uri.path() != "/"
            || uri.query().is_some()
        {
            return Err(DownloadError::Origin);
        }
        let agent = Self::config(ureq::tls::TlsConfig::default()).into();
        Ok(Self {
            origin: format!("https://{authority}"),
            agent,
        })
    }

    fn config(tls: ureq::tls::TlsConfig) -> ureq::config::Config {
        ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .tls_config(tls)
            .proxy(None)
            .build()
    }

    pub fn push(&self, token: &str, pending: &PreparedPush) -> Result<u64, DownloadError> {
        let url = format!(
            "{}/v1/vaults/{}/operations",
            self.origin,
            uuid(pending.vault_id)
        );
        let authorization = Zeroizing::new(format!("Bearer {token}"));
        let mut response = self
            .agent
            .post(url)
            .header("Authorization", authorization.as_str())
            .header("Content-Type", "application/json")
            .send(pending.body.as_slice())
            .map_err(|_| DownloadError::Transport)?;
        let status = response.status().as_u16();
        if !matches!(status, 200 | 201) {
            return Err(DownloadError::Status(status));
        }
        let mut receipt = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(513)
            .read_to_end(&mut receipt)
            .map_err(|_| DownloadError::Transport)?;
        if receipt.len() > 512 {
            return Err(Error::Format.into());
        }
        Ok(pending.verify_receipt(&receipt)?)
    }

    pub fn pull(
        &self,
        vault: &mut Vault,
        token: &str,
        key: &[u8; 32],
        vault_id: [u8; 16],
        limit: usize,
        destination: &Path,
    ) -> Result<(u64, bool), DownloadError> {
        let checkpoint = match vault.sync_checkpoint() {
            Some(saved)
                if saved.vault_id == vault_id && saved.local_revision == vault.revision() =>
            {
                (saved.local_revision, saved.remote_revision)
            }
            Some(_) => return Err(Error::Stale.into()),
            None if vault.revision() == 0 => (0, 0),
            None => return Err(Error::Stale.into()),
        };
        let body = self.fetch_page(token, vault_id, checkpoint.1, limit)?;
        let (revision, cursor) =
            vault.apply_sync_response(key, vault_id, checkpoint, limit, &body, destination)?;
        Ok((revision, cursor.is_some()))
    }

    /// Authenticates several pages before publishing a single local snapshot.
    pub fn pull_latest(
        &self,
        vault: &mut Vault,
        token: &str,
        key: &[u8; 32],
        vault_id: [u8; 16],
        destination: &Path,
    ) -> Result<(u64, bool), DownloadError> {
        Self::apply_download(vault, key, vault_id, destination, |after| {
            self.fetch_page(token, vault_id, after, 1)
        })
    }

    fn apply_download(
        vault: &mut Vault,
        key: &[u8; 32],
        vault_id: [u8; 16],
        destination: &Path,
        fetch: impl FnMut(u64) -> Result<Vec<u8>, DownloadError>,
    ) -> Result<(u64, bool), DownloadError> {
        let revision = match vault.sync_checkpoint() {
            Some(saved)
                if saved.vault_id == vault_id && saved.local_revision == vault.revision() =>
            {
                saved.remote_revision
            }
            None if vault.revision() == 0 => 0,
            _ => return Err(Error::Stale.into()),
        };
        let (latest, revision, more) = Self::collect_download(key, vault_id, revision, fetch)?;
        if let Some(payload) = latest {
            let session_id = crate::envelope::random()?;
            Vault::write_payload(destination, &vault.header, &vault.key, &payload)?;
            vault.payload = payload;
            vault.session_id = session_id;
        }
        Ok((revision, more))
    }

    fn collect_download(
        key: &[u8; 32],
        vault_id: [u8; 16],
        mut revision: u64,
        mut fetch: impl FnMut(u64) -> Result<Vec<u8>, DownloadError>,
    ) -> Result<(Option<crate::Payload>, u64, bool), DownloadError> {
        let mut latest = None;
        let mut more = false;
        for _ in 0..32 {
            let bytes = fetch(revision)?;
            let (page, cursor) =
                sync_envelope::verify_api_page(key, vault_id, revision, 1, &bytes)?;
            revision = page.last_revision;
            if let Some(payload) = Vault::sync_payload(vault_id, &page)? {
                latest = Some(payload);
            }
            more = cursor.is_some();
            if !more {
                break;
            }
        }
        Ok((latest, revision, more))
    }

    pub fn download_latest_conflict_copy(
        &self,
        vault: &Vault,
        token: &str,
        key: &[u8; 32],
        destination: &Path,
    ) -> Result<(u64, bool), DownloadError> {
        let checkpoint = vault.sync_checkpoint().ok_or(Error::Stale)?;
        let (latest, revision, more) = Self::collect_download(
            key,
            checkpoint.vault_id,
            checkpoint.remote_revision,
            |after| self.fetch_page(token, checkpoint.vault_id, after, 1),
        )?;
        if let Some(payload) = latest {
            Vault::write_payload(destination, &vault.header, &vault.key, &payload)?;
        }
        Ok((revision, more))
    }

    /// Saves one authenticated remote page as a separate local snapshot.
    pub fn download_conflict_copy(
        &self,
        vault: &Vault,
        token: &str,
        key: &[u8; 32],
        limit: usize,
        destination: &Path,
    ) -> Result<(u64, bool), DownloadError> {
        let checkpoint = vault.sync_checkpoint().ok_or(Error::Stale)?;
        let body = self.fetch_page(
            token,
            checkpoint.vault_id,
            checkpoint.remote_revision,
            limit,
        )?;
        let (page, cursor) = sync_envelope::verify_api_page(
            key,
            checkpoint.vault_id,
            checkpoint.remote_revision,
            limit,
            &body,
        )?;
        if let Some(payload) = Vault::sync_payload(checkpoint.vault_id, &page)? {
            Vault::write_payload(destination, &vault.header, &vault.key, &payload)?;
        }
        Ok((page.last_revision, cursor.is_some()))
    }

    fn fetch_page(
        &self,
        token: &str,
        vault_id: [u8; 16],
        after: u64,
        limit: usize,
    ) -> Result<Vec<u8>, DownloadError> {
        let max_size = sync_envelope::response_limit(limit)?;
        let h = data_encoding::HEXLOWER.encode(&vault_id);
        let id = uuid(vault_id);
        let url = format!(
            "{}/v1/vaults/{id}/operations?limit={limit}&cursor={h}.{after}",
            self.origin
        );
        let authorization = Zeroizing::new(format!("Bearer {token}"));
        let mut response = self
            .agent
            .get(url)
            .header("Authorization", authorization.as_str())
            .call()
            .map_err(|_| DownloadError::Transport)?;
        if response.status().as_u16() != 200 {
            return Err(DownloadError::Status(response.status().as_u16()));
        }
        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((max_size + 1) as u64)
            .read_to_end(&mut body)
            .map_err(|_| DownloadError::Transport)?;
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn failed_later_page_leaves_vault_and_destination_unchanged() {
        let master = b"synthetic-test-master";
        let mut local = Vault::empty(master).unwrap();
        let mut remote = Vault::empty(master).unwrap();
        remote.add_synthetic().unwrap();
        let context = sync_envelope::OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let key = [7; 32];
        let encrypted = remote.seal_sync_snapshot(&key, &context).unwrap();
        let first = serde_json::to_vec(&serde_json::json!({
            "operations": [{ "deviceId": uuid(context.device_id), "revision": 1,
                "push": { "operationId": uuid(context.operation_id), "baseRevision": 0,
                    "envelope": data_encoding::BASE64.encode(&encrypted) } }],
            "nextCursor": "01010101010101010101010101010101.1"
        }))
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("download.eyrax");
        let mut requests = Vec::new();
        let result =
            SyncClient::apply_download(&mut local, &key, context.vault_id, &destination, |after| {
                requests.push(after);
                Ok(if after == 0 {
                    first.clone()
                } else {
                    b"invalid".to_vec()
                })
            });
        assert_eq!(requests, [0, 1]);
        assert!(matches!(result, Err(DownloadError::Vault(Error::Format))));
        assert!(!destination.exists());
        assert!(local.sync_checkpoint().is_none());
        assert_eq!(local.revision(), 0);
        assert_eq!(local.entries().count(), 0);
    }

    use super::*;

    #[test]
    #[ignore = "requires the ASP.NET Core integration harness and PostgreSQL"]
    fn sync_against_api() {
        use ureq::tls::{Certificate, RootCerts, TlsConfig};
        let env = |name| std::env::var(name).unwrap();
        let mut client = SyncClient::new(&env("EYRAX_SYNC_ORIGIN")).unwrap();
        let cert = data_encoding::BASE64
            .decode(env("EYRAX_SYNC_TEST_CERT").as_bytes())
            .unwrap();
        client.agent = SyncClient::config(
            TlsConfig::builder()
                .root_certs(RootCerts::from(vec![
                    Certificate::from_der(&cert).to_owned()
                ]))
                .build(),
        )
        .into();
        let key = sync_envelope::generate_key().unwrap();
        let master = b"synthetic-test-master";
        let id = |last| {
            let mut bytes = [0; 16];
            bytes[6] = 0x40;
            bytes[8] = 0x80;
            bytes[15] = last;
            bytes
        };
        let context = sync_envelope::OperationContext {
            vault_id: id(1),
            device_id: id(3),
            operation_id: id(7),
            base_revision: 0,
        };
        let dir = tempfile::tempdir().unwrap();
        let mut sender = Vault::demo(master).unwrap();
        sender.add_synthetic().unwrap();
        let pending = PreparedPush::new(&sender, &key, &context).unwrap();
        let sender_token = Zeroizing::new(env("EYRAX_SYNC_SENDER"));
        let sent = dir.path().join("sent.eyrax");
        assert_eq!(
            client
                .push_and_save(&mut sender, &sender_token, &key, &pending, &sent)
                .unwrap(),
            1
        );
        assert_eq!(client.push(&sender_token, &pending).unwrap(), 1);
        let mut receiver = Vault::demo(master).unwrap();
        let received = dir.path().join("received.eyrax");
        let token = Zeroizing::new(env("EYRAX_SYNC_RECEIVER"));
        assert_eq!(
            client
                .pull(&mut receiver, &token, &key, id(1), 1, &received)
                .unwrap(),
            (1, false)
        );
        let mut receiver = Vault::open(&received, master).unwrap();
        assert_eq!(receiver.entries().count(), 2);
        let empty = dir.path().join("empty.eyrax");
        assert_eq!(
            client
                .pull(&mut receiver, &token, &key, id(1), 1, &empty)
                .unwrap(),
            (1, false)
        );
        assert!(!empty.exists());

        receiver.add_synthetic().unwrap();
        let second_context = sync_envelope::OperationContext {
            device_id: id(4),
            operation_id: id(8),
            base_revision: 1,
            ..context
        };
        let pending = PreparedPush::new(&receiver, &key, &second_context).unwrap();
        let sent_back = dir.path().join("sent-back.eyrax");
        assert_eq!(
            client
                .push_and_save(&mut receiver, &token, &key, &pending, &sent_back)
                .unwrap(),
            2
        );
        let mut sender = Vault::open(&sent, master).unwrap();
        let received_back = dir.path().join("received-back.eyrax");
        assert_eq!(
            client
                .pull(&mut sender, &sender_token, &key, id(1), 1, &received_back)
                .unwrap(),
            (2, false)
        );
        let mut sender = Vault::open(&received_back, master).unwrap();
        assert_eq!(sender.entries().count(), 3);
        assert_eq!(sender.sync_checkpoint().unwrap().remote_revision, 2);

        sender
            .move_entry(0, ["Personal", "Pruebas", "Dispositivo A"])
            .unwrap();
        receiver
            .move_entry(0, ["Personal", "Pruebas", "Dispositivo B"])
            .unwrap();
        let winner = sync_envelope::OperationContext {
            base_revision: 2,
            operation_id: id(11),
            ..context
        };
        let loser = sync_envelope::OperationContext {
            base_revision: 2,
            operation_id: id(12),
            ..second_context
        };
        let first_pending = PreparedPush::new(&sender, &key, &winner).unwrap();
        let second_pending = PreparedPush::new(&receiver, &key, &loser).unwrap();
        let confirmed = dir.path().join("revision-3.eyrax");
        let conflict = dir.path().join("conflict.eyrax");
        assert_eq!(
            client
                .push_and_save(&mut sender, &sender_token, &key, &first_pending, &confirmed)
                .unwrap(),
            3
        );
        assert!(matches!(
            client.push_and_save(&mut receiver, &token, &key, &second_pending, &conflict),
            Err(DownloadError::Status(409))
        ));
        assert!(!conflict.exists());
        assert_eq!(
            client
                .download_conflict_copy(&receiver, &token, &key, 1, &conflict)
                .unwrap(),
            (3, false)
        );
        let mut remote = Vault::open(&conflict, master).unwrap();
        assert_eq!(remote.sync_checkpoint().unwrap().remote_revision, 3);
        assert_eq!(remote.entries().next().unwrap().1.subgroup, "Dispositivo A");
        assert_eq!(receiver.sync_checkpoint().unwrap().remote_revision, 2);
        assert_eq!(
            receiver.entries().next().unwrap().1.subgroup,
            "Dispositivo B"
        );
        assert!(matches!(
            client.pull(&mut receiver, &token, &key, id(1), 1, &conflict),
            Err(DownloadError::Vault(Error::Stale))
        ));
        assert!(conflict.exists());
        let local = receiver.entries().next().unwrap().1;
        remote
            .move_entry(0, [&local.category, &local.group, &local.subgroup])
            .unwrap();
        let resolution = sync_envelope::OperationContext {
            operation_id: id(13),
            base_revision: 3,
            ..second_context
        };
        let pending = PreparedPush::new(&remote, &key, &resolution).unwrap();
        let resolved = dir.path().join("resolved.eyrax");
        assert_eq!(
            client
                .push_and_save(&mut remote, &token, &key, &pending, &resolved)
                .unwrap(),
            4
        );
        let mut sender = Vault::open(&confirmed, master).unwrap();
        let reconciled = dir.path().join("reconciled.eyrax");
        assert_eq!(
            client
                .pull(&mut sender, &sender_token, &key, id(1), 1, &reconciled)
                .unwrap(),
            (4, false)
        );
        let sender = Vault::open(&reconciled, master).unwrap();
        assert_eq!(sender.entries().next().unwrap().1.subgroup, "Dispositivo B");
        assert_eq!(sender.entries().count(), 3);
        assert_eq!(
            Vault::open(&conflict, master)
                .unwrap()
                .entries()
                .next()
                .unwrap()
                .1
                .subgroup,
            "Dispositivo A"
        );
    }

    #[test]
    fn https_retry_and_redirect() {
        use rustls::pki_types::PrivatePkcs8KeyDer;
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
            sync::Arc,
        };
        use ureq::tls::{Certificate, RootCerts, TlsConfig};

        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let der = cert.cert.der().clone();
        let tls = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![der.clone()],
                PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der()).into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut client = SyncClient::new(&format!("https://localhost:{port}")).unwrap();
        client.agent = SyncClient::config(
            TlsConfig::builder()
                .root_certs(RootCerts::from(vec![
                    Certificate::from_der(der.as_ref()).to_owned()
                ]))
                .build(),
        )
        .into();
        let vault = Vault::demo(b"synthetic-test-master").unwrap();
        let context = sync_envelope::OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let pending = PreparedPush::new(&vault, &[7; 32], &context).unwrap();
        let expected = pending.body.clone();
        let server = std::thread::spawn(move || {
            let tls = Arc::new(tls);
            for status in ["201 Created", "200 OK", "307 Temporary Redirect"] {
                let (socket, _) = listener.accept().unwrap();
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
                assert!(headers.starts_with("POST /v1/vaults/"));
                let headers = headers.to_ascii_lowercase();
                assert!(headers.contains("authorization: bearer synthetic-token\r\n"));
                let length = headers
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length: "))
                    .unwrap()
                    .parse()
                    .unwrap();
                let mut bytes = vec![0; length];
                stream.read_exact(&mut bytes).unwrap();
                assert_eq!(bytes, expected);
                let body = r#"{"operationId":"03030303-0303-0303-0303-030303030303","revision":1}"#;
                write!(stream.get_mut(), "HTTP/1.1 {status}\r\nConnection: close\r\nLocation: https://example.invalid/\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
                stream.get_mut().flush().unwrap();
            }
        });
        assert_eq!(client.push("synthetic-token", &pending).unwrap(), 1);
        assert_eq!(client.push("synthetic-token", &pending).unwrap(), 1);
        assert!(matches!(
            client.push("synthetic-token", &pending),
            Err(DownloadError::Status(307))
        ));
        server.join().unwrap();
    }

    #[test]
    fn retries_identical_accepted_push_after_local_write_failure_and_reopen() {
        let master = b"synthetic-test-master";
        let key = [7; 32];
        let context = sync_envelope::OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.eyrax");
        let existing = dir.path().join("existing.eyrax");
        let queue = dir.path().join("pending.json");
        let target = dir.path().join("synced.eyrax");
        let mut vault = Vault::demo(master).unwrap();
        vault.add_synthetic().unwrap();
        vault.save_new(&source).unwrap();
        let pending = PreparedPush::new(&vault, &key, &context).unwrap();
        pending.save_new(&queue).unwrap();
        std::fs::write(&existing, b"preserve").unwrap();
        let mut accepted = None;
        let receipt = br#"{"operationId":"03030303-0303-0303-0303-030303030303","revision":1}"#;
        let mut send = |operation: &PreparedPush| {
            if let Some(previous) = &accepted {
                assert_eq!(previous, &operation.body);
            } else {
                accepted = Some(operation.body.clone());
            }
            Ok(operation.verify_receipt(receipt)?)
        };
        assert!(matches!(
            pending.send_and_record(&mut vault, &key, &existing, &mut send),
            Err(DownloadError::Vault(Error::Storage(error))) if error.kind() == std::io::ErrorKind::AlreadyExists
        ));
        assert!(vault.sync_checkpoint().is_none());
        assert_eq!(std::fs::read(&existing).unwrap(), b"preserve");
        drop(pending);
        drop(vault);
        let mut vault = Vault::open(&source, master).unwrap();
        assert!(
            PreparedPush::resume(&queue, &[0; 32], context.vault_id, context.device_id).is_err()
        );
        assert!(PreparedPush::resume(&queue, &key, [9; 16], context.device_id).is_err());
        assert!(PreparedPush::resume(&queue, &key, context.vault_id, [9; 16]).is_err());
        let altered = dir.path().join("altered.json");
        let mut body: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&queue).unwrap()).unwrap();
        body["baseRevision"] = serde_json::json!(1);
        std::fs::write(&altered, body.to_string()).unwrap();
        assert!(PreparedPush::resume(&altered, &key, context.vault_id, context.device_id).is_err());
        body["operationId"] = serde_json::json!("invalid");
        std::fs::write(&altered, body.to_string()).unwrap();
        assert!(PreparedPush::resume(&altered, &key, context.vault_id, context.device_id).is_err());
        let pending =
            PreparedPush::resume(&queue, &key, context.vault_id, context.device_id).unwrap();
        assert_eq!(
            pending
                .send_and_record(&mut vault, &key, &target, send)
                .unwrap(),
            1
        );
        let saved = Vault::open(&target, master).unwrap();
        assert_eq!(saved.sync_checkpoint().unwrap().remote_revision, 1);
        assert_eq!(saved.entries().count(), 2);
    }

    #[test]
    fn saves_acknowledged_checkpoint_and_rejects_newer_local_edits() {
        let master = b"synthetic-test-master";
        let mut vault = Vault::demo(master).unwrap();
        let context = sync_envelope::OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let key = [7; 32];
        let pending = PreparedPush::new(&vault, &key, &context).unwrap();
        pending.check_snapshot(&vault, &key).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("acknowledged.eyrax");
        let existing = dir.path().join("existing.eyrax");
        std::fs::write(&existing, b"keep").unwrap();
        let revision = pending
            .verify_receipt(
                br#"{"operationId":"03030303-0303-0303-0303-030303030303","revision":1}"#,
            )
            .unwrap();
        assert!(vault
            .record_sync_push(&context, revision, &existing)
            .is_err());
        assert!(vault.sync_checkpoint().is_none());
        assert_eq!(std::fs::read(&existing).unwrap(), b"keep");
        vault.record_sync_push(&context, revision, &path).unwrap();
        let reopened = Vault::open(&path, master).unwrap();
        assert_eq!(reopened.sync_checkpoint().unwrap().remote_revision, 1);

        vault.add_synthetic().unwrap();
        let next = sync_envelope::OperationContext {
            base_revision: 1,
            operation_id: [4; 16],
            ..context
        };
        let pending = PreparedPush::new(&vault, &key, &next).unwrap();
        vault.add_synthetic().unwrap();
        assert!(matches!(
            pending.check_snapshot(&vault, &key),
            Err(Error::Stale)
        ));
    }

    #[test]
    fn prepared_push_authenticates_snapshot_and_checks_receipt() {
        let vault = Vault::demo(b"synthetic-test-master").unwrap();
        let context = sync_envelope::OperationContext {
            vault_id: [1; 16],
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let key = [7; 32];
        let pending = PreparedPush::new(&vault, &key, &context).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pending.json");
        pending.save_new(&path).unwrap();
        assert!(pending.save_new(&path).is_err());
        let resumed = PreparedPush::reopen(&path, &key, &context).unwrap();
        assert_eq!(resumed.body, pending.body);
        assert!(matches!(
            PreparedPush::reopen(&path, &[9; 32], &context),
            Err(Error::Authentication)
        ));
        let body: serde_json::Value = serde_json::from_slice(&pending.body).unwrap();
        assert_eq!(body["baseRevision"], 0);
        assert_eq!(body["operationId"], pending.operation_id);
        let ciphertext = data_encoding::BASE64
            .decode(body["envelope"].as_str().unwrap().as_bytes())
            .unwrap();
        let plaintext = sync_envelope::open(&key, &context, &ciphertext).unwrap();
        let snapshot: serde_json::Value = serde_json::from_slice(&plaintext).unwrap();
        assert_eq!(snapshot["revision"], 0);
        assert_eq!(snapshot["entries"].as_array().unwrap().len(), 1);
        for revision in [1, 2] {
            let receipt = serde_json::to_vec(&serde_json::json!({
                "operationId": pending.operation_id, "revision": revision
            }))
            .unwrap();
            assert_eq!(
                pending.verify_receipt(&receipt).ok(),
                (revision == 1).then_some(1)
            );
        }
        assert!(pending
            .verify_receipt(
                br#"{"operationId":"04040404-0404-0404-0404-040404040404","revision":1}"#
            )
            .is_err());
    }
}
