//! Offline transfer of a synchronization key to a selected device.

use crate::{envelope, write_new_file, Error, Result};
use std::{fs::File, io::Read, path::Path};
use zeroize::Zeroizing;

const PURPOSE: &[u8; 8] = b"EYRXKEY1";
const PAYLOAD_LEN: usize = 8 + 16 + 16 + 32;
const MAX_PACKAGE: usize = 256;

pub fn export(
    path: &Path,
    vault: [u8; 16],
    device: [u8; 16],
    key: &[u8; 32],
) -> Result<Zeroizing<[u8; 32]>> {
    if vault == [0; 16] || device == [0; 16] {
        return Err(Error::Format);
    }
    let code = Zeroizing::new(envelope::random::<32>()?);
    let (header, data_key) = envelope::Header::new(code.as_ref())?;
    let mut payload = Zeroizing::new([0; PAYLOAD_LEN]);
    payload[..8].copy_from_slice(PURPOSE);
    payload[8..24].copy_from_slice(&vault);
    payload[24..40].copy_from_slice(&device);
    payload[40..].copy_from_slice(key);
    write_new_file(path, &header.seal(&data_key, payload.as_ref())?)?;
    Ok(code)
}

pub fn import(
    path: &Path,
    vault: [u8; 16],
    device: [u8; 16],
    code: &[u8; 32],
) -> Result<Zeroizing<[u8; 32]>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take((MAX_PACKAGE + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_PACKAGE {
        return Err(Error::Format);
    }
    let (_, _, payload) = envelope::open(&bytes, code)?;
    if payload.len() != PAYLOAD_LEN
        || &payload[..8] != PURPOSE
        || payload[8..24] != vault
        || payload[24..40] != device
        || vault == [0; 16]
        || device == [0; 16]
    {
        return Err(Error::Format);
    }
    let mut key = Zeroizing::new([0; 32]);
    key.copy_from_slice(&payload[40..]);
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_checks_code_destination_integrity_and_no_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("transfer.eyrax-key");
        let vault = [1; 16];
        let device = [2; 16];
        let key = [3; 32];
        let code = export(&path, vault, device, &key).unwrap();
        assert!(export(&path, vault, device, &[4; 32]).is_err());
        assert_eq!(*import(&path, vault, device, &code).unwrap(), key);
        assert!(import(&path, vault, [4; 16], &code).is_err());
        assert!(import(&path, [4; 16], device, &code).is_err());
        assert!(import(&path, vault, device, &[0; 32]).is_err());

        let mut bytes = std::fs::read(&path).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        std::fs::write(&path, bytes).unwrap();
        assert!(import(&path, vault, device, &code).is_err());
    }
}
