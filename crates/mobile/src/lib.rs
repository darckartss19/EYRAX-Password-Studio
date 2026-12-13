#![forbid(unsafe_code)]

use eyrax_desktop_session::{Algorithm, Digits, Period, Session, SessionError};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};
use zeroize::Zeroizing;

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum MobileError {
    #[error("La carpeta privada o el nombre de archivo no son válidos.")]
    InvalidPath,
    #[error("La sesión móvil no está disponible.")]
    Unavailable,
    #[error("{reason}")]
    Operation { reason: String },
}

impl From<SessionError> for MobileError {
    fn from(error: SessionError) -> Self {
        Self::Operation {
            reason: error.to_string(),
        }
    }
}

#[derive(Debug, uniffi::Record)]
pub struct MobileEntry {
    pub id: u64,
    pub title: String,
    pub username: String,
    pub url: String,
    pub category: String,
    pub group: String,
    pub subgroup: String,
    pub totp: bool,
    pub generator_length: u32,
    pub generator_symbols: bool,
}

#[derive(Debug, uniffi::Record)]
pub struct MobileSummary {
    pub revision: u64,
    pub dirty: bool,
    pub entries: Vec<MobileEntry>,
    pub trash: Vec<MobileTrashEntry>,
}

#[derive(Debug, uniffi::Record)]
pub struct MobileTrashEntry {
    pub id: u64,
    pub title: String,
    pub username: String,
    pub url: String,
    pub category: String,
    pub group: String,
    pub subgroup: String,
}

#[derive(Debug, uniffi::Record)]
pub struct MobileAuditFinding {
    pub id: u64,
    pub short: bool,
    pub reused: bool,
}

#[derive(uniffi::Record)]
pub struct MobileTotpCode {
    pub value: Vec<u8>,
    pub generated_at: u64,
    pub seconds_remaining: u64,
}

#[derive(Debug, uniffi::Record)]
pub struct MobileTotpUriReview {
    pub account: String,
    pub issuer: String,
    pub algorithm: String,
    pub digits: u32,
    pub period: u32,
}

#[derive(Debug, uniffi::Record)]
pub struct MobilePendingProposal {
    pub entry_id: u64,
    pub revision: u64,
}

#[derive(uniffi::Object)]
pub struct MobileVault {
    root: PathBuf,
    session: Mutex<Session>,
}

impl MobileVault {
    fn path(&self, name: &str) -> Result<PathBuf, MobileError> {
        if name.len() > 80
            || name.starts_with('.')
            || !name.ends_with(".eyrax")
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
        {
            return Err(MobileError::InvalidPath);
        }
        let path = self.root.join(name);
        match path.symlink_metadata() {
            Ok(metadata) if metadata.file_type().is_symlink() => Err(MobileError::InvalidPath),
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(MobileError::InvalidPath)
            }
            _ => Ok(path),
        }
    }

    fn run<T>(
        &self,
        activity: bool,
        operation: impl FnOnce(&mut Session) -> Result<T, SessionError>,
    ) -> Result<T, MobileError> {
        let mut session = self.session.lock().map_err(|_| MobileError::Unavailable)?;
        session.expire_idle(
            std::time::Instant::now(),
            std::time::Duration::from_secs(300),
        )?;
        let result = operation(&mut session);
        if activity && result.is_ok() {
            session.record_activity(std::time::Instant::now());
        }
        result.map_err(Into::into)
    }
}

#[uniffi::export]
impl MobileVault {
    /// Kotlin supplies Context.noBackupFilesDir, never a URI or a user-selected directory.
    #[uniffi::constructor]
    pub fn new(directory: String) -> Result<Self, MobileError> {
        let directory = Path::new(&directory);
        if !directory.is_absolute() {
            return Err(MobileError::InvalidPath);
        }
        let root = directory
            .canonicalize()
            .map_err(|_| MobileError::InvalidPath)?;
        if !root.is_dir() {
            return Err(MobileError::InvalidPath);
        }
        Ok(Self {
            root,
            session: Mutex::new(Session::default()),
        })
    }

    pub fn create(&self, name: String, master: Vec<u8>) -> Result<(), MobileError> {
        let master = Zeroizing::new(master);
        let path = self.path(&name)?;
        self.run(true, |session| session.create(&path, &master))
    }

    pub fn open(&self, name: String, master: Vec<u8>) -> Result<(), MobileError> {
        let master = Zeroizing::new(master);
        let path = self.path(&name)?;
        self.run(true, |session| session.open(&path, &master))
    }

    pub fn save(&self, name: String) -> Result<(), MobileError> {
        let path = self.path(&name)?;
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.save(&path)
        })
    }

    /// Only encrypted bytes cross the Android document-provider boundary.
    pub fn export_backup(&self, recovery: Vec<u8>) -> Result<Vec<u8>, MobileError> {
        let recovery = Zeroizing::new(recovery);
        self.run(true, |session| session.export_backup_bytes(&recovery))
    }

    pub fn restore_backup(
        &self,
        bytes: Vec<u8>,
        name: String,
        recovery: Vec<u8>,
        master: Vec<u8>,
    ) -> Result<(), MobileError> {
        let recovery = Zeroizing::new(recovery);
        let master = Zeroizing::new(master);
        let path = self.path(&name)?;
        self.run(true, |session| {
            session.restore_backup_bytes(&bytes, &path, &recovery, &master)
        })
    }

    pub fn summary(&self) -> Result<MobileSummary, MobileError> {
        let summary = self.run(false, |session| session.summary())?;
        Ok(MobileSummary {
            revision: summary.revision,
            dirty: summary.dirty,
            trash: summary
                .trash
                .into_iter()
                .map(|entry| {
                    let [category, group, subgroup] = entry.location;
                    MobileTrashEntry {
                        id: entry.id,
                        title: entry.title,
                        username: entry.username,
                        url: entry.url,
                        category,
                        group,
                        subgroup,
                    }
                })
                .collect(),
            entries: summary
                .entries
                .into_iter()
                .map(|entry| {
                    let [category, group, subgroup] = entry.location;
                    MobileEntry {
                        id: entry.id,
                        title: entry.title,
                        username: entry.username,
                        url: entry.url,
                        category,
                        group,
                        subgroup,
                        totp: entry.totp,
                        generator_length: entry.policy.length as u32,
                        generator_symbols: entry.policy.symbols,
                    }
                })
                .collect(),
        })
    }

    pub fn is_protected(&self) -> Result<bool, MobileError> {
        self.run(false, |session| Ok(session.is_suspended()))
    }

    pub fn is_open(&self) -> Result<bool, MobileError> {
        self.run(false, |session| Ok(session.summary().is_ok()))
    }

    /// Explicit user navigation renews activity; passive polling must not call this.
    pub fn user_activity(&self) -> Result<(), MobileError> {
        self.run(true, |session| session.summary().map(|_| ()))
    }

    pub fn pending_proposal(&self) -> Result<Option<MobilePendingProposal>, MobileError> {
        self.run(false, |session| {
            session.pending_proposal().map(|pending| {
                pending.map(|(entry_id, revision)| MobilePendingProposal { entry_id, revision })
            })
        })
    }

    pub fn pending_proposal_password(&self) -> Result<Vec<u8>, MobileError> {
        self.run(true, |session| {
            session
                .pending_proposal_password()
                .map(|secret| secret.as_bytes().to_vec())
        })
    }

    pub fn add_login(
        &self,
        title: String,
        username: String,
        url: String,
        password: Vec<u8>,
    ) -> Result<u64, MobileError> {
        let password = Zeroizing::new(password);
        let text = std::str::from_utf8(&password).map_err(|_| MobileError::Operation {
            reason: "La contraseña debe ser texto UTF-8 válido.".into(),
        })?;
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.add_login(&title, &username, &url, text)
        })
    }

    /// Metadata edits never replace the password or discard an unresolved proposal.
    pub fn edit_login(
        &self,
        id: u64,
        title: String,
        username: String,
        url: String,
    ) -> Result<(), MobileError> {
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.edit(id, [&title, &username, &url])
        })
    }

    pub fn move_entry(
        &self,
        id: u64,
        category: String,
        group: String,
        subgroup: String,
    ) -> Result<(), MobileError> {
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.move_entry(id, [&category, &group, &subgroup])
        })
    }

    /// Only explicit reveal returns credential bytes; metadata never includes them.
    pub fn reveal(&self, id: u64) -> Result<Vec<u8>, MobileError> {
        self.run(true, |session| {
            session.reveal(id).map(|secret| secret.as_bytes().to_vec())
        })
    }

    /// Returns revision identifiers only; selecting one still requires a proposal.
    pub fn password_history(&self, id: u64) -> Result<Vec<u64>, MobileError> {
        self.run(true, |session| session.history(id))
    }

    /// Local current-password checks return only identifiers and flags, never secrets.
    pub fn audit(&self) -> Result<Vec<MobileAuditFinding>, MobileError> {
        self.run(true, |session| {
            session.audit().map(|rows| {
                rows.into_iter()
                    .map(|row| MobileAuditFinding {
                        id: row.id,
                        short: row.short,
                        reused: row.reused,
                    })
                    .collect()
            })
        })
    }

    pub fn review_totp_uri(
        &self,
        id: u64,
        uri: Vec<u8>,
    ) -> Result<MobileTotpUriReview, MobileError> {
        let uri = Zeroizing::new(uri);
        let text = std::str::from_utf8(&uri).map_err(|_| MobileError::Operation {
            reason: "La configuración TOTP debe ser texto UTF-8 válido.".into(),
        })?;
        self.run(true, |session| {
            session
                .review_totp_uri(id, text)
                .map(|review| MobileTotpUriReview {
                    account: review.account,
                    issuer: review.issuer,
                    algorithm: review.algorithm.into(),
                    digits: review.digits.into(),
                    period: review.period.into(),
                })
        })
    }

    pub fn configure_totp_uri(
        &self,
        id: u64,
        uri: Vec<u8>,
        confirmed: bool,
    ) -> Result<(), MobileError> {
        let uri = Zeroizing::new(uri);
        let text = std::str::from_utf8(&uri).map_err(|_| MobileError::Operation {
            reason: "La configuración TOTP debe ser texto UTF-8 válido.".into(),
        })?;
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.configure_totp_uri(id, text, confirmed)
        })
    }

    pub fn configure_totp(
        &self,
        id: u64,
        seed: Vec<u8>,
        algorithm: String,
        digits: u32,
        period: u32,
        confirmed: bool,
    ) -> Result<(), MobileError> {
        let seed = Zeroizing::new(seed);
        let text = std::str::from_utf8(&seed).map_err(|_| MobileError::Operation {
            reason: "La semilla debe ser texto Base32 válido.".into(),
        })?;
        if !confirmed {
            return Err(MobileError::Operation {
                reason: "Confirma explícitamente el cambio del autenticador.".into(),
            });
        }
        let algorithm = match algorithm.as_str() {
            "SHA1" => Algorithm::Sha1,
            "SHA256" => Algorithm::Sha256,
            "SHA512" => Algorithm::Sha512,
            _ => {
                return Err(MobileError::Operation {
                    reason: "Usa SHA1, SHA256 o SHA512.".into(),
                })
            }
        };
        let digits = match digits {
            6 => Digits::Six,
            8 => Digits::Eight,
            _ => {
                return Err(MobileError::Operation {
                    reason: "Usa 6 u 8 dígitos.".into(),
                })
            }
        };
        let period = match period {
            15 => Period::Seconds15,
            30 => Period::Seconds30,
            60 => Period::Seconds60,
            _ => {
                return Err(MobileError::Operation {
                    reason: "Usa un periodo de 15, 30 o 60 segundos.".into(),
                })
            }
        };
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.configure_totp(id, text, algorithm, digits, period)
        })
    }

    pub fn remove_totp(&self, id: u64, confirmed: bool) -> Result<(), MobileError> {
        if !confirmed {
            return Err(MobileError::Operation {
                reason: "Confirma explícitamente la retirada del autenticador.".into(),
            });
        }
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.remove_totp(id)
        })
    }

    /// Passive refresh must not renew the session's inactivity deadline.
    pub fn totp_at(&self, id: u64, timestamp: u64) -> Result<MobileTotpCode, MobileError> {
        self.run(false, |session| {
            session.totp_at(id, timestamp).map(|code| MobileTotpCode {
                value: code.value.as_bytes().to_vec(),
                generated_at: timestamp,
                seconds_remaining: code.seconds_remaining,
            })
        })
    }

    pub fn propose_replacement(&self, id: u64, password: Vec<u8>) -> Result<Vec<u8>, MobileError> {
        let password = Zeroizing::new(password);
        let text = std::str::from_utf8(&password).map_err(|_| MobileError::Operation {
            reason: "La contraseña debe ser texto UTF-8 válido.".into(),
        })?;
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session
                .replace(id, text)
                .map(|secret| secret.as_bytes().to_vec())
        })
    }

    pub fn propose_history(&self, id: u64, revision: u64) -> Result<Vec<u8>, MobileError> {
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session
                .propose_history(id, revision)
                .map(|secret| secret.as_bytes().to_vec())
        })
    }

    pub fn trash_entry(&self, id: u64, confirmed: bool) -> Result<(), MobileError> {
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            if !confirmed {
                return Err(SessionError::TrashConfirmation);
            }
            session.remove(id)
        })
    }

    pub fn restore_entry(&self, id: u64) -> Result<(), MobileError> {
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session.restore(id)
        })
    }

    pub fn purge_entry(&self, id: u64, confirmed: bool) -> Result<(), MobileError> {
        self.run(true, |session| session.purge_entry(id, confirmed))
    }

    pub fn propose(
        &self,
        id: u64,
        references: Vec<String>,
        length: u32,
        symbols: bool,
    ) -> Result<Vec<u8>, MobileError> {
        let [first, second, third] = references.as_slice() else {
            return Err(MobileError::Operation {
                reason: "Introduce exactamente tres referencias.".into(),
            });
        };
        self.run(true, |session| {
            if session.pending_proposal()?.is_some() {
                return Err(SessionError::PendingProposal);
            }
            session
                .propose(id, [first, second, third], length as usize, symbols)
                .map(|secret| secret.as_bytes().to_vec())
        })
    }

    pub fn finish(&self, confirmed: bool) -> Result<(), MobileError> {
        self.run(true, |session| session.finish(confirmed))
    }
    pub fn lock(&self, discard: bool) -> Result<(), MobileError> {
        self.run(true, |session| {
            if !discard {
                match session.pending_proposal() {
                    Ok(None) => {}
                    Ok(Some(_)) => return Err(SessionError::PendingProposal),
                    Err(SessionError::Locked) if !session.is_suspended() => {}
                    Err(error) => return Err(error),
                }
            }
            session.lock(discard)
        })
    }
    pub fn suspend(&self) -> Result<(), MobileError> {
        self.run(true, |session| session.suspend_preserving_proposal())
    }
    pub fn resume(&self, master: Vec<u8>) -> Result<(), MobileError> {
        let master = Zeroizing::new(master);
        self.run(true, |session| session.resume(&master))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passive_totp_refresh_does_not_renew_activity_and_expires() {
        use std::time::{Duration, Instant};
        let folder = tempfile::tempdir().unwrap();
        let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
        let master = b"fictitious-idle-totp-master".to_vec();
        mobile.create("totp.eyrax".into(), master.clone()).unwrap();
        let id = mobile
            .add_login(
                "TOTP".into(),
                "".into(),
                "".into(),
                b"fictitious-password".to_vec(),
            )
            .unwrap();
        mobile
            .configure_totp(
                id,
                b"GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".to_vec(),
                "SHA1".into(),
                8,
                30,
                true,
            )
            .unwrap();
        let start = Instant::now();
        mobile
            .session
            .lock()
            .unwrap()
            .record_activity(start - Duration::from_secs(290));
        assert_eq!(mobile.totp_at(id, 59).unwrap().value, b"94287082");
        assert!(mobile
            .session
            .lock()
            .unwrap()
            .expire_idle(start + Duration::from_secs(11), Duration::from_secs(300))
            .unwrap());
        assert!(mobile.totp_at(id, 59).is_err());
        assert!(mobile.is_protected().unwrap());
        mobile.resume(master).unwrap();
        assert_eq!(mobile.totp_at(id, 59).unwrap().value, b"94287082");
    }
    #[test]
    fn explicit_navigation_renews_activity_but_cannot_unlock_a_session() {
        use std::time::{Duration, Instant};
        let folder = tempfile::tempdir().unwrap();
        let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
        assert!(mobile.user_activity().is_err());
        mobile
            .create(
                "navigation.eyrax".into(),
                b"fictitious-navigation-master".to_vec(),
            )
            .unwrap();
        mobile
            .session
            .lock()
            .unwrap()
            .record_activity(Instant::now() - Duration::from_secs(299));
        mobile.user_activity().unwrap();
        assert!(!mobile
            .session
            .lock()
            .unwrap()
            .expire_idle(
                Instant::now() + Duration::from_secs(2),
                Duration::from_secs(300)
            )
            .unwrap());
        mobile.suspend().unwrap();
        assert!(mobile.user_activity().is_err());
        assert!(mobile.is_protected().unwrap());
    }

    #[test]
    fn inactivity_suspends_before_metadata_or_reveal_and_preserves_changes() {
        let folder = tempfile::tempdir().unwrap();
        let mobile = MobileVault::new(folder.path().to_string_lossy().into_owned()).unwrap();
        mobile
            .create("idle.eyrax".into(), b"synthetic-mobile-master".to_vec())
            .unwrap();
        let id = mobile
            .add_login(
                "Idle".into(),
                "user".into(),
                "https://example.invalid".into(),
                b"fictitious-password".to_vec(),
            )
            .unwrap();
        mobile
            .session
            .lock()
            .unwrap()
            .record_activity(std::time::Instant::now() - std::time::Duration::from_secs(301));
        assert!(mobile.audit().is_err());
        assert!(mobile.summary().is_err());
        assert!(mobile.reveal(id).is_err());
        mobile.resume(b"synthetic-mobile-master".to_vec()).unwrap();
        assert!(mobile.summary().unwrap().dirty);
    }
}
