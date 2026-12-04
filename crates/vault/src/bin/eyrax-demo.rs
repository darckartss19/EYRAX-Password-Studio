use eyrax_vault::Vault;
use std::{io, path::Path};

const DEMO_MASTER: &[u8] = b"eyrax-public-demo-only-2026";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(initial), Some(updated), None) = (args.next(), args.next(), args.next()) else {
        return Err("Uso: eyrax-demo <inicial.eyrax> <confirmada.eyrax>".into());
    };
    let initial = Path::new(&initial);
    let updated = Path::new(&updated);

    let vault = Vault::demo(DEMO_MASTER)?;
    vault.save_new(initial)?;
    drop(vault);
    let mut vault = Vault::open(initial, DEMO_MASTER)?;
    let proposal = vault.propose(["Bosque", "Luna", "Río"])?;
    println!("Demostración con datos ficticios y clave maestra pública.");
    println!("Propuesta para example.invalid: {}", proposal.password());
    println!("Escribe CONFIRMAR para simular que cambiaste la contraseña en el sitio.");
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    if line.trim() == "CONFIRMAR" {
        vault.confirm(proposal)?;
        vault.save_new(updated)?;
        let reopened = Vault::open(updated, DEMO_MASTER)?;
        assert_eq!(reopened.current_password(), vault.current_password());
        println!(
            "Revisión {} guardada y verificada al reabrir.",
            reopened.revision()
        );
    } else {
        println!(
            "Propuesta descartada. Revisión vigente: {}.",
            vault.revision()
        );
    }
    Ok(())
}
