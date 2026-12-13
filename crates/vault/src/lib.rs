#![forbid(unsafe_code)]

pub mod browser_fill;
mod envelope;
pub mod import;
mod protected_session;
pub mod resolution;
pub mod share;
#[cfg(test)]
mod storage_tests;
pub mod sync_envelope;
pub mod sync_http;
pub mod sync_transfer;
pub mod totp;

use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufRead, Read, Seek, Write},
    path::Path,
};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("La autorización de autocompletado no es válida, venció o cambió su contexto.")]
    BrowserAuthorization,
    #[error("la resolución requiere una elección válida por cada ID")]
    ResolutionChoices,
    #[error("confirma la revisión y las contraseñas elegidas de la copia")]
    ResolutionApproval,
    #[error(
        "la copia debe coincidir con un checkpoint remoto igual o posterior, sin cambios locales"
    )]
    ResolutionRemote,
    #[error("formato de bóveda inválido o incompatible")]
    Format,
    #[error("no se pudo autenticar la bóveda")]
    Authentication,
    #[error("no se pudo realizar la operación criptográfica")]
    Crypto,
    #[error("contraseña maestra fuera de los límites del prototipo")]
    Master,
    #[error("la propuesta no corresponde a esta revisión de la bóveda")]
    Stale,
    #[error("las tres referencias deben contener texto y medir hasta 128 bytes")]
    References,
    #[error("la longitud de la propuesta debe estar entre 20 y 64 caracteres")]
    PasswordLength,
    #[error("no existe la entrada seleccionada")]
    MissingEntry,
    #[error("se alcanzó el límite de 128 entradas")]
    EntryLimit,
    #[error("cada nivel de la ruta requiere entre 1 y 128 bytes")]
    InvalidLocation,
    #[error("la entrada no tiene TOTP configurado")]
    MissingTotp,
    #[error(transparent)]
    InvalidTotp(#[from] totp::InvalidSeed),
    #[error(transparent)]
    InvalidTotpBase32(#[from] totp::InvalidBase32),
    #[error("error de almacenamiento: {0}")]
    Storage(#[from] std::io::Error),
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub category: String,
    pub group: String,
    pub subgroup: String,
    pub title: String,
    pub username: String,
    pub url: String,
    password: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    history: Vec<PasswordVersion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    generator_policy: Option<GeneratorPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    totp: Option<totp::Settings>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
struct PasswordVersion {
    replaced_at_revision: u64,
    password: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Zeroize)]
#[serde(deny_unknown_fields)]
pub struct GeneratorPolicy {
    pub length: usize,
    pub symbols: bool,
}

impl Default for GeneratorPolicy {
    fn default() -> Self {
        Self {
            length: 28,
            symbols: true,
        }
    }
}

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
struct LegacyPayload {
    revision: u64,
    entry: Entry,
}

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
struct Record {
    id: u64,
    entry: Entry,
}

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
struct Payload {
    revision: u64,
    entries: Vec<Record>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    trash: Vec<Record>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sync_checkpoint: Option<SyncCheckpoint>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Zeroize)]
#[serde(deny_unknown_fields)]
pub struct SyncCheckpoint {
    pub vault_id: [u8; 16],
    pub local_revision: u64,
    pub remote_revision: u64,
}

const MAX_ENTRIES: usize = 128;

impl Payload {
    fn validate(&self) -> Result<()> {
        for record in self.entries.iter().chain(&self.trash) {
            if record
                .entry
                .generator_policy
                .is_some_and(|policy| !(20..=64).contains(&policy.length))
            {
                return Err(Error::Format);
            }
            let history = &record.entry.history;
            if history.len() > 20
                || history
                    .windows(2)
                    .any(|pair| pair[0].replaced_at_revision >= pair[1].replaced_at_revision)
                || history.iter().any(|version| {
                    version.replaced_at_revision == 0
                        || version.replaced_at_revision > self.revision
                        || version.password.is_empty()
                        || version.password.len() > 1024
                        || version.password.chars().any(char::is_control)
                })
            {
                return Err(Error::Format);
            }
        }
        if self.entries.len() + self.trash.len() > MAX_ENTRIES
            || self.entries.windows(2).any(|pair| pair[0].id >= pair[1].id)
            || self.trash.windows(2).any(|pair| pair[0].id >= pair[1].id)
            || self.trash.iter().any(|record| {
                record.id > self.revision
                    || self
                        .entries
                        .binary_search_by_key(&record.id, |item| item.id)
                        .is_ok()
            })
            || self
                .entries
                .last()
                .is_some_and(|record| record.id > self.revision)
        {
            return Err(Error::Format);
        }
        Ok(())
    }
}

pub struct Vault {
    session_id: [u8; 16],
    header: envelope::Header,
    key: Zeroizing<[u8; 32]>,
    payload: Payload,
}

#[must_use]
pub struct Proposal {
    session_id: [u8; 16],
    revision: u64,
    entry_id: u64,
    password: Zeroizing<String>,
    generator_policy: Option<GeneratorPolicy>,
}

pub struct AuditFinding {
    pub entry_id: u64,
    pub short: bool,
    pub reused: bool,
}

impl Proposal {
    pub fn entry_id(&self) -> u64 {
        self.entry_id
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn password(&self) -> &str {
        &self.password
    }
}

impl Vault {
    /// Creates an empty encrypted vault with the supplied master passphrase.
    pub fn empty(master: &[u8]) -> Result<Self> {
        Self::with_entries(master, Vec::new())
    }

    /// Creates a single synthetic entry. This prototype provides no import path.
    pub fn demo(master: &[u8]) -> Result<Self> {
        Self::with_entries(
            master,
            vec![Record {
                id: 0,
                entry: Entry {
                    category: "Personal".into(),
                    group: "Demostración".into(),
                    subgroup: "Pruebas".into(),
                    title: "Cuenta sintética EYRAX".into(),
                    username: "demo@example.invalid".into(),
                    url: "https://example.invalid".into(),
                    password: "EYRAX-SINTETICA-INICIAL".into(),
                    history: Vec::new(),
                    generator_policy: None,
                    totp: None,
                },
            }],
        )
    }

    fn with_entries(master: &[u8], entries: Vec<Record>) -> Result<Self> {
        let (header, key) = envelope::Header::new(master)?;
        Ok(Self {
            session_id: envelope::random()?,
            header,
            key,
            payload: Payload {
                revision: 0,
                sync_checkpoint: None,
                entries,
                trash: Vec::new(),
            },
        })
    }

    pub fn open(path: &Path, master: &[u8]) -> Result<Self> {
        let mut bytes = Vec::new();
        File::open(path)?
            .take((envelope::MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)?;
        Self::open_snapshot(&bytes, master)
    }

    /// Authenticates a bounded encrypted snapshot without a filesystem round trip.
    pub fn open_snapshot(bytes: &[u8], master: &[u8]) -> Result<Self> {
        let (header, key, plaintext) = envelope::open(bytes, master)?;
        let payload: Payload = match serde_json::from_slice(&plaintext) {
            Ok(payload) => payload,
            Err(_) => {
                let mut old: LegacyPayload =
                    serde_json::from_slice(&plaintext).map_err(|_| Error::Format)?;
                let entry = std::mem::take(&mut old.entry);
                Payload {
                    revision: old.revision,
                    entries: vec![Record { id: 0, entry }],
                    trash: Vec::new(),
                    sync_checkpoint: None,
                }
            }
        };
        payload.validate()?;
        Ok(Self {
            session_id: envelope::random()?,
            header,
            key,
            payload,
        })
    }

    /// Publishes an encrypted snapshot at a new path, with no replacement.
    pub fn save_new(&self, path: &Path) -> Result<()> {
        self.write_snapshot(path, &self.header, &self.key)
    }

    /// Seals current data with the existing master-wrapped key and a fresh nonce.
    pub fn encrypted_snapshot(&self) -> Result<Vec<u8>> {
        let plaintext =
            Zeroizing::new(serde_json::to_vec(&self.payload).map_err(|_| Error::Format)?);
        self.header.seal(&self.key, &plaintext)
    }

    /// Encrypts a new snapshot with independent key material and a recovery passphrase.
    /// Returns only authenticated ciphertext, for platform document providers.
    pub fn recovery_snapshot(&self, recovery: &[u8]) -> Result<Vec<u8>> {
        let (header, key) = envelope::Header::new(recovery)?;
        let plaintext =
            Zeroizing::new(serde_json::to_vec(&self.payload).map_err(|_| Error::Format)?);
        let bytes = header.seal(&key, &plaintext)?;
        let (_, _, decoded) = envelope::open(&bytes, recovery)?;
        if *decoded != *plaintext {
            return Err(Error::Authentication);
        }
        Ok(bytes)
    }

    /// Publishes a verified recovery snapshot at a new filesystem destination.
    pub fn save_recovery_copy(&self, path: &Path, recovery: &[u8]) -> Result<()> {
        let (header, key) = envelope::Header::new(recovery)?;
        let plaintext =
            Zeroizing::new(serde_json::to_vec(&self.payload).map_err(|_| Error::Format)?);
        let bytes = header.seal(&key, &plaintext)?;
        write_verified_file(path, &bytes, |file| {
            let mut written = Vec::new();
            file.rewind()?;
            file.take((envelope::MAX_FILE + 1) as u64)
                .read_to_end(&mut written)?;
            let (_, _, decoded) = envelope::open(&written, recovery)?;
            if *decoded != *plaintext {
                return Err(Error::Authentication);
            }
            Ok(())
        })
    }

    fn write_snapshot(&self, path: &Path, header: &envelope::Header, key: &[u8; 32]) -> Result<()> {
        Self::write_payload(path, header, key, &self.payload)
    }

    fn write_payload(
        path: &Path,
        header: &envelope::Header,
        key: &[u8; 32],
        payload: &Payload,
    ) -> Result<()> {
        let plaintext = Zeroizing::new(serde_json::to_vec(payload).map_err(|_| Error::Format)?);
        let bytes = header.seal(key, &plaintext)?;
        write_new_file(path, &bytes)
    }

    pub fn revision(&self) -> u64 {
        self.payload.revision
    }
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<()> {
    write_verified_file(path, bytes, |_| Ok(()))
}

#[cfg(test)]
#[test]
fn failed_verification_does_not_publish_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("snapshot.eyrax");
    let result = write_verified_file(&destination, b"example", |_| Err(Error::Authentication));
    assert!(matches!(result, Err(Error::Authentication)));
    assert!(!destination.exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

fn write_verified_file(
    path: &Path,
    bytes: &[u8],
    verify: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    verify(temp.as_file_mut())?;
    temp.as_file_mut().rewind()?;
    let mut written = Vec::new();
    temp.as_file_mut()
        .take((bytes.len() as u64).saturating_add(1))
        .read_to_end(&mut written)?;
    if written.as_slice() != bytes {
        return Err(Error::Storage(std::io::ErrorKind::InvalidData.into()));
    }
    temp.persist_noclobber(path)
        .map_err(|failure| failure.error)?;
    Ok(())
}

impl Vault {
    pub fn seal_sync_snapshot(
        &self,
        sync_key: &[u8; 32],
        context: &sync_envelope::OperationContext,
    ) -> Result<Vec<u8>> {
        sync_envelope::seal(sync_key, context, &self.sync_snapshot_bytes()?)
    }

    fn sync_snapshot_bytes(&self) -> Result<Zeroizing<Vec<u8>>> {
        #[derive(Serialize)]
        struct Snapshot<'a> {
            revision: u64,
            entries: &'a [Record],
            #[serde(skip_serializing_if = "<[Record]>::is_empty")]
            trash: &'a [Record],
        }
        let snapshot = Snapshot {
            revision: self.revision(),
            entries: &self.payload.entries,
            trash: &self.payload.trash,
        };
        serde_json::to_vec(&snapshot)
            .map(Zeroizing::new)
            .map_err(|_| Error::Format)
    }

    fn check_push_base(&self, context: &sync_envelope::OperationContext) -> Result<()> {
        match self.sync_checkpoint() {
            Some(saved)
                if saved.vault_id == context.vault_id
                    && saved.remote_revision == context.base_revision =>
            {
                Ok(())
            }
            None if context.base_revision == 0 => Ok(()),
            _ => Err(Error::Stale),
        }
    }

    fn record_sync_push(
        &mut self,
        context: &sync_envelope::OperationContext,
        revision: u64,
        destination: &Path,
    ) -> Result<()> {
        self.check_push_base(context)?;
        let previous = self.payload.sync_checkpoint.replace(SyncCheckpoint {
            vault_id: context.vault_id,
            local_revision: self.revision(),
            remote_revision: revision,
        });
        if let Err(error) = self.save_new(destination) {
            self.payload.sync_checkpoint = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn sync_checkpoint(&self) -> Option<SyncCheckpoint> {
        self.payload.sync_checkpoint
    }

    /// The caller supplies the last synchronized local revision and remote cursor.
    /// Publishes to a new path before replacing the open snapshot in memory.
    pub fn apply_sync_page(
        &mut self,
        sync_key: &[u8; 32],
        vault_id: [u8; 16],
        checkpoint: (u64, u64),
        operations: &[sync_envelope::DownloadedOperation<'_>],
        destination: &Path,
    ) -> Result<u64> {
        self.check_sync_checkpoint(vault_id, checkpoint)?;
        let page = sync_envelope::verify_page(sync_key, vault_id, checkpoint.1, operations)?;
        self.publish_sync_page(vault_id, page, destination)
    }

    /// Validates and applies the JSON response of the replica API.
    pub fn apply_sync_response(
        &mut self,
        sync_key: &[u8; 32],
        vault_id: [u8; 16],
        checkpoint: (u64, u64),
        limit: usize,
        json: &[u8],
        destination: &Path,
    ) -> Result<(u64, Option<String>)> {
        self.check_sync_checkpoint(vault_id, checkpoint)?;
        let (page, cursor) =
            sync_envelope::verify_api_page(sync_key, vault_id, checkpoint.1, limit, json)?;
        let revision = self.publish_sync_page(vault_id, page, destination)?;
        Ok((revision, cursor))
    }

    fn check_sync_checkpoint(&self, vault_id: [u8; 16], checkpoint: (u64, u64)) -> Result<()> {
        let (local_revision, remote_revision) = checkpoint;
        if self.sync_checkpoint().is_some_and(|saved| {
            saved.vault_id != vault_id
                || saved.local_revision != local_revision
                || saved.remote_revision != remote_revision
        }) {
            return Err(Error::Stale);
        }
        if self.revision() != local_revision {
            return Err(Error::Stale);
        }
        Ok(())
    }

    fn publish_sync_page(
        &mut self,
        vault_id: [u8; 16],
        page: sync_envelope::VerifiedPage,
        destination: &Path,
    ) -> Result<u64> {
        if let Some(payload) = Self::sync_payload(vault_id, &page)? {
            let session_id = envelope::random()?;
            Self::write_payload(destination, &self.header, &self.key, &payload)?;
            self.payload = payload;
            self.session_id = session_id;
        }
        Ok(page.last_revision)
    }

    fn sync_payload(
        vault_id: [u8; 16],
        page: &sync_envelope::VerifiedPage,
    ) -> Result<Option<Payload>> {
        let mut latest = None;
        for bytes in &page.payloads {
            let payload: Payload = serde_json::from_slice(bytes).map_err(|_| Error::Format)?;
            payload.validate()?;
            if payload.sync_checkpoint.is_some() {
                return Err(Error::Format);
            }
            latest = Some(payload);
        }
        if let Some(payload) = &mut latest {
            payload.sync_checkpoint = Some(SyncCheckpoint {
                vault_id,
                local_revision: payload.revision,
                remote_revision: page.last_revision,
            });
        }
        Ok(latest)
    }

    pub fn set_totp(&mut self, id: u64, settings: totp::Settings) -> Result<()> {
        let index = self.entry_index(id)?;
        let revision = self.next_revision()?;
        self.payload.entries[index].entry.totp = Some(settings);
        self.payload.revision = revision;
        Ok(())
    }

    pub fn remove_totp(&mut self, id: u64) -> Result<()> {
        let index = self.entry_index(id)?;
        if self.payload.entries[index].entry.totp.is_none() {
            return Err(Error::MissingTotp);
        }
        let revision = self.next_revision()?;
        self.payload.entries[index].entry.totp = None;
        self.payload.revision = revision;
        Ok(())
    }

    pub fn totp_code(&self, id: u64, unix_seconds: u64) -> Result<totp::Code> {
        let index = self.entry_index(id)?;
        let settings = self.payload.entries[index]
            .entry
            .totp
            .as_ref()
            .ok_or(Error::MissingTotp)?;
        Ok(settings.code(unix_seconds)?)
    }

    pub fn current_password(&self) -> &str {
        self.entries()
            .next()
            .map_or("", |(_, entry)| entry.password())
    }

    pub fn entries(&self) -> impl Iterator<Item = (u64, &Entry)> {
        self.payload
            .entries
            .iter()
            .map(|record| (record.id, &record.entry))
    }

    /// Reports local checks without returning passwords or contacting a service.
    pub fn audit(&self) -> impl Iterator<Item = AuditFinding> + '_ {
        self.entries().filter_map(move |(entry_id, entry)| {
            let short = entry.password().chars().count() < 15;
            let reused = self.entries().any(|(other_id, other)| {
                other_id != entry_id && other.password() == entry.password()
            });
            (short || reused).then_some(AuditFinding {
                entry_id,
                short,
                reused,
            })
        })
    }

    pub fn add_synthetic(&mut self) -> Result<u64> {
        let id = self.next_revision()?;
        self.add_entry(Entry::synthetic(id))
    }

    /// Checks a local SHA-1:count corpus. Only matching entry IDs leave the engine.
    pub fn audit_exposure(&self, mut corpus: impl BufRead) -> Result<Vec<u64>> {
        use sha1::{Digest, Sha1};
        let mut pending = std::collections::HashMap::<[u8; 20], Vec<u64>>::new();
        for (id, entry) in self.entries() {
            pending
                .entry(Sha1::digest(entry.password.as_bytes()).into())
                .or_default()
                .push(id);
        }
        let mut found = Vec::new();
        let mut line = Vec::with_capacity(64);
        loop {
            line.clear();
            if (&mut corpus).take(64).read_until(b'\n', &mut line)? == 0 {
                break;
            }
            if line.len() == 64 {
                return Err(Error::Format);
            }
            let row = line.strip_suffix(b"\n").unwrap_or(&line);
            let row = row.strip_suffix(b"\r").unwrap_or(row);
            if row.len() < 42 || row[40] != b':' {
                return Err(Error::Format);
            }
            let mut digest = [0; 20];
            let mut hex = [0; 40];
            hex.copy_from_slice(&row[..40]);
            hex.make_ascii_uppercase();
            data_encoding::HEXUPPER
                .decode_mut(&hex, &mut digest)
                .map_err(|_| Error::Format)?;
            let count = std::str::from_utf8(&row[41..])
                .map_err(|_| Error::Format)?
                .parse::<u64>()
                .map_err(|_| Error::Format)?;
            if count > 0 {
                if let Some(ids) = pending.remove(&digest) {
                    found.extend(ids);
                }
            }
        }
        found.sort_unstable();
        Ok(found)
    }

    pub fn add_login(
        &mut self,
        title: &str,
        username: &str,
        url: &str,
        password: &str,
    ) -> Result<u64> {
        Self::validate_login_details([title, username, url])?;
        if password.is_empty() || password.len() > 1024 || password.chars().any(char::is_control) {
            return Err(Error::Format);
        }
        self.add_entry(Entry {
            category: "Personal".into(),
            group: "Cuentas".into(),
            subgroup: "General".into(),
            title: title.into(),
            username: username.into(),
            url: url.into(),
            password: password.into(),
            history: Vec::new(),
            generator_policy: None,
            totp: None,
        })
    }

    fn validate_login_details(details: [&str; 3]) -> Result<()> {
        if details[0].trim().is_empty()
            || details
                .iter()
                .any(|field| field.len() > 1024 || field.chars().any(char::is_control))
        {
            return Err(Error::Format);
        }
        Ok(())
    }

    pub fn edit_login_details(&mut self, id: u64, details: [&str; 3]) -> Result<()> {
        Self::validate_login_details(details)?;
        let index = self.entry_index(id)?;
        let revision = self.next_revision()?;
        let entry = &mut self.payload.entries[index].entry;
        let [title, username, url] = details;
        entry.title = title.into();
        entry.username = username.into();
        entry.url = url.into();
        self.payload.revision = revision;
        Ok(())
    }

    fn add_entry(&mut self, entry: Entry) -> Result<u64> {
        if self.payload.entries.len() + self.payload.trash.len() >= MAX_ENTRIES {
            return Err(Error::EntryLimit);
        }
        let id = self.next_revision()?;
        self.payload.entries.push(Record { id, entry });
        self.payload.revision = id;
        Ok(id)
    }

    pub fn move_entry(&mut self, id: u64, location: [&str; 3]) -> Result<()> {
        let [category, group, subgroup] = location.map(str::trim);
        if [category, group, subgroup]
            .iter()
            .any(|part| part.is_empty() || part.len() > 128 || part.chars().any(char::is_control))
        {
            return Err(Error::InvalidLocation);
        }
        let index = self.entry_index(id)?;
        let revision = self.next_revision()?;
        let entry = &mut self.payload.entries[index].entry;
        entry.category = category.into();
        entry.group = group.into();
        entry.subgroup = subgroup.into();
        self.payload.revision = revision;
        Ok(())
    }

    pub fn remove_entry(&mut self, id: u64) -> Result<()> {
        let index = self.entry_index(id)?;
        let revision = self.next_revision()?;
        let record = self.payload.entries.remove(index);
        let position = self.payload.trash.partition_point(|item| item.id < id);
        self.payload.trash.insert(position, record);
        self.payload.revision = revision;
        Ok(())
    }

    pub fn trash(&self) -> impl Iterator<Item = (u64, &Entry)> {
        self.payload
            .trash
            .iter()
            .map(|record| (record.id, &record.entry))
    }

    pub fn restore_entry(&mut self, id: u64) -> Result<()> {
        let index = self
            .payload
            .trash
            .binary_search_by_key(&id, |record| record.id)
            .map_err(|_| Error::MissingEntry)?;
        let revision = self.next_revision()?;
        let record = self.payload.trash.remove(index);
        let position = self.payload.entries.partition_point(|item| item.id < id);
        self.payload.entries.insert(position, record);
        self.payload.revision = revision;
        Ok(())
    }

    /// Removes from this revision; older snapshots and backups may retain the entry.
    pub fn purge_entry(&mut self, id: u64) -> Result<()> {
        let index = self
            .payload
            .trash
            .binary_search_by_key(&id, |record| record.id)
            .map_err(|_| Error::MissingEntry)?;
        let revision = self.next_revision()?;
        self.payload.trash.remove(index);
        self.payload.revision = revision;
        Ok(())
    }

    fn entry_index(&self, id: u64) -> Result<usize> {
        self.payload
            .entries
            .binary_search_by_key(&id, |record| record.id)
            .map_err(|_| Error::MissingEntry)
    }

    fn next_revision(&self) -> Result<u64> {
        self.revision().checked_add(1).ok_or(Error::Stale)
    }

    pub fn propose(&self, references: [&str; 3]) -> Result<Proposal> {
        let (id, _) = self.entries().next().ok_or(Error::MissingEntry)?;
        self.propose_for(id, references)
    }

    /// Uses the first ASCII alphanumeric of each reference as a mnemonic prefix.
    /// Only the 24 random symbols contribute to the entropy estimate.
    pub fn propose_for(&self, entry_id: u64, references: [&str; 3]) -> Result<Proposal> {
        let policy = self.generator_policy(entry_id)?;
        self.propose_with_policy(entry_id, references, policy.length, policy.symbols)
    }

    pub fn generator_policy(&self, entry_id: u64) -> Result<GeneratorPolicy> {
        let index = self.entry_index(entry_id)?;
        Ok(self.payload.entries[index]
            .entry
            .generator_policy
            .unwrap_or_default())
    }

    /// Generates a proposal with a length and symbol setting for the selected site.
    pub fn propose_with_policy(
        &self,
        entry_id: u64,
        references: [&str; 3],
        length: usize,
        symbols: bool,
    ) -> Result<Proposal> {
        self.entry_index(entry_id)?;
        if !(20..=64).contains(&length) {
            return Err(Error::PasswordLength);
        }
        let alphabet: &[u8] = if symbols {
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
        } else {
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
        };
        let mut password = Zeroizing::new(String::with_capacity(length));
        for reference in references {
            if reference.len() > 128 {
                return Err(Error::References);
            }
            let initial = reference
                .bytes()
                .find(u8::is_ascii_alphanumeric)
                .ok_or(Error::References)?;
            password.push(char::from(initial));
        }
        if symbols {
            password.push('-');
        }
        let ceiling = 256 - 256 % alphabet.len();
        while password.len() < length {
            let random = Zeroizing::new(envelope::random::<64>()?);
            for byte in random
                .iter()
                .copied()
                .map(usize::from)
                .filter(|byte| *byte < ceiling)
            {
                password.push(char::from(alphabet[byte % alphabet.len()]));
                if password.len() == length {
                    break;
                }
            }
        }
        Ok(Proposal {
            session_id: self.session_id,
            revision: self.revision(),
            entry_id,
            password,
            generator_policy: Some(GeneratorPolicy { length, symbols }),
        })
    }

    /// Call only after the owner explicitly confirms the external change.
    pub fn propose_replacement(
        &self,
        entry_id: u64,
        password: Zeroizing<String>,
    ) -> Result<Proposal> {
        self.entry_index(entry_id)?;
        if password.is_empty() || password.len() > 1024 || password.chars().any(char::is_control) {
            return Err(Error::Format);
        }
        Ok(Proposal {
            session_id: self.session_id,
            revision: self.revision(),
            entry_id,
            password,
            generator_policy: None,
        })
    }

    /// Call only after the owner explicitly confirms the external change.
    pub fn confirm(&mut self, mut proposal: Proposal) -> Result<()> {
        if proposal.session_id != self.session_id || proposal.revision != self.revision() {
            return Err(Error::Stale);
        }
        let index = self.entry_index(proposal.entry_id)?;
        let previous_revision = self.payload.revision;
        let previous_policy = self.payload.entries[index].entry.generator_policy;
        self.payload.revision = self.next_revision()?;
        if let Some(policy) = proposal.generator_policy {
            self.payload.entries[index].entry.generator_policy = Some(policy);
        }
        std::mem::swap(
            &mut self.payload.entries[index].entry.password,
            &mut proposal.password,
        );
        let history = &mut self.payload.entries[index].entry.history;
        let evicted = if history.len() == 20 {
            Some(history.remove(0))
        } else {
            None
        };
        history.push(PasswordVersion {
            replaced_at_revision: self.payload.revision,
            password: std::mem::take(&mut *proposal.password),
        });
        let fits = serde_json::to_vec(&self.payload)
            .map(Zeroizing::new)
            .is_ok_and(|bytes| bytes.len() <= envelope::MAX_PLAINTEXT);
        if !fits {
            let entry = &mut self.payload.entries[index].entry;
            let mut previous = entry.history.pop().ok_or(Error::Format)?;
            std::mem::swap(&mut entry.password, &mut previous.password);
            if let Some(evicted) = evicted {
                entry.history.insert(0, evicted);
            }
            self.payload.revision = previous_revision;
            self.payload.entries[index].entry.generator_policy = previous_policy;
            return Err(Error::Format);
        }
        Ok(())
    }

    pub fn password_history(&self, id: u64) -> Result<impl Iterator<Item = (u64, &str)>> {
        let index = self.entry_index(id)?;
        Ok(self.payload.entries[index]
            .entry
            .history
            .iter()
            .map(|version| (version.replaced_at_revision, version.password.as_str())))
    }

    pub fn propose_history(&self, id: u64, replaced_at_revision: u64) -> Result<Proposal> {
        let password = self
            .password_history(id)?
            .find(|(revision, _)| *revision == replaced_at_revision)
            .ok_or(Error::Format)?
            .1;
        self.propose_replacement(id, Zeroizing::new(password.to_owned()))
    }
}

impl Entry {
    pub fn has_totp(&self) -> bool {
        self.totp.is_some()
    }

    fn synthetic(id: u64) -> Self {
        Self {
            category: "Personal".into(),
            group: "Demostración".into(),
            subgroup: "Pruebas".into(),
            title: format!("Cuenta sintética {id}"),
            username: format!("demo-{id}@example.invalid"),
            url: "https://example.invalid".into(),
            password: format!("EYRAX-SINTETICA-{id}"),
            history: Vec::new(),
            generator_policy: None,
            totp: None,
        }
    }

    pub fn password(&self) -> &str {
        &self.password
    }
}

#[cfg(test)]
mod audit_tests {
    use super::*;

    #[test]
    fn oversized_password_change_preserves_revision_password_and_history() {
        let mut vault = Vault::demo(b"synthetic-test-master").unwrap();
        let original = vault.current_password().to_owned();
        let size = serde_json::to_vec(&vault.payload).unwrap().len();
        let title_len = vault.payload.entries[0].entry.title.len();
        vault.payload.entries[0].entry.title =
            "x".repeat(envelope::MAX_PLAINTEXT - size + title_len - 32);
        let proposal = vault
            .propose_with_policy(0, ["Bosque", "Luna", "Rio"], 64, false)
            .unwrap();
        assert!(matches!(vault.confirm(proposal), Err(Error::Format)));
        assert_eq!(vault.revision(), 0);
        assert_eq!(vault.current_password(), original);
        assert_eq!(vault.password_history(0).unwrap().count(), 0);
        assert_eq!(vault.generator_policy(0).unwrap().length, 28);
        assert!(vault.generator_policy(0).unwrap().symbols);
        assert!(serde_json::to_vec(&vault.payload).unwrap().len() <= envelope::MAX_PLAINTEXT);
    }

    #[test]
    fn payload_rejects_trash_duplicate_ids_disorder_and_future_ids() {
        let record = |id| serde_json::json!({"id": id, "entry": Entry::synthetic(id)});
        for trash in [
            vec![record(1)],
            vec![record(2), record(2)],
            vec![record(3), record(2)],
            vec![record(5)],
        ] {
            let value = serde_json::json!({"revision":4,"entries":[record(1)],"trash":trash});
            let payload: Payload = serde_json::from_value(value).unwrap();
            assert!(matches!(payload.validate(), Err(Error::Format)));
        }
        let legacy: Payload =
            serde_json::from_value(serde_json::json!({"revision":1,"entries":[record(1)]}))
                .unwrap();
        legacy.validate().unwrap();
        assert!(legacy.trash.is_empty());
    }

    #[test]
    fn flags_short_and_duplicate_passwords_without_modifying_vault() {
        let mut vault = Vault::demo(b"synthetic-test-master").unwrap();
        let id = vault.add_synthetic().unwrap();
        vault.add_synthetic().unwrap();
        vault.payload.entries[0].entry.password = "ficticia".into();
        vault.payload.entries[1].entry.password = "ficticia".into();
        let findings: Vec<_> = vault.audit().collect();
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].entry_id, 0);
        assert_eq!(findings[1].entry_id, id);
        assert!(findings
            .iter()
            .all(|finding| finding.short && finding.reused));
        assert_eq!(vault.revision(), 2);
    }
}
