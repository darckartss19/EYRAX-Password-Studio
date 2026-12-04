use eyrax_vault::totp::{generate, Algorithm, Digits, Period, Settings};
use eyrax_vault::Vault;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    io::{self, BufRead, Read},
    path::Path,
};
use zeroize::Zeroizing;

const DEMO_MASTER: &[u8] = b"eyrax-public-demo-only-2026";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (private, paths) = match args.as_slice() {
        [mode, paths @ ..] if mode == "--privada" => (true, paths),
        paths => (false, paths),
    };
    let (source, target) = match paths {
        [target] => (None, Path::new(target)),
        [source, target] => (Some(Path::new(source)), Path::new(target)),
        _ => return Err("Uso: eyrax-local [--privada] [origen.eyrax] destino-nuevo.eyrax".into()),
    };
    let mut input = io::stdin().lock();
    let mut master = Zeroizing::new(String::new());
    if private {
        (&mut input).take(1026).read_line(&mut master)?;
        if !master.ends_with('\n') {
            return Err("Falta la frase maestra o excede el límite.".into());
        }
        master.pop();
        if master.ends_with('\r') {
            master.pop();
        }
        if master.as_bytes() == DEMO_MASTER {
            return Err("Usa una frase maestra distinta de la clave pública de la demo.".into());
        }
    }
    let mut vault = match (private, source) {
        (true, Some(path)) => Vault::open(path, master.as_bytes())?,
        (true, None) => Vault::empty(master.as_bytes())?,
        (false, Some(path)) => Vault::open(path, DEMO_MASTER)?,
        (false, None) => Vault::demo(DEMO_MASTER)?,
    };
    drop(master);
    if private {
        println!("Bóveda con frase maestra de prueba. Usa únicamente datos ficticios.");
    } else {
        println!("Bóveda de demostración. Usa únicamente datos ficticios.");
    }
    println!(
        "Comandos: lista | nueva | mover ID | borrar ID | proponer ID | auditar | totp-demo | guardar | salir"
    );
    let mut lines = input.lines();
    while let Some(line) = lines.next().transpose()? {
        let mut words = line.split_whitespace();
        let (Some(command), id, None) = (words.next(), words.next(), words.next()) else {
            continue;
        };
        if id.is_none() {
            match command {
                "alta" if private => {
                    println!("Escribe título, usuario, URL y contraseña ficticios.");
                    let mut fields = Zeroizing::new(Vec::with_capacity(4));
                    for _ in 0..4 {
                        let Some(field) = lines.next().transpose()? else {
                            return Ok(());
                        };
                        fields.push(field);
                    }
                    match vault.add_login(&fields[0], &fields[1], &fields[2], &fields[3]) {
                        Ok(id) => println!("Entrada ficticia {id} creada."),
                        Err(error) => println!("{error}"),
                    }
                }
                "totp-demo" => {
                    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
                    let code =
                        generate(b"12345678901234567890", now, Algorithm::Sha1, Digits::Six)?;
                    println!(
                        "Código TOTP ficticio: {} ({} s)",
                        code.value.as_str(),
                        code.seconds_remaining
                    );
                }
                "auditar" => {
                    let findings: Vec<_> = vault.audit().collect();
                    println!("Hallazgos: {}", findings.len());
                    for finding in findings {
                        let reason = match (finding.short, finding.reused) {
                            (true, true) => "corta y reutilizada",
                            (true, false) => "corta",
                            _ => "reutilizada",
                        };
                        println!("Entrada {}: contraseña {reason}", finding.entry_id);
                    }
                }
                "auditar-exposicion" if private => {
                    println!("Escribe la ruta del catálogo local.");
                    let Some(path) = lines.next().transpose()? else {
                        break;
                    };
                    let matches = std::fs::File::open(path)
                        .map_err(eyrax_vault::Error::from)
                        .and_then(|file| vault.audit_exposure(io::BufReader::new(file)));
                    match matches {
                        Ok(ids) => {
                            println!("Coincidencias: {}", ids.len());
                            for id in ids {
                                println!("Entrada {id}: coincide con el catálogo.");
                            }
                        }
                        Err(_) => println!("No se pudo leer un catálogo SHA-1 válido."),
                    }
                }
                "papelera" => {
                    println!("Papelera revisión {}", vault.revision());
                    for (id, entry) in vault.trash() {
                        println!("{id}: {}", entry.title);
                    }
                }
                "lista" => {
                    println!("Revisión {}", vault.revision());
                    for (id, entry) in vault.entries() {
                        println!(
                            "{id}: {} / {} / {} — {}",
                            entry.category, entry.group, entry.subgroup, entry.title
                        );
                    }
                }
                "nueva" => match vault.add_synthetic() {
                    Ok(id) => println!("Entrada ficticia {id} creada."),
                    Err(error) => println!("{error}"),
                },
                "guardar" | "guardar-en" => {
                    let path;
                    let destination = if command == "guardar-en" {
                        println!("Escribe la ruta del nuevo archivo.");
                        let Some(value) = lines.next().transpose()? else {
                            break;
                        };
                        path = value;
                        Path::new(&path)
                    } else {
                        target
                    };
                    match vault.save_new(destination) {
                        Ok(()) => {
                            println!(
                                "Revisión {} guardada en {}",
                                vault.revision(),
                                destination.display()
                            );
                            return Ok(());
                        }
                        Err(error) => println!("{error}"),
                    }
                }
                "salir" => break,
                _ => println!("Comando desconocido o falta el ID."),
            }
            continue;
        }
        let Some(id) = id.and_then(|value| value.parse::<u64>().ok()) else {
            println!("El ID debe ser un número de la lista.");
            continue;
        };
        let result = match command {
            "politica" if private => match vault.generator_policy(id) {
                Ok(policy) => {
                    println!("Política: {}", serde_json::to_string(&policy)?);
                    continue;
                }
                Err(error) => Err(error),
            },
            "historial" if private => match vault.password_history(id) {
                Ok(history) => {
                    println!(
                        "Historial: {}",
                        serde_json::to_string(
                            &history.map(|(revision, _)| revision).collect::<Vec<_>>()
                        )?
                    );
                    continue;
                }
                Err(error) => Err(error),
            },
            "proponer-historial" if private => {
                println!("Escribe la revisión histórica.");
                let Some(revision) = lines.next().transpose()? else {
                    break;
                };
                let proposal = revision
                    .parse::<u64>()
                    .map_err(|_| eyrax_vault::Error::Format)
                    .and_then(|revision| vault.propose_history(id, revision));
                match proposal {
                    Ok(proposal) => {
                        println!("Propuesta ficticia: {}", proposal.password());
                        println!("Escribe CONFIRMAR para simular el cambio externo.");
                        if lines
                            .next()
                            .transpose()?
                            .is_some_and(|answer| answer == "CONFIRMAR")
                        {
                            vault.confirm(proposal)
                        } else {
                            println!("Propuesta descartada.");
                            continue;
                        }
                    }
                    Err(error) => Err(error),
                }
            }
            "reemplazar" if private => {
                println!("Escribe la nueva contraseña ficticia.");
                let Some(password) = lines.next().transpose()? else {
                    break;
                };
                match vault.propose_replacement(id, Zeroizing::new(password)) {
                    Ok(proposal) => {
                        println!("Escribe CONFIRMAR para simular el cambio externo.");
                        if lines
                            .next()
                            .transpose()?
                            .is_some_and(|answer| answer == "CONFIRMAR")
                        {
                            vault.confirm(proposal)
                        } else {
                            println!("Propuesta descartada.");
                            continue;
                        }
                    }
                    Err(error) => Err(error),
                }
            }
            "editar" if private => {
                println!("Escribe título, usuario y URL ficticios.");
                let (Some(title), Some(user), Some(url)) = (
                    lines.next().transpose()?,
                    lines.next().transpose()?,
                    lines.next().transpose()?,
                ) else {
                    break;
                };
                vault.edit_login_details(id, [&title, &user, &url])
            }
            "detalles" | "consultar" if private => {
                if let Some((_, entry)) = vault.entries().find(|(entry_id, _)| *entry_id == id) {
                    let fields = [
                        entry.title.as_str(),
                        entry.username.as_str(),
                        entry.url.as_str(),
                        entry.password(),
                    ];
                    let count = if command == "detalles" { 3 } else { 4 };
                    print!("Credencial: ");
                    serde_json::to_writer(io::stdout().lock(), &fields[..count])?;
                    println!();
                } else {
                    println!("No existe la entrada seleccionada.");
                }
                continue;
            }
            "totp-perfil" => {
                println!("Escribe el perfil y la semilla Base32 ficticia.");
                let Some(profile) = lines.next().transpose()? else {
                    break;
                };
                let Some(seed) = lines.next().transpose()? else {
                    break;
                };
                let seed = zeroize::Zeroizing::new(seed);
                let fields: Vec<_> = profile.split_whitespace().collect();
                let [algorithm, digits, period] = fields.as_slice() else {
                    println!("Perfil TOTP inválido.");
                    continue;
                };
                let (algorithm, digits, period) = match (*algorithm, *digits, *period) {
                    (
                        a @ ("sha1" | "sha256" | "sha512"),
                        d @ ("6" | "8"),
                        p @ ("15" | "30" | "60"),
                    ) => (
                        match a {
                            "sha256" => Algorithm::Sha256,
                            "sha512" => Algorithm::Sha512,
                            _ => Algorithm::Sha1,
                        },
                        if d == "8" { Digits::Eight } else { Digits::Six },
                        match p {
                            "15" => Period::Seconds15,
                            "60" => Period::Seconds60,
                            _ => Period::Seconds30,
                        },
                    ),
                    _ => {
                        println!("Perfil TOTP inválido.");
                        continue;
                    }
                };
                Settings::from_base32(seed.trim(), algorithm, digits)
                    .map(|settings| settings.with_period(period))
                    .map_err(eyrax_vault::Error::from)
                    .and_then(|settings| vault.set_totp(id, settings))
            }
            "totp-quitar" => vault.remove_totp(id),
            "totp-semilla" | "totp-sha1-8" | "totp-sha256-6" | "totp-sha256-8"
            | "totp-sha512-6" | "totp-sha512-8" => {
                let (algorithm, digits) = match command {
                    "totp-sha1-8" => (Algorithm::Sha1, Digits::Eight),
                    "totp-sha256-6" => (Algorithm::Sha256, Digits::Six),
                    "totp-sha256-8" => (Algorithm::Sha256, Digits::Eight),
                    "totp-sha512-6" => (Algorithm::Sha512, Digits::Six),
                    "totp-sha512-8" => (Algorithm::Sha512, Digits::Eight),
                    _ => (Algorithm::Sha1, Digits::Six),
                };
                println!("Escribe la semilla Base32 ficticia.");
                let Some(seed) = lines.next().transpose()? else {
                    break;
                };
                let seed = zeroize::Zeroizing::new(seed);
                Settings::from_base32(seed.trim(), algorithm, digits)
                    .map_err(eyrax_vault::Error::from)
                    .and_then(|settings| vault.set_totp(id, settings))
            }
            "totp-config" => vault.set_totp(
                id,
                Settings::new(b"12345678901234567890", Algorithm::Sha1, Digits::Six)?,
            ),
            "totp" => {
                let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
                match vault.totp_code(id, now) {
                    Ok(code) => println!(
                        "Código TOTP ficticio: {} ({} s)",
                        code.value.as_str(),
                        code.seconds_remaining
                    ),
                    Err(error) => println!("{error}"),
                }
                continue;
            }
            "mover" | "proponer" | "proponer-politica" => {
                let (length, symbols) = if command == "proponer-politica" {
                    println!("Escribe longitud y alfanumérica o símbolos.");
                    let Some(policy) = lines.next().transpose()? else {
                        break;
                    };
                    let values: Vec<_> = policy.split_whitespace().collect();
                    match values.as_slice() {
                        [size, mode @ ("alfanumérica" | "símbolos")] => {
                            match size.parse::<usize>() {
                                Ok(length @ 20..=64) => (length, *mode == "símbolos"),
                                _ => {
                                    println!("Usa una longitud entre 20 y 64.");
                                    continue;
                                }
                            }
                        }
                        _ => {
                            println!("Política inválida.");
                            continue;
                        }
                    }
                } else {
                    match vault.generator_policy(id) {
                        Ok(policy) => (policy.length, policy.symbols),
                        Err(error) => {
                            println!("{error}");
                            continue;
                        }
                    }
                };
                println!(
                    "{}",
                    if command == "mover" {
                        "Escribe categoría, grupo y subgrupo en tres líneas."
                    } else {
                        "Escribe tres referencias ficticias, una por línea."
                    }
                );
                let (Some(a), Some(b), Some(c)) = (
                    lines.next().transpose()?,
                    lines.next().transpose()?,
                    lines.next().transpose()?,
                ) else {
                    break;
                };
                if command == "mover" {
                    vault.move_entry(id, [&a, &b, &c])
                } else {
                    match vault.propose_with_policy(id, [&a, &b, &c], length, symbols) {
                        Ok(proposal) => {
                            println!("Propuesta ficticia: {}", proposal.password());
                            println!("Escribe CONFIRMAR para simular el cambio externo.");
                            if lines
                                .next()
                                .transpose()?
                                .is_some_and(|answer| answer.trim() == "CONFIRMAR")
                            {
                                vault.confirm(proposal)
                            } else {
                                println!("Propuesta descartada.");
                                continue;
                            }
                        }
                        Err(error) => Err(error),
                    }
                }
            }
            "borrar" => {
                println!("Escribe BORRAR para enviar la entrada {id} a la papelera cifrada.");
                if lines
                    .next()
                    .transpose()?
                    .is_some_and(|answer| answer.trim() == "BORRAR")
                {
                    vault.remove_entry(id)
                } else {
                    println!("Borrado cancelado.");
                    continue;
                }
            }
            "restaurar" => vault.restore_entry(id),
            "purgar" => {
                println!("Escribe PURGAR para eliminar de esta revisión. Las copias anteriores pueden conservar la entrada.");
                if lines
                    .next()
                    .transpose()?
                    .is_some_and(|answer| answer == "PURGAR")
                {
                    vault.purge_entry(id)
                } else {
                    println!("Borrado cancelado.");
                    continue;
                }
            }
            _ => {
                println!("Comando desconocido.");
                continue;
            }
        };
        match result {
            Ok(()) => println!(
                "Revisión {} en memoria. Escribe guardar para conservarla.",
                vault.revision()
            ),
            Err(error) => println!("{error}"),
        }
    }
    println!("Sesión cerrada sin guardar cambios.");
    Ok(())
}
