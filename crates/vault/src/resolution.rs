//! Explicit whole-entry resolution. Builds a new vault; never mutates either input.
use crate::{envelope, Entry, Error, Payload, Record, Result, Vault, MAX_ENTRIES};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use zeroize::{Zeroize, Zeroizing};

#[derive(Clone, Copy, Deserialize, Serialize, Zeroize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Local,
    Copy,
    Both,
    Omit,
}

#[derive(Clone, Copy, Deserialize, Serialize, Zeroize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: u64,
    pub side: Side,
    pub password_confirmed: bool,
}

pub struct Plan {
    id: [u8; 16],
    owner_session: [u8; 16],
    owner_revision: u64,
    owner_checkpoint: Option<([u8; 16], u64, u64)>,
    copy: Vault,
}

fn checkpoint(vault: &Vault) -> Option<([u8; 16], u64, u64)> {
    vault
        .sync_checkpoint()
        .map(|value| (value.vault_id, value.local_revision, value.remote_revision))
}

fn records(vault: &Vault) -> BTreeMap<u64, (bool, &Entry)> {
    vault
        .entries()
        .map(|(id, entry)| (id, (false, entry)))
        .chain(vault.trash().map(|(id, entry)| (id, (true, entry))))
        .collect()
}

impl Plan {
    pub fn new(owner: &Vault, copy: Vault) -> Result<Self> {
        let current = owner.sync_checkpoint().ok_or(Error::ResolutionRemote)?;
        let remote = copy.sync_checkpoint().ok_or(Error::ResolutionRemote)?;
        if current.vault_id != remote.vault_id
            || remote.remote_revision < current.remote_revision
            || remote.local_revision != copy.revision()
        {
            return Err(Error::ResolutionRemote);
        }
        Ok(Self {
            id: envelope::random()?,
            owner_session: owner.session_id,
            owner_revision: owner.revision(),
            owner_checkpoint: checkpoint(owner),
            copy,
        })
    }

    pub fn id(&self) -> [u8; 16] {
        self.id
    }

    pub fn build(&self, owner: &Vault, choices: &[Choice], confirmed: bool) -> Result<Vault> {
        if !confirmed {
            return Err(Error::ResolutionApproval);
        }
        if owner.session_id != self.owner_session
            || owner.revision() != self.owner_revision
            || checkpoint(owner) != self.owner_checkpoint
        {
            return Err(Error::Stale);
        }
        let left = records(owner);
        let right = records(&self.copy);
        let ids: BTreeSet<u64> = left.keys().chain(right.keys()).copied().collect();
        if choices.len() != ids.len() || choices.iter().zip(ids).any(|(choice, id)| choice.id != id)
        {
            return Err(Error::ResolutionChoices);
        }
        let mut revision = owner
            .revision()
            .max(self.copy.revision())
            .checked_add(1)
            .ok_or(Error::Format)?;
        let mut entries = Vec::new();
        let mut trash = Vec::new();
        for choice in choices {
            let local = left.get(&choice.id).copied();
            let copy = right.get(&choice.id).copied();
            if matches!(choice.side, Side::Copy | Side::Both)
                && copy.is_some_and(|(trashed, other)| {
                    !trashed && local.is_none_or(|(_, entry)| entry.password() != other.password())
                })
                && !choice.password_confirmed
            {
                return Err(Error::ResolutionApproval);
            }
            let mut append = |id, selected: Option<(bool, &Entry)>| -> Result<()> {
                let (trashed, entry) = selected.ok_or(Error::ResolutionChoices)?;
                let record = Record {
                    id,
                    entry: entry.clone(),
                };
                if trashed {
                    trash.push(record);
                } else {
                    entries.push(record);
                }
                Ok(())
            };
            match choice.side {
                Side::Local => append(choice.id, local)?,
                Side::Copy => append(choice.id, copy)?,
                Side::Both => {
                    append(choice.id, local)?;
                    revision = revision.checked_add(1).ok_or(Error::Format)?;
                    append(revision, copy)?;
                }
                Side::Omit => {}
            }
        }
        if entries.len() + trash.len() > MAX_ENTRIES {
            return Err(Error::EntryLimit);
        }
        entries.sort_by_key(|record| record.id);
        trash.sort_by_key(|record| record.id);
        let payload = Payload {
            revision,
            entries,
            trash,
            sync_checkpoint: self.copy.sync_checkpoint(),
        };
        payload.validate()?;
        let encoded = Zeroizing::new(serde_json::to_vec(&payload).map_err(|_| Error::Format)?);
        if encoded.len() > envelope::MAX_PLAINTEXT {
            return Err(Error::Format);
        }
        drop(encoded);
        Ok(Vault {
            session_id: envelope::random()?,
            header: owner.header.clone(),
            key: owner.key.clone(),
            payload,
        })
    }
}
