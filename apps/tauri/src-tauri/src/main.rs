#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![forbid(unsafe_code)]

use eyrax_desktop_session::{
    Algorithm, AuditRow, Choice, Comparison, DeviceAccess, Digits, DownloadReport, ImportReport,
    PackageAccess, PackageTarget, Period, ResolutionReview, Session, ShareAccess, ShareTarget,
    SharedEntry, Summary, SyncAccess,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::Manager;
use zeroize::{Zeroize, ZeroizeOnDrop};

type Shared = Arc<Mutex<Session>>;
const IDLE_TIMEOUT: Duration = Duration::from_secs(300);

#[cfg(test)]
mod tests;

#[derive(Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum DesktopAction {
    StartBrowserPairing {
        extension_id: String,
        confirmed: bool,
    },
    StopBrowserPairing {},
    PendingBrowserRequest {},
    PrepareBrowserRequest {
        request_id: String,
        entry_id: u64,
    },
    CancelBrowserReview {},
    ApproveBrowserRequest {
        request_id: String,
        approval_id: String,
        confirmed: bool,
    },
    CancelBrowserRequest {
        id: String,
    },
    PrepareResolution {
        master: String,
    },
    ApplyResolution {
        id: String,
        choices: Vec<Choice>,
        confirmed: bool,
    },
    CancelResolution {
        id: String,
    },
    CompareSnapshot {
        master: String,
    },
    DownloadConflictCopy {
        origin: String,
        token: String,
        vault_id: String,
        device_id: String,
        code: String,
    },
    CreateSyncPackage {
        vault_id: String,
        device_id: String,
        confirmed: bool,
    },
    TransferSyncPackage {
        vault_id: String,
        device_id: String,
        target_device_id: String,
        code: String,
    },
    ManageDevice {
        origin: String,
        token: String,
        device_id: String,
        revoke: bool,
        confirmed: bool,
    },
    Upload {
        origin: String,
        token: String,
        vault_id: String,
        device_id: String,
        code: String,
        retry: bool,
    },
    Download {
        origin: String,
        token: String,
        vault_id: String,
        device_id: String,
        code: String,
    },
    State {},
    Activity {},
    AcknowledgePrivacy {},
    Resume {
        master: String,
    },
    Create {
        master: String,
    },
    Open {
        master: String,
    },
    Save {},
    Backup {
        recovery: String,
    },
    VerifyBackup {
        recovery: String,
    },
    RestoreBackup {
        recovery: String,
        master: String,
    },
    Lock {
        discard: bool,
    },
    List {},
    Audit {},
    AuditExposure {},
    ExportShare {
        id: u64,
    },
    ReadShare {
        code: String,
    },
    PublishRemoteShare {
        origin: String,
        token: String,
        share_id: String,
        vault_id: String,
        recipient: String,
        expires_at: String,
        code: String,
        confirmed: bool,
    },
    ReadRemoteShare {
        origin: String,
        token: String,
        share_id: String,
        code: String,
    },
    RevokeRemoteShare {
        origin: String,
        token: String,
        share_id: String,
        confirmed: bool,
    },
    ImportJson {
        master: String,
    },
    Add {
        title: String,
        user: String,
        url: String,
        password: String,
    },
    Reveal {
        id: u64,
    },
    History {
        id: u64,
    },
    ConfigureTotp {
        id: u64,
        seed: String,
        algorithm: Algorithm,
        digits: Digits,
        period: Period,
    },
    ReadTotpQr {
        id: u64,
    },
    ReviewTotpUri {
        id: u64,
        uri: String,
    },
    ConfigureTotpUri {
        id: u64,
        uri: String,
        confirmed: bool,
    },
    RemoveTotp {
        id: u64,
    },
    TotpCode {
        id: u64,
    },
    HistoryProposal {
        id: u64,
        revision: u64,
    },
    Replacement {
        id: u64,
        password: String,
    },
    Edit {
        id: u64,
        details: [String; 3],
    },
    Move {
        id: u64,
        location: [String; 3],
    },
    Remove {
        id: u64,
    },
    Restore {
        id: u64,
    },
    Propose {
        id: u64,
        references: [String; 3],
        length: usize,
        symbols: bool,
    },
    Finish {
        confirmed: bool,
    },
}

#[derive(Serialize, Zeroize, ZeroizeOnDrop)]
struct SecretOutput {
    value: String,
}

#[derive(Serialize, Zeroize, ZeroizeOnDrop)]
struct TotpOutput {
    value: String,
    expires_at: u64,
}

#[derive(Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
enum Reply {
    Accessed {
        summary: Summary,
        path: String,
        created: bool,
    },
    BrowserApproved {
        request_id: String,
    },
    BrowserOwnerReview(Box<eyrax_desktop_session::browser_requests::OwnerReview>),
    BrowserRequest(Option<eyrax_desktop_session::browser_requests::RequestView>),
    BrowserRequestCancelled {
        cancelled: bool,
    },
    BrowserPairing(SecretOutput),
    ResolutionPrepared(ResolutionReview),
    Resolved(Summary),
    Compared(Comparison),
    ConflictCopy(DownloadReport),
    PackageCreated(SecretOutput),
    DeviceManaged {
        revoked: bool,
    },
    Uploaded {
        summary: Summary,
        remote_revision: u64,
    },
    Downloaded {
        summary: Summary,
        report: DownloadReport,
    },
    Ready,
    Suspended,
    PrivacyExpired,
    Summary(Summary),
    Secret(SecretOutput),
    Locked,
    Cancelled,
    BackedUp(Summary),
    Verified,
    History(Vec<u64>),
    Totp(TotpOutput),
    TotpUriReview(eyrax_desktop_session::TotpUriReview),
    TotpQr(SecretOutput),
    Audit(Vec<AuditRow>),
    Shared(SharedEntry),
    ShareRevoked,
    SharePublished,
    Imported {
        summary: Summary,
        report: ImportReport,
    },
}

fn read_totp_qr(
    session: &Session,
    id: u64,
    path: &std::path::Path,
) -> Result<SecretOutput, String> {
    if !session
        .summary()
        .map_err(|error| error.to_string())?
        .entries
        .iter()
        .any(|entry| entry.id == id)
    {
        return Err("Selecciona una entrada activa para leer el QR.".into());
    }
    let uri = eyrax_desktop_session::qr::read_totp_png(path).map_err(|error| error.to_string())?;
    session
        .review_totp_uri(id, &uri)
        .map_err(|error| error.to_string())?;
    Ok(SecretOutput {
        value: uri.to_string(),
    })
}

fn validate_access_master(master: &str) -> Result<(), String> {
    match master.len() {
        0..16 => Err(
            "La frase maestra es demasiado corta. Usa una frase larga de varias palabras.".into(),
        ),
        16..=1024 => Ok(()),
        _ => Err("La frase maestra es demasiado larga. Acórtala antes de continuar.".into()),
    }
}

fn create_and_reopen(
    session: &mut Session,
    path: &std::path::Path,
    master: &str,
) -> Result<Summary, String> {
    validate_access_master(master)?;
    session
        .create(path, master.as_bytes())
        .map_err(|error| error.to_string())?;
    session.lock(false).map_err(|error| error.to_string())?;
    session.open(path, master.as_bytes()).map_err(|_| "El archivo se escribió, pero no se pudo verificar su reapertura. Conserva esa copia y revisa el destino.".to_owned())?;
    session.summary().map_err(|error| error.to_string())
}

#[tauri::command]
async fn dispatch(
    state: tauri::State<'_, Shared>,
    request: DesktopAction,
) -> Result<Reply, String> {
    let shared = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut session = shared.lock().map_err(|_| "Sesión no disponible.")?;
        session
            .expire_idle(Instant::now(), IDLE_TIMEOUT)
            .map_err(|error| error.to_string())?;
        if matches!(&request, DesktopAction::AcknowledgePrivacy {}) {
            session.take_privacy_expired();
            return Ok(Reply::Ready);
        }
        if session.privacy_expired() {
            return Ok(Reply::PrivacyExpired);
        }
        if session.is_suspended()
            && !matches!(&request, DesktopAction::Resume { .. } | DesktopAction::Lock { .. })
        {
            return Ok(Reply::Suspended);
        }
        if !matches!(&request, DesktopAction::State {} | DesktopAction::List {} | DesktopAction::PendingBrowserRequest {}) {
            session.record_activity(Instant::now());
        }
        let result = match &request {
            DesktopAction::ApproveBrowserRequest {request_id,approval_id,confirmed} => {
                session.approve_browser_request(request_id,approval_id,*confirmed,Instant::now()).map_err(|error|error.to_string())?;
                return Ok(Reply::BrowserApproved {request_id:request_id.clone()});
            },
            DesktopAction::PrepareBrowserRequest {request_id,entry_id} => {
                return session.prepare_browser_request(request_id,*entry_id,Instant::now()).map(|review| Reply::BrowserOwnerReview(Box::new(review))).map_err(|error|error.to_string());
            },
            DesktopAction::CancelBrowserReview {} => {session.cancel_browser_fill();return Ok(Reply::Ready);},
            DesktopAction::PendingBrowserRequest {} => {
                return session.pending_browser_request().map(Reply::BrowserRequest).map_err(|error|error.to_string());
            },
            DesktopAction::CancelBrowserRequest {id} => {
                let cancelled=session.cancel_browser_request(id).map_err(|error|error.to_string())?;
                return Ok(Reply::BrowserRequestCancelled {cancelled});
            },
            DesktopAction::StartBrowserPairing {extension_id,confirmed} => {
                let package=session.start_shared_browser_pairing(extension_id,*confirmed,Arc::downgrade(&shared)).map_err(|error|error.to_string())?;
                return Ok(Reply::BrowserPairing(SecretOutput {value:package.to_string()}));
            },
            DesktopAction::StopBrowserPairing {} => {session.stop_browser_pairing();return Ok(Reply::Ready);},
            DesktopAction::CompareSnapshot { master } | DesktopAction::PrepareResolution { master } => {
                let summary=session.summary().map_err(|error|error.to_string())?;
                if !summary.has_sync_checkpoint {return Err(eyrax_desktop_session::SessionError::NoSyncCheckpoint.to_string());}
                let Some(path)=rfd::FileDialog::new().set_title("Elegir copia cifrada para comparar sin aplicarla").add_filter("Bóveda EYRAX", &["eyrax"]).pick_file() else {return Ok(Reply::Cancelled);};
                if matches!(&request,DesktopAction::PrepareResolution {..}) {
                    return session.prepare_resolution(&path,master.as_bytes()).map(Reply::ResolutionPrepared).map_err(|error|error.to_string());
                }
                return session.compare_snapshot(&path,master.as_bytes()).map(Reply::Compared).map_err(|error|error.to_string());
            }
            DesktopAction::CreateSyncPackage { vault_id, device_id, confirmed } => {
                session.summary().map_err(|error|error.to_string())?;
                if !confirmed {return Err(eyrax_desktop_session::SessionError::NewSyncKeyConfirmation.to_string());}
                let target=PackageTarget::new(vault_id,device_id).map_err(|error|error.to_string())?;
                let Some(destination)=rfd::FileDialog::new().set_title("Crear paquete para una bóveda remota nueva").add_filter("Paquete de clave cifrada", &["eyrax-key"]).set_file_name("dispositivo.eyrax-key").save_file() else {return Ok(Reply::Cancelled);};
                let code=session.create_sync_package(&target,&destination,*confirmed).map_err(|error|error.to_string())?;
                return Ok(Reply::PackageCreated(SecretOutput {value:code.to_string()}));
            }
            DesktopAction::TransferSyncPackage { vault_id, device_id, target_device_id, code } => {
                session.summary().map_err(|error|error.to_string())?;
                let access=PackageAccess::new(vault_id,device_id,code).map_err(|error|error.to_string())?;
                let target=PackageTarget::new(vault_id,target_device_id).map_err(|error|error.to_string())?;
                let Some(source)=rfd::FileDialog::new().set_title("Paquete existente del dispositivo de origen").add_filter("Paquete de clave cifrada", &["eyrax-key"]).pick_file() else {return Ok(Reply::Cancelled);};
                let Some(destination)=rfd::FileDialog::new().set_title("Crear paquete para el dispositivo destinatario").add_filter("Paquete de clave cifrada", &["eyrax-key"]).set_file_name("destinatario.eyrax-key").save_file() else {return Ok(Reply::Cancelled);};
                let code=session.transfer_sync_package(&access,&source,&target,&destination).map_err(|error|error.to_string())?;
                return Ok(Reply::PackageCreated(SecretOutput {value:code.to_string()}));
            }
            DesktopAction::ManageDevice { origin, token, device_id, revoke, confirmed } => {
                DeviceAccess::new(origin, token, device_id).and_then(|access| access.apply(*revoke, *confirmed)).map_err(|error| error.to_string())?;
                return Ok(Reply::DeviceManaged { revoked: *revoke });
            }
            DesktopAction::Download {
                origin,
                token,
                vault_id,
                device_id,
                code,
            }
            | DesktopAction::Upload {
                origin,
                token,
                vault_id,
                device_id,
                code,
                ..
            } | DesktopAction::DownloadConflictCopy { origin, token, vault_id, device_id, code
            } => {
                let summary = session.summary().map_err(|error| error.to_string())?;
                let conflict=matches!(&request,DesktopAction::DownloadConflictCopy {..});
                if conflict && !summary.has_sync_checkpoint {return Err(eyrax_desktop_session::SessionError::NoSyncCheckpoint.to_string());}
                if summary.dirty && !conflict {
                    return Err(eyrax_desktop_session::SessionError::Unsaved.to_string());
                }
                let access = SyncAccess::new(origin, token, vault_id, device_id, code)
                    .map_err(|error| error.to_string())?;
                let Some(package) = rfd::FileDialog::new()
                    .set_title("Paquete cifrado para este dispositivo")
                    .add_filter("Clave de sincronización", &["eyrax-key"])
                    .pick_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                if let DesktopAction::Upload { retry, .. } = &request {
                    let dialog = rfd::FileDialog::new()
                        .add_filter("Operación cifrada pendiente", &["eyrax-push"]);
                    let pending = if *retry {
                        dialog
                            .set_title("Elegir la misma operación pendiente para reintentar")
                            .pick_file()
                    } else {
                        dialog
                            .set_title("Conservar operación pendiente antes de enviar")
                            .set_file_name("pendiente.eyrax-push")
                            .save_file()
                    };
                    let Some(pending) = pending else {
                        return Ok(Reply::Cancelled);
                    };
                    let Some(destination) = rfd::FileDialog::new()
                        .set_title("Guardar confirmación local en un archivo nuevo")
                        .add_filter("Bóveda EYRAX", &["eyrax"])
                        .set_file_name("sincronizada.eyrax")
                        .save_file()
                    else {
                        return Ok(Reply::Cancelled);
                    };
                    let remote_revision = session
                        .upload_transfer(&access, &package, &pending, &destination, *retry)
                        .map_err(|error| format!("Envío sin confirmación local. Si se creó un archivo pendiente, consérvalo y reintenta ese archivo antes de iniciar otro envío. {error}"))?;
                    let summary = session.summary().map_err(|error| error.to_string())?;
                    return Ok(Reply::Uploaded {
                        summary,
                        remote_revision,
                    });
                }
                let Some(destination) = rfd::FileDialog::new()
                    .set_title(if conflict {"Guardar copia remota sin cambiar la bóveda abierta"} else {"Guardar descarga en un archivo nuevo"})
                    .add_filter("Bóveda EYRAX", &["eyrax"])
                    .set_file_name(if conflict {"copia-remota.eyrax"} else {"descargada.eyrax"})
                    .save_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                if conflict {
                    let report=session.download_conflict_transfer(&access,&package,&destination).map_err(|error|error.to_string())?;
                    return Ok(Reply::ConflictCopy(report));
                }
                let report = session
                    .download_transfer(&access, &package, &destination)
                    .map_err(|error| error.to_string())?;
                let summary = session.summary().map_err(|error| error.to_string())?;
                return Ok(Reply::Downloaded { summary, report });
            }
            DesktopAction::State {} | DesktopAction::Activity {} | DesktopAction::AcknowledgePrivacy {} => {
                return Ok(Reply::Ready)
            }
            DesktopAction::Resume { master } => session.resume(master.as_bytes()),
            DesktopAction::Create { master } | DesktopAction::Open { master } => {
                validate_access_master(master)?;
                let dialog = rfd::FileDialog::new().add_filter("Bóveda EYRAX", &["eyrax"]);
                let path = if matches!(&request, DesktopAction::Create { .. }) {
                    dialog.set_title("Crear y guardar una bóveda nueva").set_file_name("boveda.eyrax").save_file()
                } else {
                    dialog.set_title("Abrir una bóveda guardada").pick_file()
                };
                let Some(path) = path else {
                    return Ok(Reply::Cancelled);
                };
                let created = matches!(&request, DesktopAction::Create { .. });
                let summary = if created {
                    create_and_reopen(&mut session, &path, master)?
                } else {
                    session.open(&path, master.as_bytes()).map_err(|error| error.to_string())?;
                    session.summary().map_err(|error| error.to_string())?
                };
                return Ok(Reply::Accessed { summary, path: path.to_string_lossy().into_owned(), created });
            }
            DesktopAction::Save {} => {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("Bóveda EYRAX", &["eyrax"])
                    .set_file_name("copia.eyrax")
                    .save_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                session.save(&path)
            }
            DesktopAction::Backup { recovery } => {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("Respaldo EYRAX", &["eyrax"])
                    .set_file_name("respaldo.eyrax")
                    .save_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                session
                    .export_backup(&path, recovery.as_bytes())
                    .map_err(|error| error.to_string())?;
                return session
                    .summary()
                    .map(Reply::BackedUp)
                    .map_err(|error| error.to_string());
            }
            DesktopAction::ApplyResolution { id,choices,confirmed } => {
                session.validate_resolution(id,choices,*confirmed).map_err(|error|error.to_string())?;
                let Some(backup)=rfd::FileDialog::new().set_title("Guardar respaldo cifrado de la sesión actual antes de resolver").add_filter("Bóveda EYRAX", &["eyrax"]).set_file_name("respaldo-previo.eyrax").save_file() else {return Ok(Reply::Cancelled);};
                let Some(destination)=rfd::FileDialog::new().set_title("Guardar resultado de resolución en otro archivo nuevo").add_filter("Bóveda EYRAX", &["eyrax"]).set_file_name("resuelta.eyrax").save_file() else {return Ok(Reply::Cancelled);};
                session.apply_resolution(id,choices,*confirmed,&backup,&destination).map_err(|error|format!("No se adoptó el resultado. Conserva cualquier respaldo creado y elige destinos nuevos al reintentar. {error}"))?;
                return session.summary().map(Reply::Resolved).map_err(|error|error.to_string());
            }
            DesktopAction::CancelResolution { id } => {session.cancel_resolution(id);return Ok(Reply::Ready);}
            DesktopAction::VerifyBackup { recovery } => {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("Respaldo EYRAX", &["eyrax"])
                    .pick_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                Session::verify_backup(&path, recovery.as_bytes())
                    .map_err(|error| error.to_string())?;
                return Ok(Reply::Verified);
            }
            DesktopAction::RestoreBackup { recovery, master } => {
                if session.summary().is_ok() {
                    return Err(eyrax_desktop_session::SessionError::AlreadyOpen.to_string());
                }
                let Some(source) = rfd::FileDialog::new()
                    .set_title("Elige el respaldo cifrado")
                    .add_filter("Respaldo EYRAX", &["eyrax"])
                    .pick_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                let Some(destination) = rfd::FileDialog::new()
                    .set_title("Guardar la bóveda restaurada en un archivo nuevo")
                    .add_filter("Bóveda EYRAX", &["eyrax"])
                    .set_file_name("restaurada.eyrax")
                    .save_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                session.restore_backup(
                    &source,
                    &destination,
                    recovery.as_bytes(),
                    master.as_bytes(),
                )
            }
            DesktopAction::Lock { discard } => {
                session.lock(*discard).map_err(|error| error.to_string())?;
                return Ok(Reply::Locked);
            }
            DesktopAction::List {} => Ok(()),
            DesktopAction::ImportJson { master } => {
                if session.summary().is_ok_and(|summary| summary.dirty) {
                    return Err(eyrax_desktop_session::SessionError::Unsaved.to_string());
                }
                let Some(source) = rfd::FileDialog::new()
                    .set_title("Exportación JSON personal sin cifrar")
                    .add_filter("Exportación JSON", &["json"])
                    .pick_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                let Some(destination) = rfd::FileDialog::new()
                    .set_title("Crear bóveda importada en un archivo nuevo")
                    .add_filter("Bóveda EYRAX", &["eyrax"])
                    .set_file_name("importada.eyrax")
                    .save_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                let report = session
                    .import_json(&source, &destination, master.as_bytes())
                    .map_err(|error| error.to_string())?;
                let summary = session.summary().map_err(|error| error.to_string())?;
                return Ok(Reply::Imported { summary, report });
            }
            DesktopAction::ExportShare { id } => {
                session.summary().map_err(|error| error.to_string())?;
                let Some(path) = rfd::FileDialog::new()
                    .set_title("Guardar copia de una entrada")
                    .add_filter("Entrada compartida EYRAX", &["eyrax-share"])
                    .set_file_name("entrada.eyrax-share")
                    .save_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                return session
                    .export_share(*id, &path)
                    .map(|code| {
                        Reply::Secret(SecretOutput {
                            value: code.to_string(),
                        })
                    })
                    .map_err(|error| error.to_string());
            }
            DesktopAction::PublishRemoteShare { origin, token, share_id, vault_id, recipient, expires_at, code, confirmed } => {
                if !confirmed { return Err(eyrax_desktop_session::SessionError::ConfirmationRequired.to_string()); }
                let access = ShareAccess::new(origin,token,share_id).map_err(|error|error.to_string())?;
                let target = ShareTarget::new(vault_id,recipient,expires_at).map_err(|error|error.to_string())?;
                let Some(path) = rfd::FileDialog::new()
                    .set_title("Elegir la copia cifrada que se publicará")
                    .add_filter("Entrada compartida EYRAX", &["eyrax-share"])
                    .pick_file() else { return Ok(Reply::Cancelled); };
                return access.publish_file(&target,&path,code,true)
                    .map(|()|Reply::SharePublished).map_err(|error|error.to_string());
            }
            DesktopAction::ReadRemoteShare { origin, token, share_id, code } => {
                return ShareAccess::new(origin, token, share_id)
                    .and_then(|access| access.read(code))
                    .map(Reply::Shared)
                    .map_err(|error| error.to_string());
            }
            DesktopAction::RevokeRemoteShare { origin, token, share_id, confirmed } => {
                return ShareAccess::new(origin, token, share_id)
                    .and_then(|access| access.revoke(*confirmed))
                    .map(|()| Reply::ShareRevoked)
                    .map_err(|error| error.to_string());
            }
            DesktopAction::ReadShare { code } => {
                let Some(path) = rfd::FileDialog::new()
                    .set_title("Abrir copia compartida de solo lectura")
                    .add_filter("Entrada compartida EYRAX", &["eyrax-share"])
                    .pick_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                return Session::read_share(&path, code)
                    .map(Reply::Shared)
                    .map_err(|error| error.to_string());
            }
            DesktopAction::Audit {} => {
                return session
                    .audit()
                    .map(Reply::Audit)
                    .map_err(|error| error.to_string())
            }
            DesktopAction::AuditExposure {} => {
                session.summary().map_err(|error| error.to_string())?;
                let Some(path) = rfd::FileDialog::new()
                    .set_title("Catálogo local SHA-1:conteo")
                    .add_filter("Catálogo de exposición", &["txt"])
                    .pick_file()
                else {
                    return Ok(Reply::Cancelled);
                };
                return session
                    .audit_exposure(&path)
                    .map(Reply::Audit)
                    .map_err(|error| error.to_string());
            }
            DesktopAction::ConfigureTotp {
                id,
                seed,
                algorithm,
                digits,
                period,
            } => session.configure_totp(*id, seed, *algorithm, *digits, *period),
            DesktopAction::ReadTotpQr { id } => {
                if !session.summary().map_err(|error| error.to_string())?.entries.iter().any(|entry| entry.id == *id) {
                    return Err("Selecciona una entrada activa para leer el QR.".into());
                }
                let Some(path) = rfd::FileDialog::new().set_title("Leer un QR TOTP desde PNG").add_filter("Imagen PNG", &["png"]).pick_file() else { return Ok(Reply::Cancelled); };
                return read_totp_qr(&session, *id, &path).map(Reply::TotpQr);
            }
            DesktopAction::ReviewTotpUri { id, uri } => {
                return session.review_totp_uri(*id, uri).map(Reply::TotpUriReview).map_err(|error| error.to_string());
            }
            DesktopAction::ConfigureTotpUri { id, uri, confirmed } => session.configure_totp_uri(*id, uri, *confirmed),
            DesktopAction::RemoveTotp { id } => session.remove_totp(*id),
            DesktopAction::TotpCode { id } => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|_| "No se pudo leer el reloj del equipo.")?
                    .as_secs();
                let code = session
                    .totp_at(*id, now)
                    .map_err(|error| error.to_string())?;
                let expires_at = now
                    .checked_add(code.seconds_remaining)
                    .ok_or("El reloj está fuera de rango.")?;
                return Ok(Reply::Totp(TotpOutput {
                    value: code.value.to_string(),
                    expires_at,
                }));
            }
            DesktopAction::History { id } => {
                return session
                    .history(*id)
                    .map(Reply::History)
                    .map_err(|error| error.to_string())
            }
            DesktopAction::HistoryProposal { id, revision } => {
                return session
                    .propose_history(*id, *revision)
                    .map(|secret| {
                        Reply::Secret(SecretOutput {
                            value: secret.to_string(),
                        })
                    })
                    .map_err(|error| error.to_string())
            }
            DesktopAction::Replacement { id, password } => {
                return session
                    .replace(*id, password)
                    .map(|secret| {
                        Reply::Secret(SecretOutput {
                            value: secret.to_string(),
                        })
                    })
                    .map_err(|error| error.to_string())
            }
            DesktopAction::Edit { id, details } => {
                session.edit(*id, details.each_ref().map(String::as_str))
            }
            DesktopAction::Move { id, location } => {
                session.move_entry(*id, location.each_ref().map(String::as_str))
            }
            DesktopAction::Remove { id } => session.remove(*id),
            DesktopAction::Restore { id } => session.restore(*id),
            DesktopAction::Add {
                title,
                user,
                url,
                password,
            } => session.add_login(title, user, url, password).map(|_| ()),
            DesktopAction::Reveal { id } => {
                return session
                    .reveal(*id)
                    .map(|secret| {
                        Reply::Secret(SecretOutput {
                            value: secret.to_string(),
                        })
                    })
                    .map_err(|error| error.to_string())
            }
            DesktopAction::Propose {
                id,
                references,
                length,
                symbols,
            } => {
                return session
                    .propose(
                        *id,
                        references.each_ref().map(String::as_str),
                        *length,
                        *symbols,
                    )
                    .map(|secret| {
                        Reply::Secret(SecretOutput {
                            value: secret.to_string(),
                        })
                    })
                    .map_err(|error| error.to_string())
            }
            DesktopAction::Finish { confirmed } => session.finish(*confirmed),
        };
        result.map_err(|error| error.to_string())?;
        session
            .summary()
            .map(Reply::Summary)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "No se pudo completar la operación.".to_owned())?
}

fn main() {
    tauri::Builder::default()
        .manage(Arc::new(Mutex::new(Session::default())))
        .setup(|app| {
            let shared = Arc::downgrade(app.state::<Shared>().inner());
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(1));
                let Some(shared) = shared.upgrade() else {
                    break;
                };
                if let Ok(mut session) = shared.try_lock() {
                    // A native operation holds the same lock; retry after it finishes.
                    let _ = session.expire_idle(Instant::now(), IDLE_TIMEOUT);
                };
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![dispatch])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let shared = window.state::<Shared>();
                let Ok(mut session) = shared.try_lock() else {
                    api.prevent_close();
                    return;
                };
                if session.has_unsaved_changes() {
                    let discard = rfd::MessageDialog::new()
                        .set_title("Cambios sin guardar")
                        .set_description("¿Cerrar y descartar los cambios sin guardar?")
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show();
                    if discard != rfd::MessageDialogResult::Yes {
                        api.prevent_close();
                        return;
                    }
                }
                let _ = session.lock(true);
            }
        })
        .run(tauri::generate_context!())
        .expect("No se pudo iniciar EYRAX");
}
