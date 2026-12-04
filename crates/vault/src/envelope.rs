use crate::{Error, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305,
};
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"EYRAX01\0";
const PREFIX: usize = 8 + 16 + 16;
const HEADER: usize = PREFIX + 24 + 48;
const PAYLOAD_START: usize = HEADER + 24;
pub(crate) const MAX_FILE: usize = 1024 * 1024;
pub(crate) const MAX_PLAINTEXT: usize = MAX_FILE - PAYLOAD_START - 16;

#[derive(Clone)]
pub(crate) struct Header([u8; HEADER]);

type SecretKey = Zeroizing<[u8; 32]>;
type Plaintext = Zeroizing<Vec<u8>>;

pub(crate) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| Error::Crypto)?;
    Ok(bytes)
}

fn derive(master: &[u8], salt: &[u8]) -> Result<SecretKey> {
    if !(16..=1024).contains(&master.len()) {
        return Err(Error::Master);
    }
    let params = Params::new(65_536, 3, 4, Some(32)).map_err(|_| Error::Crypto)?;
    let mut key = Zeroizing::new([0; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(master, salt, key.as_mut())
        .map_err(|_| Error::Crypto)?;
    Ok(key)
}

impl Header {
    pub(crate) fn new(master: &[u8]) -> Result<(Self, SecretKey)> {
        let id = random::<16>()?;
        let salt = random::<16>()?;
        let nonce = random::<24>()?;
        let key = Zeroizing::new(random::<32>()?);
        let wrapping_key = derive(master, &salt)?;

        let mut header = [0; HEADER];
        header[..8].copy_from_slice(MAGIC);
        header[8..24].copy_from_slice(&id);
        header[24..PREFIX].copy_from_slice(&salt);
        header[PREFIX..PREFIX + 24].copy_from_slice(&nonce);

        let wrapped = XChaCha20Poly1305::new((&*wrapping_key).into())
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: key.as_ref(),
                    aad: &header[..PREFIX],
                },
            )
            .map_err(|_| Error::Crypto)?;
        header[PREFIX + 24..].copy_from_slice(&wrapped);
        Ok((Self(header), key))
    }

    pub(crate) fn seal(&self, key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>> {
        if plaintext.len() > MAX_PLAINTEXT {
            return Err(Error::Format);
        }
        let nonce = random::<24>()?;
        let ciphertext = XChaCha20Poly1305::new(key.into())
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: plaintext,
                    aad: &self.0,
                },
            )
            .map_err(|_| Error::Crypto)?;
        let mut bytes = Vec::with_capacity(PAYLOAD_START + ciphertext.len());
        bytes.extend_from_slice(&self.0);
        bytes.extend_from_slice(&nonce);
        bytes.extend_from_slice(&ciphertext);
        Ok(bytes)
    }
}

pub(crate) fn open(bytes: &[u8], master: &[u8]) -> Result<(Header, SecretKey, Plaintext)> {
    if !(PAYLOAD_START + 16..=MAX_FILE).contains(&bytes.len()) || &bytes[..8] != MAGIC {
        return Err(Error::Format);
    }
    let header = Header(bytes[..HEADER].try_into().map_err(|_| Error::Format)?);
    let wrapping_key = derive(master, &bytes[24..PREFIX])?;
    let wrapped_key = Zeroizing::new(
        XChaCha20Poly1305::new((&*wrapping_key).into())
            .decrypt(
                bytes[PREFIX..PREFIX + 24].into(),
                Payload {
                    msg: &bytes[PREFIX + 24..HEADER],
                    aad: &bytes[..PREFIX],
                },
            )
            .map_err(|_| Error::Authentication)?,
    );
    let mut key = Zeroizing::new([0; 32]);
    key.copy_from_slice(&wrapped_key);
    let plaintext = Zeroizing::new(
        XChaCha20Poly1305::new((&*key).into())
            .decrypt(
                bytes[HEADER..PAYLOAD_START].into(),
                Payload {
                    msg: &bytes[PAYLOAD_START..],
                    aad: &header.0,
                },
            )
            .map_err(|_| Error::Authentication)?,
    );
    Ok((header, key, plaintext))
}
