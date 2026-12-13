//! Session boundary used by the Tauri desktop. Paths are supplied by native dialogs.
#![forbid(unsafe_code)]
pub mod browser_channel;
pub mod browser_requests;
mod comparison;
pub mod native_messaging;
#[cfg(feature = "qr")]
pub mod qr;
pub use comparison::{Comparison, ComparisonRow, ComparisonSide, ResolutionReview};
pub use eyrax_vault::resolution::{Choice, Side};
mod sync;
pub use sync::{
    DeviceAccess, DownloadReport, PackageAccess, PackageTarget, ShareAccess, ShareTarget,
    SyncAccess,
};

pub use eyrax_vault::import::{ImportReport, TotpUriReview};
pub use eyrax_vault::share::SharedEntry;
pub use eyrax_vault::totp::{Algorithm, Digits, Period};
use eyrax_vault::{Proposal, Vault};
use serde::Serialize;
use std::path::Path;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("Configuración TOTP inválida, incompatible o entrada no disponible.")]
    InvalidTotpUri,
    #[error("Revisa la cuenta y confirma la configuración TOTP.")]
    TotpConfirmation,
    #[error("Confirma explícitamente el cambio en la papelera.")]
    TrashConfirmation,
    #[error("Confirma que autorizas el emparejamiento diagnóstico de esta extensión.")]
    BrowserPairingConfirmation,
    #[error("No se pudo preparar el emparejamiento diagnóstico del navegador.")]
    BrowserPairing,
    #[error("La revisión de resolución no existe o ya no corresponde a esta sesión.")]
    NoResolution,
    #[error(
        "Confirma o descarta la propuesta de contraseña antes de continuar con esta operación."
    )]
    PendingProposal,
    #[error("La bóveda necesita un checkpoint de sincronización para recuperar una copia remota de conflicto.")]
    NoSyncCheckpoint,
    #[error("Confirma que la bóveda remota es nueva y no utiliza otra clave de sincronización.")]
    NewSyncKeyConfirmation,
    #[error("La bóveda ya tiene un checkpoint de sincronización. Transfiere la clave existente.")]
    ExistingSyncKey,
    #[error("Confirma explícitamente la revocación del dispositivo.")]
    ConfirmationRequired,
    #[error("La bóveda está bloqueada.")]
    Locked,
    #[error("Bloquea la bóveda actual antes de abrir otra.")]
    AlreadyOpen,
    #[error("Hay cambios sin guardar. Guarda una copia o confirma que quieres descartarlos.")]
    Unsaved,
    #[error("No hay una propuesta pendiente.")]
    NoProposal,
    #[error("El código de compartición debe contener 64 caracteres hexadecimales.")]
    ShareCode,
    #[error("{0}")]
    Import(String),
    #[error("Configuración de sincronización inválida.")]
    SyncConfiguration,
    #[error("La bóveda tiene cambios locales sin sincronizar o no coincide con la bóveda remota. Conserva la copia local antes de resolver el conflicto.")]
    SyncConflict,
    #[error(transparent)]
    Sync(#[from] eyrax_vault::sync_http::DownloadError),
    #[error(transparent)]
    Vault(#[from] eyrax_vault::Error),
}

type Result<T> = std::result::Result<T, SessionError>;

#[derive(Serialize)]
pub struct EntrySummary {
    pub id: u64,
    pub title: String,
    pub username: String,
    pub url: String,
    pub location: [String; 3],
    pub policy: eyrax_vault::GeneratorPolicy,
    pub totp: bool,
}

#[derive(Serialize)]
pub struct TrashSummary {
    pub id: u64,
    pub title: String,
    pub username: String,
    pub url: String,
    pub location: [String; 3],
}

#[derive(Serialize)]
pub struct AuditRow {
    pub id: u64,
    pub short: bool,
    pub reused: bool,
    pub exposed: bool,
}

#[derive(Serialize)]
pub struct Summary {
    pub has_sync_checkpoint: bool,
    pub revision: u64,
    pub dirty: bool,
    pub entries: Vec<EntrySummary>,
    pub trash: Vec<TrashSummary>,
}

struct BrowserRequestReview {
    request_id: String,
    approval_id: String,
    revision: u64,
    approved: bool,
}

#[derive(Default)]
pub struct Session {
    browser_bridge: Option<browser_channel::DiagnosticBridge>,
    browser_review: Option<eyrax_vault::browser_fill::Review>,
    browser_request_review: Option<BrowserRequestReview>,
    resolution_plan: Option<eyrax_vault::resolution::Plan>,
    vault: Option<Vault>,
    pending: Option<Proposal>,
    dirty: bool,
    suspended: Option<ProtectedSession>,
    last_activity: Option<Instant>,
    privacy_expired: bool,
}

struct ProtectedSession {
    bytes: Vec<u8>,
    preserves_proposal: bool,
}

impl Session {
    pub fn start_browser_pairing(
        &mut self,
        extension_id: &str,
        confirmed: bool,
    ) -> Result<Zeroizing<String>> {
        self.start_browser_pairing_with_dispatcher(extension_id, confirmed, None)
    }

    pub fn start_shared_browser_pairing(
        &mut self,
        extension_id: &str,
        confirmed: bool,
        session: std::sync::Weak<std::sync::Mutex<Session>>,
    ) -> Result<Zeroizing<String>> {
        let dispatcher: std::sync::Arc<browser_channel::DeliveryDispatcher> =
            std::sync::Arc::new(move |id, page| {
                let shared = session.upgrade().ok_or(std::io::ErrorKind::NotConnected)?;
                // Never block: stopping the bridge can hold this mutex while joining us.
                let mut owner = shared
                    .try_lock()
                    .map_err(|_| std::io::ErrorKind::WouldBlock)?;
                let now = Instant::now();
                if owner.last_activity.is_some_and(|last| {
                    now.saturating_duration_since(last) >= Duration::from_secs(300)
                }) {
                    return Err(std::io::ErrorKind::PermissionDenied.into());
                }
                owner
                    .fetch_browser_credential(id, page, now)
                    .map_err(|_| std::io::ErrorKind::PermissionDenied.into())
            });
        self.start_browser_pairing_with_dispatcher(extension_id, confirmed, Some(dispatcher))
    }

    fn start_browser_pairing_with_dispatcher(
        &mut self,
        extension_id: &str,
        confirmed: bool,
        dispatcher: Option<std::sync::Arc<browser_channel::DeliveryDispatcher>>,
    ) -> Result<Zeroizing<String>> {
        self.cancel_browser_fill();
        self.browser_bridge = None;
        self.vault()?;
        if !confirmed {
            return Err(SessionError::BrowserPairingConfirmation);
        }
        let bridge =
            browser_channel::DiagnosticBridge::start_with_dispatcher(extension_id, dispatcher)
                .map_err(|_| SessionError::BrowserPairing)?;
        let package = bridge
            .export_package()
            .map_err(|_| SessionError::BrowserPairing)?;
        let package = Zeroizing::new(
            std::str::from_utf8(&package)
                .map_err(|_| SessionError::BrowserPairing)?
                .to_owned(),
        );
        self.browser_bridge = Some(bridge);
        Ok(package)
    }

    pub fn stop_browser_pairing(&mut self) {
        self.cancel_browser_fill();
        self.browser_bridge = None;
    }

    pub fn pending_browser_request(&self) -> Result<Option<browser_requests::RequestView>> {
        self.vault()?;
        Ok(self
            .browser_bridge
            .as_ref()
            .and_then(|bridge| bridge.pending_request()))
    }

    pub fn cancel_browser_request(&mut self, id: &str) -> Result<bool> {
        self.vault()?;
        if self
            .browser_request_review
            .as_ref()
            .is_some_and(|review| review.request_id == id)
        {
            self.cancel_browser_fill();
        }
        Ok(self
            .browser_bridge
            .as_ref()
            .is_some_and(|bridge| bridge.cancel_request(id)))
    }

    pub fn prepare_browser_request(
        &mut self,
        request_id: &str,
        entry_id: u64,
        now: Instant,
    ) -> Result<browser_requests::OwnerReview> {
        self.cancel_browser_fill();
        self.vault()?;
        let context = self
            .browser_bridge
            .as_ref()
            .and_then(|bridge| bridge.context_for_owner(request_id, now))
            .ok_or(eyrax_vault::Error::BrowserAuthorization)?;
        let summary = self.summary()?;
        let entry = summary
            .entries
            .into_iter()
            .find(|entry| entry.id == entry_id)
            .ok_or(eyrax_vault::Error::MissingEntry)?;
        let request = browser_requests::RequestView {
            id: request_id.to_owned(),
            page: browser_requests::PageContext {
                tab_id: context.tab_id,
                window_id: context.window_id,
                frame_id: context.frame_id,
                document_id: context.document_id.clone(),
                origin: context.origin.clone(),
                form: context.form.clone(),
            },
        };
        let mut nonce = [0; 16];
        rustls::crypto::ring::default_provider()
            .secure_random
            .fill(&mut nonce)
            .map_err(|_| SessionError::BrowserPairing)?;
        let approval_id = data_encoding::HEXLOWER.encode(&nonce);
        self.prepare_browser_fill(entry_id, context, now)?;
        self.browser_request_review = Some(BrowserRequestReview {
            request_id: request_id.to_owned(),
            approval_id: approval_id.clone(),
            revision: summary.revision,
            approved: false,
        });
        Ok(browser_requests::OwnerReview {
            approval_id,
            request,
            entry,
            revision: summary.revision,
        })
    }

    /// Called only by the trusted owner UI. Approval stores no credential.
    pub fn approve_browser_request(
        &mut self,
        request_id: &str,
        approval_id: &str,
        confirmed: bool,
        now: Instant,
    ) -> Result<()> {
        let Some(mut review) = self.browser_request_review.take() else {
            self.cancel_browser_fill();
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        };
        let current = self
            .browser_bridge
            .as_ref()
            .and_then(|bridge| bridge.context_for_owner(request_id, now));
        let valid = confirmed
            && review.request_id == request_id
            && review.approval_id == approval_id
            && self.pending.is_none()
            && self
                .vault()
                .is_ok_and(|vault| vault.revision() == review.revision)
            && self
                .browser_review
                .as_ref()
                .zip(current.as_ref())
                .is_some_and(|(saved, current)| saved.context() == current);
        if !valid {
            self.cancel_browser_fill();
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        }
        review.approved = true;
        self.browser_request_review = Some(review);
        Ok(())
    }

    /// Authenticated browser requests may collect only an explicitly owner-approved
    /// review, with an exact fresh context. Pending reviews expose no credential.
    pub fn fetch_browser_credential(
        &mut self,
        request_id: &str,
        page: &browser_requests::PageContext,
        now: Instant,
    ) -> Result<Option<eyrax_vault::browser_fill::Credential>> {
        self.vault()?;
        let current = self
            .browser_bridge
            .as_ref()
            .and_then(|bridge| bridge.context_for_owner(request_id, now))
            .ok_or(eyrax_vault::Error::BrowserAuthorization)?;
        if page.tab_id != current.tab_id
            || page.window_id != current.window_id
            || page.frame_id != current.frame_id
            || page.document_id != current.document_id
            || page.origin != current.origin
            || page.form != current.form
        {
            self.cancel_browser_fill();
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        }
        let Some(review) = self.browser_request_review.as_ref() else {
            return Ok(None);
        };
        if review.request_id != request_id {
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        }
        if !review.approved {
            return Ok(None);
        };
        self.release_browser_request(request_id, true, now)
            .map(Some)
    }

    /// Internal release only. The caller must use the authenticated transport and
    /// freshly revalidate the browser document before any DOM injection.
    pub fn release_browser_request(
        &mut self,
        request_id: &str,
        confirmed: bool,
        now: Instant,
    ) -> Result<eyrax_vault::browser_fill::Credential> {
        let reviewed = self.browser_request_review.take();
        let current = self
            .browser_bridge
            .as_ref()
            .and_then(|bridge| bridge.context_for_owner(request_id, now));
        let Some(current) = current.filter(|_| {
            reviewed
                .as_ref()
                .is_some_and(|review| review.request_id == request_id)
        }) else {
            self.cancel_browser_fill();
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        };
        let credential = self.release_browser_fill(&current, confirmed, now)?;
        // Cancellation can race the owner action; never release a disappeared ticket.
        if !self
            .browser_bridge
            .as_ref()
            .is_some_and(|bridge| bridge.cancel_request(request_id))
        {
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        }
        Ok(credential)
    }

    pub fn prepare_browser_fill(
        &mut self,
        id: u64,
        context: eyrax_vault::browser_fill::Context,
        now: Instant,
    ) -> Result<()> {
        self.cancel_browser_fill();
        if self.pending.is_some() {
            return Err(SessionError::PendingProposal);
        }
        self.browser_review = Some(self.vault()?.prepare_browser_fill(id, context, now)?);
        Ok(())
    }

    pub fn cancel_browser_fill(&mut self) {
        self.browser_review = None;
        self.browser_request_review = None;
    }

    pub fn release_browser_fill(
        &mut self,
        current: &eyrax_vault::browser_fill::Context,
        confirmed: bool,
        now: Instant,
    ) -> Result<eyrax_vault::browser_fill::Credential> {
        if self.browser_request_review.take().is_some() {
            self.browser_review = None;
            return Err(eyrax_vault::Error::BrowserAuthorization.into());
        }
        let review = self
            .browser_review
            .take()
            .ok_or(eyrax_vault::Error::BrowserAuthorization)?;
        if self.pending.is_some() {
            return Err(SessionError::PendingProposal);
        }
        Ok(review.release(self.vault()?, current, confirmed, now)?)
    }

    pub fn privacy_expired(&self) -> bool {
        self.privacy_expired
    }

    pub fn take_privacy_expired(&mut self) -> bool {
        std::mem::take(&mut self.privacy_expired)
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended.is_some()
    }

    pub fn pending_proposal(&self) -> Result<Option<(u64, u64)>> {
        let vault = self.vault()?;
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.revision() != vault.revision())
        {
            return Err(eyrax_vault::Error::Stale.into());
        }
        Ok(self
            .pending
            .as_ref()
            .map(|pending| (pending.entry_id(), pending.revision())))
    }

    pub fn pending_proposal_password(&self) -> Result<Zeroizing<String>> {
        self.pending_proposal()?.ok_or(SessionError::NoProposal)?;
        Ok(Zeroizing::new(
            self.pending
                .as_ref()
                .ok_or(SessionError::NoProposal)?
                .password()
                .to_owned(),
        ))
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.dirty
    }

    pub fn record_activity(&mut self, now: Instant) {
        self.last_activity = Some(now);
    }

    pub fn expire_idle(&mut self, now: Instant, timeout: Duration) -> Result<bool> {
        if !self.is_suspended()
            && self
                .last_activity
                .is_some_and(|last| now.saturating_duration_since(last) >= timeout)
        {
            if self.vault.is_some() {
                self.suspend()?;
            } else {
                self.last_activity = None;
                self.privacy_expired = true;
            }
            return Ok(true);
        }
        Ok(false)
    }

    pub fn suspend(&mut self) -> Result<()> {
        let encrypted = self.vault()?.encrypted_snapshot()?;
        self.protect(encrypted, false);
        Ok(())
    }

    /// For a deliberate application switch; idle suspension still discards proposals.
    pub fn suspend_preserving_proposal(&mut self) -> Result<()> {
        let encrypted = self
            .vault()?
            .protected_session_snapshot(self.pending.as_ref())?;
        self.protect(encrypted, true);
        Ok(())
    }

    fn protect(&mut self, encrypted: Vec<u8>, preserves_proposal: bool) {
        self.stop_browser_pairing();
        self.suspended = Some(ProtectedSession {
            bytes: encrypted,
            preserves_proposal,
        });
        self.resolution_plan = None;
        self.pending = None;
        self.vault = None;
        self.last_activity = None;
    }

    pub fn resume(&mut self, master: &[u8]) -> Result<()> {
        let protected = self.suspended.as_ref().ok_or(SessionError::Locked)?;
        let (vault, pending) = if protected.preserves_proposal {
            Vault::open_protected_session(&protected.bytes, master)?
        } else {
            (Vault::open_snapshot(&protected.bytes, master)?, None)
        };
        self.browser_review = None;
        self.stop_browser_pairing();
        self.vault = Some(vault);
        self.pending = pending;
        self.suspended = None;
        self.resolution_plan = None;
        self.last_activity = Some(Instant::now());
        Ok(())
    }

    fn vault(&self) -> Result<&Vault> {
        self.vault.as_ref().ok_or(SessionError::Locked)
    }

    pub fn create(&mut self, path: &Path, master: &[u8]) -> Result<()> {
        if self.vault.is_some() || self.is_suspended() {
            return Err(SessionError::AlreadyOpen);
        }
        let vault = Vault::empty(master)?;
        vault.save_new(path)?;
        self.stop_browser_pairing();
        self.vault = Some(vault);
        self.dirty = false;
        self.resolution_plan = None;
        Ok(())
    }

    pub fn open(&mut self, path: &Path, master: &[u8]) -> Result<()> {
        if self.vault.is_some() || self.is_suspended() {
            return Err(SessionError::AlreadyOpen);
        }
        self.stop_browser_pairing();
        self.vault = Some(Vault::open(path, master)?);
        self.resolution_plan = None;
        self.dirty = false;
        Ok(())
    }

    pub fn save(&mut self, path: &Path) -> Result<()> {
        self.vault()?.save_new(path)?;
        self.dirty = false;
        Ok(())
    }

    pub fn import_json(
        &mut self,
        source: &Path,
        destination: &Path,
        master: &[u8],
    ) -> Result<ImportReport> {
        if self.is_suspended() {
            return Err(SessionError::AlreadyOpen);
        }
        if self.dirty {
            return Err(SessionError::Unsaved);
        }
        let report = eyrax_vault::import::from_file(source, destination, master)
            .map_err(|error| SessionError::Import(error.to_string()))?;
        let imported = Vault::open(destination, master)?;
        self.stop_browser_pairing();
        self.vault = Some(imported);
        self.resolution_plan = None;
        self.pending = None;
        self.dirty = false;
        Ok(report)
    }

    pub fn export_backup(&self, path: &Path, recovery: &[u8]) -> Result<()> {
        self.vault()?.save_recovery_copy(path, recovery)?;
        Ok(())
    }

    pub fn export_backup_bytes(&self, recovery: &[u8]) -> Result<Vec<u8>> {
        let vault = self.vault()?;
        if self.pending.is_some() {
            return Err(SessionError::PendingProposal);
        }
        Ok(vault.recovery_snapshot(recovery)?)
    }

    pub fn restore_backup_bytes(
        &mut self,
        bytes: &[u8],
        destination: &Path,
        recovery: &[u8],
        master: &[u8],
    ) -> Result<()> {
        if self.vault.is_some() || self.is_suspended() {
            return Err(SessionError::AlreadyOpen);
        }
        let recovered = Vault::open_snapshot(bytes, recovery)?;
        self.adopt_recovered(recovered, destination, master)
    }

    pub fn verify_backup(path: &Path, recovery: &[u8]) -> Result<()> {
        Vault::open(path, recovery)?;
        Ok(())
    }

    pub fn restore_backup(
        &mut self,
        source: &Path,
        destination: &Path,
        recovery: &[u8],
        master: &[u8],
    ) -> Result<()> {
        if self.vault.is_some() || self.is_suspended() {
            return Err(SessionError::AlreadyOpen);
        }
        let recovered = Vault::open(source, recovery)?;
        self.adopt_recovered(recovered, destination, master)
    }

    fn adopt_recovered(
        &mut self,
        recovered: Vault,
        destination: &Path,
        master: &[u8],
    ) -> Result<()> {
        recovered.save_recovery_copy(destination, master)?;
        let verified = Vault::open(destination, master)?;
        self.stop_browser_pairing();
        self.vault = Some(verified);
        self.resolution_plan = None;
        self.pending = None;
        self.dirty = false;
        Ok(())
    }

    pub fn lock(&mut self, discard: bool) -> Result<()> {
        if self.dirty && !discard {
            return Err(SessionError::Unsaved);
        }
        self.stop_browser_pairing();
        self.pending = None;
        self.vault = None;
        self.suspended = None;
        self.resolution_plan = None;
        self.last_activity = None;
        self.privacy_expired = false;
        self.dirty = false;
        Ok(())
    }

    pub fn summary(&self) -> Result<Summary> {
        let vault = self.vault()?;
        Ok(Summary {
            has_sync_checkpoint: vault.sync_checkpoint().is_some(),
            revision: vault.revision(),
            dirty: self.dirty,
            entries: vault
                .entries()
                .map(|(id, entry)| EntrySummary {
                    id,
                    title: entry.title.clone(),
                    username: entry.username.clone(),
                    url: entry.url.clone(),
                    location: [
                        entry.category.clone(),
                        entry.group.clone(),
                        entry.subgroup.clone(),
                    ],
                    policy: vault.generator_policy(id).unwrap_or_default(),
                    totp: entry.has_totp(),
                })
                .collect(),
            trash: vault
                .trash()
                .map(|(id, entry)| TrashSummary {
                    id,
                    title: entry.title.clone(),
                    username: entry.username.clone(),
                    url: entry.url.clone(),
                    location: [
                        entry.category.clone(),
                        entry.group.clone(),
                        entry.subgroup.clone(),
                    ],
                })
                .collect(),
        })
    }

    pub fn add_login(&mut self, title: &str, user: &str, url: &str, password: &str) -> Result<u64> {
        let id = self
            .vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .add_login(title, user, url, password)?;
        self.pending = None;
        self.dirty = true;
        Ok(id)
    }

    pub fn reveal(&self, id: u64) -> Result<Zeroizing<String>> {
        let entry = self
            .vault()?
            .entries()
            .find(|(entry_id, _)| *entry_id == id)
            .ok_or(eyrax_vault::Error::MissingEntry)?
            .1;
        Ok(Zeroizing::new(entry.password().to_owned()))
    }

    pub fn edit(&mut self, id: u64, details: [&str; 3]) -> Result<()> {
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .edit_login_details(id, details)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn move_entry(&mut self, id: u64, location: [&str; 3]) -> Result<()> {
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .move_entry(id, location)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Result<()> {
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .remove_entry(id)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn restore(&mut self, id: u64) -> Result<()> {
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .restore_entry(id)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn purge_entry(&mut self, id: u64, confirmed: bool) -> Result<()> {
        self.vault()?;
        if self.pending.is_some() {
            return Err(SessionError::PendingProposal);
        }
        if !confirmed {
            return Err(SessionError::TrashConfirmation);
        }
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .purge_entry(id)?;
        self.dirty = true;
        Ok(())
    }

    pub fn propose(
        &mut self,
        id: u64,
        references: [&str; 3],
        length: usize,
        symbols: bool,
    ) -> Result<Zeroizing<String>> {
        let proposal = self
            .vault()?
            .propose_with_policy(id, references, length, symbols)?;
        let preview = Zeroizing::new(proposal.password().to_owned());
        self.pending = Some(proposal);
        Ok(preview)
    }

    pub fn finish(&mut self, confirmed: bool) -> Result<()> {
        let proposal = self.pending.take().ok_or(SessionError::NoProposal)?;
        if confirmed {
            self.vault
                .as_mut()
                .ok_or(SessionError::Locked)?
                .confirm(proposal)?;
            self.dirty = true;
        }
        Ok(())
    }

    pub fn history(&self, id: u64) -> Result<Vec<u64>> {
        Ok(self
            .vault()?
            .password_history(id)?
            .map(|(revision, _)| revision)
            .collect())
    }

    pub fn export_share(&self, id: u64, path: &Path) -> Result<Zeroizing<String>> {
        let code = self.vault()?.share_entry(id, path)?;
        Ok(Zeroizing::new(
            data_encoding::HEXUPPER.encode(code.as_ref()),
        ))
    }

    pub fn read_share(path: &Path, code: &str) -> Result<SharedEntry> {
        let code = code.trim();
        if code.len() != 64 {
            return Err(SessionError::ShareCode);
        }
        let normalized = Zeroizing::new(code.to_ascii_uppercase());
        let mut key = Zeroizing::new([0u8; 32]);
        data_encoding::HEXUPPER
            .decode_mut(normalized.as_bytes(), key.as_mut())
            .map_err(|_| SessionError::ShareCode)?;
        Ok(eyrax_vault::share::read(path, &key)?)
    }

    pub fn audit(&self) -> Result<Vec<AuditRow>> {
        Ok(self
            .vault()?
            .audit()
            .map(|finding| AuditRow {
                id: finding.entry_id,
                short: finding.short,
                reused: finding.reused,
                exposed: false,
            })
            .collect())
    }

    pub fn audit_exposure(&self, path: &Path) -> Result<Vec<AuditRow>> {
        let vault = self.vault()?;
        let file = std::fs::File::open(path).map_err(eyrax_vault::Error::from)?;
        Ok(vault
            .audit_exposure(std::io::BufReader::new(file))?
            .into_iter()
            .map(|id| AuditRow {
                id,
                short: false,
                reused: false,
                exposed: true,
            })
            .collect())
    }

    pub fn configure_totp(
        &mut self,
        id: u64,
        seed: &str,
        algorithm: Algorithm,
        digits: Digits,
        period: Period,
    ) -> Result<()> {
        let settings = eyrax_vault::totp::Settings::from_base32(seed, algorithm, digits)
            .map_err(eyrax_vault::Error::from)?
            .with_period(period);
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .set_totp(id, settings)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn review_totp_uri(
        &self,
        id: u64,
        uri: &str,
    ) -> Result<eyrax_vault::import::TotpUriReview> {
        if !self.summary()?.entries.iter().any(|entry| entry.id == id) {
            return Err(SessionError::InvalidTotpUri);
        }
        eyrax_vault::import::parse_totp_uri(uri)
            .map(|(_, review)| review)
            .ok_or(SessionError::InvalidTotpUri)
    }

    pub fn configure_totp_uri(&mut self, id: u64, uri: &str, confirmed: bool) -> Result<()> {
        self.review_totp_uri(id, uri)?;
        if !confirmed {
            return Err(SessionError::TotpConfirmation);
        }
        let (settings, _) =
            eyrax_vault::import::parse_totp_uri(uri).ok_or(SessionError::InvalidTotpUri)?;
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .set_totp(id, settings)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn remove_totp(&mut self, id: u64) -> Result<()> {
        self.vault
            .as_mut()
            .ok_or(SessionError::Locked)?
            .remove_totp(id)?;
        self.pending = None;
        self.dirty = true;
        Ok(())
    }

    pub fn totp_at(&self, id: u64, timestamp: u64) -> Result<eyrax_vault::totp::Code> {
        Ok(self.vault()?.totp_code(id, timestamp)?)
    }

    pub fn replace(&mut self, id: u64, password: &str) -> Result<Zeroizing<String>> {
        let proposal = self
            .vault()?
            .propose_replacement(id, Zeroizing::new(password.to_owned()))?;
        let preview = Zeroizing::new(proposal.password().to_owned());
        self.pending = Some(proposal);
        Ok(preview)
    }

    pub fn propose_history(&mut self, id: u64, revision: u64) -> Result<Zeroizing<String>> {
        let proposal = self.vault()?.propose_history(id, revision)?;
        let preview = Zeroizing::new(proposal.password().to_owned());
        self.pending = Some(proposal);
        Ok(preview)
    }
}
