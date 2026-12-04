//! Read-only snapshots containing a single explicitly selected credential.

use crate::{envelope, write_new_file, Error, Result, Vault};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

const PURPOSE: &[u8] = b"EYRAX-SHARE1\0";

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct SharedEntry {
    pub title: String,
    pub username: String,
    pub url: String,
    pub password: String,
}

impl Vault {
    pub fn share_entry(&self, id: u64, path: &Path) -> Result<Zeroizing<[u8; 32]>> {
        let (code, bytes) = self.seal_shared_entry(id)?;
        write_new_file(path, &bytes)?;
        Ok(code)
    }

    pub fn seal_shared_entry(&self, id: u64) -> Result<(Zeroizing<[u8; 32]>, Vec<u8>)> {
        let (_, entry) = self
            .entries()
            .find(|(entry_id, _)| *entry_id == id)
            .ok_or(Error::MissingEntry)?;
        let snapshot = SharedEntry {
            title: entry.title.clone(),
            username: entry.username.clone(),
            url: entry.url.clone(),
            password: entry.password.clone(),
        };
        let mut payload = Zeroizing::new(PURPOSE.to_vec());
        serde_json::to_writer(&mut *payload, &snapshot).map_err(|_| Error::Format)?;
        let code = Zeroizing::new(envelope::random::<32>()?);
        let (header, data_key) = envelope::Header::new(code.as_ref())?;
        Ok((code, header.seal(&data_key, &payload)?))
    }
}

pub fn read(path: &Path, code: &[u8; 32]) -> Result<SharedEntry> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take((envelope::MAX_FILE + 1) as u64)
        .read_to_end(&mut bytes)?;
    open(&bytes, code)
}

/// Reads once and authenticates the exact encrypted bytes intended for upload.
pub fn authenticated_envelope(path: &Path, code: &[u8; 32]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take((envelope::MAX_FILE + 1) as u64)
        .read_to_end(&mut bytes)?;
    let _entry = open(&bytes, code)?;
    Ok(bytes)
}

pub(crate) fn open(bytes: &[u8], code: &[u8; 32]) -> Result<SharedEntry> {
    let (_, _, plaintext) = envelope::open(bytes, code)?;
    let body = plaintext.strip_prefix(PURPOSE).ok_or(Error::Format)?;
    serde_json::from_slice(body).map_err(|_| Error::Format)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_excludes_password_history() {
        let mut vault = Vault::demo(b"synthetic vault master").unwrap();
        let proposal = vault
            .propose_replacement(0, Zeroizing::new("ficticia-vigente".into()))
            .unwrap();
        vault.confirm(proposal).unwrap();
        let (code, bytes) = vault.seal_shared_entry(0).unwrap();
        let (_, _, plaintext) = envelope::open(&bytes, code.as_ref()).unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(plaintext.strip_prefix(PURPOSE).unwrap()).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 4);
        assert_eq!(value["password"], "ficticia-vigente");
        assert!(!plaintext
            .windows(b"EYRAX-SINTETICA-INICIAL".len())
            .any(|part| part == b"EYRAX-SINTETICA-INICIAL"));
    }

    #[test]
    fn selected_credential_is_isolated_from_the_vault() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("entry.eyrax-share");
        let mut vault = Vault::demo(b"synthetic vault master").unwrap();
        let other = vault.add_synthetic().unwrap();
        let revision = vault.revision();
        let code = vault.share_entry(0, &path).unwrap();
        let snapshot = read(&path, &code).unwrap();
        assert_eq!(
            authenticated_envelope(&path, &code).unwrap(),
            std::fs::read(&path).unwrap()
        );
        assert!(authenticated_envelope(&path, &[0; 32]).is_err());
        assert_eq!(snapshot.username, "demo@example.invalid");
        assert_eq!(snapshot.password, "EYRAX-SINTETICA-INICIAL");
        assert!(Vault::open(&path, code.as_ref()).is_err());
        assert!(vault.share_entry(other, &path).is_err());
        assert!(read(&path, &[0; 32]).is_err());
        assert_eq!(vault.revision(), revision);
        let mut bytes = std::fs::read(&path).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        std::fs::write(&path, bytes).unwrap();
        assert!(read(&path, &code).is_err());
        assert!(authenticated_envelope(&path, &code).is_err());
    }
}
