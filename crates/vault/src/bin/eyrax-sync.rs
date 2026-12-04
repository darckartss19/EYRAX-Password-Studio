use eyrax_vault::{
    sync_envelope::OperationContext,
    sync_http::{DownloadError, PreparedPush, SyncClient},
    sync_transfer, Vault,
};
use std::{
    io::{self, BufRead, Read},
    path::Path,
};
use zeroize::Zeroizing;

fn main() -> std::process::ExitCode {
    if let Err(error) = run() {
        let code = match error.downcast_ref::<DownloadError>() {
            Some(DownloadError::Status(409)) => 10,
            Some(DownloadError::Status(401 | 403)) => 11,
            Some(DownloadError::Status(404)) => 14,
            Some(DownloadError::Transport) => 12,
            Some(DownloadError::Vault(eyrax_vault::Error::Stale)) => 13,
            _ => 1,
        };
        eprintln!("{error}");
        return std::process::ExitCode::from(code);
    }
    std::process::ExitCode::SUCCESS
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [action, origin, id, source, vault_id, recipient, entry, expiry] = args.as_slice() {
        if action == "publicar-compartida" {
            let client = connect(origin.to_str().ok_or("Origen inválido")?)?;
            let mut input = io::stdin().lock();
            let master = read_line(&mut input, 1024)?;
            let token = read_line(&mut input, 16384)?;
            let vault = Vault::open(Path::new(source), master.as_bytes())?;
            let (code, envelope) =
                vault.seal_shared_entry(entry.to_str().ok_or("Entrada inválida")?.parse()?)?;
            client.publish_share(
                &token,
                parse_id(id)?,
                parse_id(vault_id)?,
                parse_id(recipient)?,
                &envelope,
                expiry.to_str().ok_or("Vencimiento inválido")?,
            )?;
            let code = Zeroizing::new(data_encoding::HEXLOWER.encode(code.as_ref()));
            println!("{}", code.as_str());
            return Ok(());
        }
    }
    if let [action, origin, id] = args.as_slice() {
        if action == "revocar-compartida" {
            let client = connect(origin.to_str().ok_or("Origen inválido")?)?;
            let token = read_line(&mut io::stdin().lock(), 16384)?;
            client.revoke_share(&token, parse_id(id)?)?;
            return Ok(());
        }
        if action == "leer-compartida" {
            let client = connect(origin.to_str().ok_or("Origen inválido")?)?;
            let mut input = io::stdin().lock();
            let token = read_line(&mut input, 16384)?;
            let code = read_key(&mut input)?;
            let entry = client.read_share(&token, parse_id(id)?, &code)?;
            serde_json::to_writer(io::stdout().lock(), &entry)?;
            println!();
            return Ok(());
        }
    }
    if let [action, path, vault, device] = args.as_slice() {
        if action == "exportar-clave" {
            let key = read_key(&mut io::stdin().lock())?;
            let code =
                sync_transfer::export(Path::new(path), parse_id(vault)?, parse_id(device)?, &key)?;
            let mut encoded = Zeroizing::new([0; 64]);
            data_encoding::HEXLOWER.encode_mut(code.as_ref(), encoded.as_mut());
            println!("{}", std::str::from_utf8(encoded.as_ref())?);
            return Ok(());
        }
    }
    if let [action, origin, device] = args.as_slice() {
        if action == "autorizar" || action == "revocar" {
            let client = connect(origin.to_str().ok_or("Origen inválido")?)?;
            let device = parse_id(device)?;
            let token = read_line(&mut io::stdin().lock(), 16384)?;
            if action == "autorizar" {
                client.register_device(&token, device)?;
                println!("Dispositivo autorizado.");
            } else {
                client.revoke_device(&token, device)?;
                println!("Dispositivo revocado.");
            }
            return Ok(());
        }
    }
    let [action, origin, source, destination, ids @ ..] = args.as_slice() else {
        return Err("Uso: eyrax-sync descargar ORIGEN BÓVEDA DESTINO UUID_BÓVEDA | copia-remota ORIGEN BÓVEDA DESTINO | enviar ORIGEN BÓVEDA DESTINO UUID_BÓVEDA UUID_DISPOSITIVO UUID_OPERACIÓN ARCHIVO_PENDIENTE".into());
    };
    let origin = origin.to_str().ok_or("Origen inválido")?;
    let client = connect(origin)?;
    let source = Path::new(source);
    let destination = Path::new(destination);
    let input = io::stdin();
    let mut input = input.lock();
    let master = read_line(&mut input, 1024)?;
    let token = read_line(&mut input, 16384)?;
    let secret = read_key(&mut input)?;
    let key = match (action.to_str(), ids) {
        (
            Some("descargar-transferencia" | "copia-remota-transferencia"),
            [vault_id, device_id, package],
        ) => sync_transfer::import(
            Path::new(package),
            parse_id(vault_id)?,
            parse_id(device_id)?,
            &secret,
        )?,
        (Some("enviar-transferencia"), [vault_id, device_id, _, _, package]) => {
            sync_transfer::import(
                Path::new(package),
                parse_id(vault_id)?,
                parse_id(device_id)?,
                &secret,
            )?
        }
        _ => secret,
    };
    let mut vault = Vault::open(source, master.as_bytes())?;
    match (action.to_str(), ids) {
        (Some("descargar"), [vault_id]) | (Some("descargar-transferencia"), [vault_id, _, _]) => {
            let previous = vault
                .sync_checkpoint()
                .map_or(0, |saved| saved.remote_revision);
            let (revision, more) =
                client.pull_latest(&mut vault, &token, &key, parse_id(vault_id)?, destination)?;
            println!("{}", download_message(previous, revision, more));
        }
        (Some("copia-remota"), []) | (Some("copia-remota-transferencia"), [_, _, _]) => {
            if let [vault_id, _, _] = ids {
                if vault.sync_checkpoint().map(|saved| saved.vault_id) != Some(parse_id(vault_id)?)
                {
                    return Err(DownloadError::Vault(eyrax_vault::Error::Stale).into());
                }
            }
            let (revision, more) =
                client.download_latest_conflict_copy(&vault, &token, &key, destination)?;
            println!("Revisión remota: {revision}. Más páginas: {more}.");
        }
        (Some("enviar"), [vault_id, device_id, operation_id, pending])
        | (Some("enviar-transferencia"), [vault_id, device_id, operation_id, pending, _]) => {
            let context = OperationContext {
                vault_id: parse_id(vault_id)?,
                device_id: parse_id(device_id)?,
                operation_id: parse_id(operation_id)?,
                base_revision: vault
                    .sync_checkpoint()
                    .map_or(0, |saved| saved.remote_revision),
            };
            let pending = Path::new(pending);
            let prepared = match PreparedPush::reopen(pending, &key, &context) {
                Ok(prepared) => prepared,
                Err(eyrax_vault::Error::Storage(error))
                    if error.kind() == io::ErrorKind::NotFound =>
                {
                    let prepared = PreparedPush::new(&vault, &key, &context)?;
                    prepared.save_new(pending)?;
                    prepared
                }
                Err(error) => return Err(error.into()),
            };
            let revision =
                client.push_and_save(&mut vault, &token, &key, &prepared, destination)?;
            println!("Revisión remota confirmada: {revision}.");
        }
        _ => return Err("Acción o argumentos inválidos".into()),
    }
    Ok(())
}

fn download_message(previous: u64, revision: u64, more: bool) -> String {
    let status = if more {
        "Quedan revisiones pendientes. Vuelve a pulsar Descargar."
    } else if previous == revision {
        "La bóveda ya está al día."
    } else {
        "Descarga completada."
    };
    format!("Revisión remota: {revision}. {status}")
}

#[cfg(test)]
#[test]
fn download_message_distinguishes_completion_from_pending_revisions() {
    assert!(download_message(4, 4, false).contains("ya está al día"));
    assert!(download_message(3, 4, false).contains("Descarga completada"));
    assert!(download_message(3, 4, true).contains("revisiones pendientes"));
}

fn read_key(input: &mut impl BufRead) -> Result<Zeroizing<[u8; 32]>, &'static str> {
    let encoded = read_line(input, 64)?;
    if encoded.len() != 64 {
        return Err("Se requieren 64 caracteres hexadecimales");
    }
    let mut key = Zeroizing::new([0; 32]);
    data_encoding::HEXLOWER
        .decode_mut(encoded.as_bytes(), key.as_mut())
        .map_err(|_| "Entrada hexadecimal inválida")?;
    Ok(key)
}

fn connect(origin: &str) -> Result<SyncClient, Box<dyn std::error::Error>> {
    let client = SyncClient::new(origin)?;
    #[cfg(feature = "sync-local-test")]
    let client = match std::env::var("EYRAX_SYNC_TEST_CERT") {
        Ok(encoded) => client
            .with_local_test_certificate(&data_encoding::BASE64.decode(encoded.as_bytes())?)?,
        Err(std::env::VarError::NotPresent) => client,
        Err(error) => return Err(error.into()),
    };
    Ok(client)
}

fn read_line(input: &mut impl BufRead, max: usize) -> Result<Zeroizing<String>, &'static str> {
    let mut value = Zeroizing::new(String::new());
    let read = input
        .take((max + 2) as u64)
        .read_line(&mut value)
        .map_err(|_| "Entrada inválida")?;
    if read == 0 || !value.ends_with('\n') {
        return Err("Falta un campo de entrada o excede el límite");
    }
    value.pop();
    if value.ends_with('\r') {
        value.pop();
    }
    if value.is_empty() || value.len() > max {
        return Err("Campo de entrada vacío o demasiado largo");
    }
    Ok(value)
}

fn parse_id(value: &std::ffi::OsStr) -> Result<[u8; 16], &'static str> {
    let value = value.to_str().ok_or("UUID inválido")?;
    if value.len() != 36
        || value.bytes().enumerate().any(|(i, byte)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                byte != b'-'
            } else {
                !byte.is_ascii_hexdigit()
            }
        })
    {
        return Err("UUID inválido");
    }
    data_encoding::HEXLOWER
        .decode(value.replace('-', "").to_ascii_lowercase().as_bytes())
        .map_err(|_| "UUID inválido")?
        .try_into()
        .map_err(|_| "UUID inválido")
}
