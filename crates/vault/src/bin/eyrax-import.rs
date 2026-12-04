use eyrax_vault::import::from_file;
use std::{
    io::{self, BufRead, Read},
    path::Path,
};
use zeroize::Zeroizing;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [source, destination] = args.as_slice() else {
        return Err(
            "Uso: eyrax-import EXPORTACIÓN-JSON DESTINO-NUEVO; frase maestra por entrada estándar."
                .into(),
        );
    };
    let mut master = Zeroizing::new(String::new());
    io::stdin().lock().take(1026).read_line(&mut master)?;
    if !master.ends_with('\n') {
        return Err("Falta la frase maestra o excede el límite.".into());
    }
    master.pop();
    if master.ends_with('\r') {
        master.pop();
    }
    let report = from_file(Path::new(source), Path::new(destination), master.as_bytes())?;
    println!(
        "Credenciales importadas: {}. Entradas omitidas: {}.",
        report.imported, report.skipped
    );
    if report.totp_imported + report.totp_skipped > 0 {
        println!(
            "TOTP importados: {}. TOTP por revisar: {}.",
            report.totp_imported, report.totp_skipped
        );
    }
    Ok(())
}
