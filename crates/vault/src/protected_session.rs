//! Memory-only session envelopes. These are deliberately not vault-file payloads.
use super::*;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pending {
    revision: u64,
    entry_id: u64,
    password: String,
    generator_policy: Option<GeneratorPolicy>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.password.zeroize();
    }
}

impl Vault {
    /// Protects a pending proposal together with its exact vault revision in memory.
    /// Never publish this envelope as a vault file or synchronization snapshot.
    pub fn protected_session_snapshot(&self, pending: Option<&Proposal>) -> Result<Vec<u8>> {
        if pending.is_some_and(|proposal| {
            proposal.session_id != self.session_id || proposal.revision != self.revision()
        }) {
            return Err(Error::Stale);
        }
        let pending = pending.map(|proposal| Pending {
            revision: proposal.revision,
            entry_id: proposal.entry_id,
            password: proposal.password.to_string(),
            generator_policy: proposal.generator_policy,
        });
        let plaintext = Zeroizing::new(
            serde_json::to_vec(&("EYRAX-PROTECTED-SESSION-1", &self.payload, &pending))
                .map_err(|_| Error::Format)?,
        );
        self.header.seal(&self.key, &plaintext)
    }

    /// Requires the master phrase and creates a fresh session identity for both values.
    /// Opening does not apply the proposal: confirmation remains a separate operation.
    pub fn open_protected_session(bytes: &[u8], master: &[u8]) -> Result<(Self, Option<Proposal>)> {
        let (header, key, plaintext) = envelope::open(bytes, master)?;
        let (kind, payload, mut pending): (String, Payload, Option<Pending>) =
            serde_json::from_slice(&plaintext).map_err(|_| Error::Format)?;
        if kind != "EYRAX-PROTECTED-SESSION-1" {
            return Err(Error::Format);
        }
        payload.validate()?;
        let vault = Self {
            session_id: envelope::random()?,
            header,
            key,
            payload,
        };
        let proposal = if let Some(pending) = pending.as_mut() {
            if pending.revision != vault.revision() {
                return Err(Error::Stale);
            }
            // Reuse the entry/password validation without changing any vault data.
            let mut proposal = vault.propose_replacement(
                pending.entry_id,
                Zeroizing::new(std::mem::take(&mut pending.password)),
            )?;
            if let Some(policy) = pending.generator_policy {
                if !(20..=64).contains(&policy.length) {
                    return Err(Error::PasswordLength);
                }
                proposal.generator_policy = Some(policy);
            }
            Some(proposal)
        } else {
            None
        };
        Ok((vault, proposal))
    }
}
