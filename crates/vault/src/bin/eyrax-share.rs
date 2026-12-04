use eyrax_vault::{share, Vault};
use std::{
    io::{self, BufRead, Read},
    path::Path,
};
use zeroize::Zeroizing;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut phrase = Zeroizing::new(String::new());
    io::stdin().lock().take(1026).read_line(&mut phrase)?;
    if !phrase.ends_with('\n') {
        return Err("Falta el secreto o excede el límite.".into());
    }
    phrase.pop();
    if phrase.ends_with('\r') {
        phrase.pop();
    }
    match args.as_slice() {
        [action, source, id, output] if action == "exportar" => {
            let vault = Vault::open(Path::new(source), phrase.as_bytes())?;
            let id = id.to_str().ok_or("Identificador inválido")?.parse()?;
            let code = vault.share_entry(id, Path::new(output))?;
            let code = Zeroizing::new(data_encoding::HEXLOWER.encode(code.as_ref()));
            println!("{}", code.as_str());
        }
        [action, source] if action == "leer" => {
            let mut code = Zeroizing::new([0; 32]);
            data_encoding::HEXLOWER.decode_mut(phrase.as_bytes(), code.as_mut())
                .map_err(|_| "Código hexadecimal inválido")?;
            serde_json::to_writer(io::stdout().lock(), &share::read(Path::new(source), &code)?)?;
            println!();
        }
        _ => return Err("Uso: eyrax-share exportar BÓVEDA ID DESTINO | leer ARCHIVO. Envía la frase maestra o el código por entrada estándar.".into()),
    }
    Ok(())
}
