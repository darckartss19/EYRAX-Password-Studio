use eyrax_vault::Vault;
use std::{
    io::{self, BufRead, Read},
    path::Path,
};
use zeroize::Zeroizing;

const DEMO_MASTER: &[u8] = b"eyrax-public-demo-only-2026";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [action, source] = args.as_slice() {
        if action == "verificar" {
            let phrase = read_phrase(&mut io::stdin().lock())?;
            if phrase.as_bytes() == DEMO_MASTER {
                return Err("Usa una clave distinta de la clave pública de la demo.".into());
            }
            Vault::open(Path::new(source), phrase.as_bytes())?;
            println!("Archivo autenticado.");
            return Ok(());
        }
    }
    let [action, source, destination] = args.as_slice() else {
        return Err(
            "Uso: eyrax-recovery verificar ARCHIVO | <respaldar|restaurar> ORIGEN DESTINO".into(),
        );
    };
    let private = action == "respaldar-privada" || action == "restaurar-privada";
    if !private && action != "respaldar" && action != "restaurar" {
        return Err("Indica respaldar o restaurar.".into());
    }
    eprintln!("Escribe una clave de recuperación ficticia (16 a 1024 bytes). El terminal muestra lo escrito.");
    let mut input = io::stdin().lock();
    let recovery = read_phrase(&mut input)?;
    let master = if private {
        Some(read_phrase(&mut input)?)
    } else {
        None
    };
    let master = master
        .as_ref()
        .map_or(DEMO_MASTER, |phrase| phrase.as_bytes());
    if private && (master == DEMO_MASTER || master == recovery.as_bytes()) {
        return Err(
            "Usa una frase maestra distinta de la frase de recuperación y de la clave pública."
                .into(),
        );
    }
    if recovery.as_bytes() == DEMO_MASTER {
        return Err("Usa una clave distinta de la clave pública de la demo.".into());
    }
    let source = Path::new(source);
    let destination = Path::new(destination);
    let (input_key, output_key) = if action == "respaldar" || action == "respaldar-privada" {
        (master, recovery.as_bytes())
    } else {
        (recovery.as_bytes(), master)
    };
    let vault = Vault::open(source, input_key)?;
    vault.save_recovery_copy(destination, output_key)?;
    println!(
        "Revisión {} guardada en {}.",
        vault.revision(),
        destination.display()
    );
    Ok(())
}

fn read_phrase(input: &mut impl BufRead) -> Result<Zeroizing<String>, &'static str> {
    let mut phrase = Zeroizing::new(String::new());
    input
        .take(1026)
        .read_line(&mut phrase)
        .map_err(|_| "Entrada inválida")?;
    if phrase.ends_with('\n') {
        phrase.pop();
        if phrase.ends_with('\r') {
            phrase.pop();
        }
    }
    if !(16..=1024).contains(&phrase.len()) || phrase.contains(['\r', '\n']) {
        return Err("La frase debe contener de 16 a 1024 bytes.");
    }
    Ok(phrase)
}
