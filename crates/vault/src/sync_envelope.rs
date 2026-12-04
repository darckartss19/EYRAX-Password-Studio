//! Authenticated wire envelope for opaque sync operations.

use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305,
};
use serde::Deserialize;
use zeroize::Zeroizing;

use crate::{envelope, Error, Result};

const VERSION: u8 = 1;
const NONCE_SIZE: usize = 24;
const TAG_SIZE: usize = 16;
const OVERHEAD: usize = 1 + NONCE_SIZE + TAG_SIZE;
const MAX_REVISION: u64 = 9_007_199_254_740_991;
const MAX_ENCODED_ENVELOPE: usize = 1_398_104;

pub(crate) fn response_limit(limit: usize) -> Result<usize> {
    if !(1..=100).contains(&limit) {
        return Err(Error::Format);
    }
    Ok(limit * (MAX_ENCODED_ENVELOPE + 512) + 512)
}

/// UUIDs use RFC byte order, including when supplied from .NET.
#[derive(Clone, Copy)]
pub struct OperationContext {
    pub vault_id: [u8; 16],
    pub device_id: [u8; 16],
    pub operation_id: [u8; 16],
    pub base_revision: u64,
}

pub struct DownloadedOperation<'a> {
    pub context: OperationContext,
    pub revision: u64,
    pub envelope: &'a [u8],
}

pub struct VerifiedPage {
    pub last_revision: u64,
    pub payloads: Vec<Zeroizing<Vec<u8>>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApiPage {
    operations: Vec<ApiOperation>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApiOperation {
    device_id: String,
    revision: u64,
    push: ApiPush,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApiPush {
    operation_id: String,
    base_revision: u64,
    envelope: String,
}

/// Decodes a bounded API response and validates its continuation cursor.
pub fn verify_api_page(
    key: &[u8; 32],
    vault_id: [u8; 16],
    after: u64,
    limit: usize,
    json: &[u8],
) -> Result<(VerifiedPage, Option<String>)> {
    if json.len() > response_limit(limit)? {
        return Err(Error::Format);
    }
    let page: ApiPage = serde_json::from_slice(json).map_err(|_| Error::Format)?;
    if page.operations.len() > limit {
        return Err(Error::Format);
    }
    if let Some(cursor) = &page.next_cursor {
        let revision = page.operations.last().ok_or(Error::Format)?.revision;
        let expected = format!("{}.{revision}", data_encoding::HEXLOWER.encode(&vault_id));
        if *cursor != expected || page.operations.len() != limit {
            return Err(Error::Format);
        }
    }
    let mut decoded = Vec::with_capacity(page.operations.len());
    for operation in &page.operations {
        let encoded = operation.push.envelope.as_bytes();
        if encoded.len() > MAX_ENCODED_ENVELOPE {
            return Err(Error::Format);
        }
        decoded.push(
            data_encoding::BASE64
                .decode(encoded)
                .map_err(|_| Error::Format)?,
        );
    }
    let operations = page
        .operations
        .iter()
        .zip(&decoded)
        .map(|(operation, envelope)| {
            Ok(DownloadedOperation {
                context: OperationContext {
                    vault_id,
                    device_id: parse_uuid(&operation.device_id)?,
                    operation_id: parse_uuid(&operation.push.operation_id)?,
                    base_revision: operation.push.base_revision,
                },
                revision: operation.revision,
                envelope,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((
        verify_page(key, vault_id, after, &operations)?,
        page.next_cursor,
    ))
}

fn parse_uuid(value: &str) -> Result<[u8; 16]> {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return Err(Error::Format);
    }
    let mut hex = [0; 32];
    let mut next = 0;
    for (index, byte) in bytes.iter().copied().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return Err(Error::Format);
            }
        } else {
            hex[next] = byte.to_ascii_lowercase();
            next += 1;
        }
    }
    data_encoding::HEXLOWER
        .decode(&hex)
        .map_err(|_| Error::Format)?
        .try_into()
        .map_err(|_| Error::Format)
}

/// Verifies the entire page before exposing any plaintext to the caller.
pub fn verify_page(
    key: &[u8; 32],
    vault_id: [u8; 16],
    after: u64,
    operations: &[DownloadedOperation<'_>],
) -> Result<VerifiedPage> {
    if after > MAX_REVISION || operations.len() > 100 {
        return Err(Error::Format);
    }
    let mut last_revision = after;
    let mut payloads = Vec::with_capacity(operations.len());
    for operation in operations {
        if operation.context.vault_id != vault_id
            || operation.context.base_revision != last_revision
            || operation.revision != last_revision + 1
            || operation.revision > MAX_REVISION
        {
            return Err(Error::Format);
        }
        payloads.push(open(key, &operation.context, operation.envelope)?);
        last_revision = operation.revision;
    }
    Ok(VerifiedPage {
        last_revision,
        payloads,
    })
}

impl OperationContext {
    fn associated_data(&self) -> Result<[u8; 67]> {
        if self.base_revision > MAX_REVISION {
            return Err(Error::Format);
        }
        let mut data = [0; 67];
        data[..11].copy_from_slice(b"EYRAX-SYNC\x01");
        data[11..27].copy_from_slice(&self.vault_id);
        data[27..43].copy_from_slice(&self.device_id);
        data[43..59].copy_from_slice(&self.operation_id);
        data[59..].copy_from_slice(&self.base_revision.to_be_bytes());
        Ok(data)
    }
}

/// Generate once per vault and provision only to authorized devices.
pub fn generate_key() -> Result<Zeroizing<[u8; 32]>> {
    Ok(Zeroizing::new(envelope::random()?))
}

/// Persist and reuse the resulting bytes when retrying the same operation.
pub fn seal(key: &[u8; 32], context: &OperationContext, plaintext: &[u8]) -> Result<Vec<u8>> {
    if plaintext.is_empty() || plaintext.len() > envelope::MAX_FILE - OVERHEAD {
        return Err(Error::Format);
    }
    let aad = context.associated_data()?;
    let nonce = envelope::random::<NONCE_SIZE>()?;
    let ciphertext = XChaCha20Poly1305::new(key.into())
        .encrypt(
            (&nonce).into(),
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto)?;
    let mut bytes = Vec::with_capacity(1 + nonce.len() + ciphertext.len());
    bytes.push(VERSION);
    bytes.extend_from_slice(&nonce);
    bytes.extend_from_slice(&ciphertext);
    Ok(bytes)
}

pub fn open(
    key: &[u8; 32],
    context: &OperationContext,
    bytes: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    if !(OVERHEAD + 1..=envelope::MAX_FILE).contains(&bytes.len()) || bytes[0] != VERSION {
        return Err(Error::Format);
    }
    let aad = context.associated_data()?;
    XChaCha20Poly1305::new(key.into())
        .decrypt(
            bytes[1..1 + NONCE_SIZE].into(),
            Payload {
                msg: &bytes[1 + NONCE_SIZE..],
                aad: &aad,
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| Error::Authentication)
}
