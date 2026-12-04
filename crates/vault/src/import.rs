//! Bounded personal JSON import shared by the CLI and desktop clients.
use crate::totp::{Algorithm, Digits, Period, Settings};
use crate::Vault;
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};
use zeroize::{ZeroizeOnDrop, Zeroizing};

const MAX_EXPORT: u64 = 1024 * 1024;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ImportReport {
    pub imported: usize,
    pub skipped: usize,
    pub totp_imported: usize,
    pub totp_skipped: usize,
}

pub fn from_file(
    source: &Path,
    destination: &Path,
    master: &[u8],
) -> Result<ImportReport, Box<dyn std::error::Error>> {
    if master == b"eyrax-public-demo-only-2026" {
        return Err("La importación requiere una frase distinta de la clave pública.".into());
    }
    let mut bytes = Zeroizing::new(Vec::new());
    File::open(source)?
        .take(MAX_EXPORT + 1)
        .read_to_end(&mut bytes)?;
    let (imported, skipped, totp_imported, totp_skipped) =
        import_bytes(&bytes, master, destination)?;
    Ok(ImportReport {
        imported,
        skipped,
        totp_imported,
        totp_skipped,
    })
}
#[derive(Deserialize)]
struct Export {
    encrypted: bool,
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(rename = "type")]
    kind: u32,
    name: String,
    login: Option<Login>,
}

#[derive(Deserialize, ZeroizeOnDrop)]
struct Login {
    username: Option<String>,
    password: Option<String>,
    totp: Option<String>,
    uris: Option<Vec<LoginUri>>,
}

#[derive(Deserialize, zeroize::Zeroize, ZeroizeOnDrop)]
struct LoginUri {
    uri: Option<String>,
}

fn import_bytes(
    bytes: &[u8],
    master: &[u8],
    destination: &Path,
) -> Result<(usize, usize, usize, usize), Box<dyn std::error::Error>> {
    if bytes.len() as u64 > MAX_EXPORT {
        return Err("La exportación supera 1 MiB.".into());
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let export: Export =
        serde_json::from_slice(bytes).map_err(|_| "Exportación JSON inválida o incompatible.")?;
    if export.encrypted {
        return Err("La exportación está cifrada.".into());
    }
    let mut vault = Vault::empty(master)?;
    let total = export.items.len();
    let mut count = 0;
    let mut totp_imported = 0;
    let mut totp_skipped = 0;
    for item in export.items {
        if item.kind != 1 {
            continue;
        }
        let login = item
            .login
            .ok_or("Faltan los datos de un inicio de sesión.")?;
        let url = login
            .uris
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find_map(|uri| uri.uri.as_deref())
            .unwrap_or("");
        let password = login.password.as_deref().filter(|value| !value.is_empty());
        let Some(password) = password else { continue };
        let id = vault.add_login(
            &item.name,
            login.username.as_deref().unwrap_or(""),
            url,
            password,
        )?;
        if let Some(value) = login.totp.as_deref().filter(|value| !value.is_empty()) {
            if let Some(settings) = parse_totp(value) {
                vault.set_totp(id, settings)?;
                totp_imported += 1;
            } else {
                totp_skipped += 1;
            }
        }
        count += 1;
    }
    if count == 0 {
        return Err("La exportación no contiene contraseñas compatibles.".into());
    }
    vault.save_new(destination)?;
    Ok((count, total - count, totp_imported, totp_skipped))
}

#[cfg(test)]
#[test]
fn rejects_ambiguous_provisioning_metadata() {
    let base = "otpauth://totp/Example:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    for suffix in ["&issuer=Example&issuer=Other", "&issuer=Other"] {
        assert!(parse_totp(&format!("{base}{suffix}")).is_none());
    }
    for label in ["%ZZ", "%0Aalice", "Example:alice:other", ""] {
        let uri = format!("otpauth://totp/{label}?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert!(parse_totp(&uri).is_none());
    }
}

fn parse_totp(value: &str) -> Option<Settings> {
    if value.len() > 4096 || value.contains('#') {
        return None;
    }
    if !value.contains(':') {
        return Settings::from_base32(value, Algorithm::Sha1, Digits::Six).ok();
    }
    parse_totp_uri(value).map(|(settings, _)| settings)
}

#[derive(Serialize)]
pub struct TotpUriReview {
    pub account: String,
    pub issuer: String,
    pub algorithm: &'static str,
    pub digits: u8,
    pub period: u8,
}

pub fn parse_totp_uri(value: &str) -> Option<(Settings, TotpUriReview)> {
    if value.len() > 4096 || value.contains('#') {
        return None;
    }
    let (label, query) = value.strip_prefix("otpauth://totp/")?.split_once('?')?;
    let label = decode_uri_component(label)?;
    if label.trim().is_empty() {
        return None;
    }
    let label_issuer = if let Some((issuer, account)) = label.split_once(':') {
        if issuer.trim().is_empty() || account.trim().is_empty() || account.contains(':') {
            return None;
        }
        Some(issuer)
    } else {
        None
    };
    let (mut secret, mut algorithm, mut digits, mut period, mut issuer) =
        (None, None, None, None, None);
    for component in query.split('&') {
        let (name, value) = component.split_once('=')?;
        let name = decode_uri_component(name)?;
        let value = decode_uri_component(value)?;
        let field = match name.as_str() {
            "secret" => &mut secret,
            "algorithm" => &mut algorithm,
            "digits" => &mut digits,
            "period" => &mut period,
            "issuer" => &mut issuer,
            _ => return None,
        };
        if field.replace(value).is_some() {
            return None;
        }
    }
    if let Some(issuer) = issuer.as_deref() {
        if issuer.trim().is_empty()
            || issuer.contains(':')
            || label_issuer.is_some_and(|prefix| prefix != issuer.as_str())
        {
            return None;
        }
    }
    let algorithm = match algorithm.as_deref().map(|s| s.as_str()).unwrap_or("SHA1") {
        "SHA1" => Algorithm::Sha1,
        "SHA256" => Algorithm::Sha256,
        "SHA512" => Algorithm::Sha512,
        _ => return None,
    };
    let digits = match digits.as_deref().map(|s| s.as_str()).unwrap_or("6") {
        "6" => Digits::Six,
        "8" => Digits::Eight,
        _ => return None,
    };
    let period = match period.as_deref().map(|s| s.as_str()).unwrap_or("30") {
        "15" => Period::Seconds15,
        "30" => Period::Seconds30,
        "60" => Period::Seconds60,
        _ => return None,
    };
    let settings = Settings::from_base32(secret?.as_str(), algorithm, digits)
        .ok()?
        .with_period(period);
    let account = label
        .split_once(':')
        .map(|(_, account)| account.trim_start_matches(' '))
        .unwrap_or(label.as_str());
    let review = TotpUriReview {
        account: account.to_owned(),
        issuer: issuer
            .as_deref()
            .map(|s| s.as_str())
            .or(label_issuer)
            .unwrap_or("")
            .to_owned(),
        algorithm: match algorithm {
            Algorithm::Sha1 => "SHA-1",
            Algorithm::Sha256 => "SHA-256",
            Algorithm::Sha512 => "SHA-512",
        },
        digits: match digits {
            Digits::Six => 6,
            Digits::Eight => 8,
        },
        period: match period {
            Period::Seconds15 => 15,
            Period::Seconds30 => 30,
            Period::Seconds60 => 60,
        },
    };
    Some((settings, review))
}

// Key URI Format uses RFC 3986 encoding: a literal '+' is not a form-space.
// Decode strictly so malformed escapes, invalid UTF-8 and hidden controls cannot
// become an apparently valid account or provider. Decoded secrets are zeroized.
fn decode_uri_component(value: &str) -> Option<Zeroizing<String>> {
    let mut decoded = Zeroizing::new(Vec::with_capacity(value.len()));
    let mut bytes = value.bytes();
    while let Some(byte) = bytes.next() {
        let byte = if byte == b'%' {
            let high = (bytes.next()? as char).to_digit(16)?;
            let low = (bytes.next()? as char).to_digit(16)?;
            (high * 16 + low) as u8
        } else {
            byte
        };
        decoded.push(byte);
    }
    let decoded = std::str::from_utf8(&decoded).ok()?;
    if decoded.chars().any(char::is_control) {
        return None;
    }
    Some(Zeroizing::new(decoded.to_owned()))
}

#[cfg(test)]
#[test]
fn provisioning_decodes_components_and_preserves_supported_profiles() {
    let seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    for label in ["ACME%20Co:alice%40example.invalid", "ACME%20Co%3A%20alice"] {
        let uri = format!("otpauth://totp/{label}?secret={seed}&issuer=ACME%20Co&algorithm=SHA512&digits=8&period=60");
        let settings = parse_totp(&uri).unwrap();
        let expected = Settings::from_base32(seed, Algorithm::Sha512, Digits::Eight)
            .unwrap()
            .with_period(Period::Seconds60);
        assert!(settings == expected);
    }
    assert!(parse_totp(&format!(
        "otpauth://totp/A+B:alice?secret={seed}&issuer=A+B"
    ))
    .is_some());
    assert!(parse_totp(seed).is_some());
    assert!(parse_totp(&format!("otpauth://totp/alice?secret={seed}")).is_some());
    assert!(parse_totp(&format!("otpauth://totp/Example:alice?secret={seed}")).is_some());
    assert!(parse_totp(&format!(
        "otpauth://totp/alice?secret={seed}&issuer=Example"
    ))
    .is_some());
}

#[cfg(test)]
#[test]
fn provisioning_rejects_malformed_encoding_and_duplicate_decoded_fields() {
    let seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    for label in [
        "%", "%2", "%GG", "%FF", "%C0%AF", "%00", "%7F", " ", ":alice", "Example:",
    ] {
        assert!(parse_totp(&format!("otpauth://totp/{label}?secret={seed}")).is_none());
    }
    for suffix in [
        "&%73ecret=OTHER",
        "&issuer=",
        "&issuer=One%3ATwo",
        "&issuer=%FF",
        "&algorithm=SHA1&%61lgorithm=SHA1",
        "&period=30&period=60",
        "&digits=6&digits=8",
        "&unknown=1",
        "&issuer=%00",
        "#fragment",
    ] {
        assert!(parse_totp(&format!("otpauth://totp/alice?secret={seed}{suffix}")).is_none());
    }
    assert!(parse_totp(&format!("otpauth://hotp/alice?secret={seed}&counter=0")).is_none());
    assert!(parse_totp(&"A".repeat(4097)).is_none());
}

#[cfg(test)]
#[test]
fn imports_totp_and_reports_unsupported_profile() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("import.eyrax");
    let json = br#"{"encrypted":false,"items":[
        {"type":1,"name":"A","login":{"password":"dummy","totp":"otpauth://totp/demo?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&algorithm=SHA256&digits=8&period=60"}},
        {"type":1,"name":"B","login":{"password":"dummy","totp":"otpauth://hotp/demo?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"}}
    ]}"#;
    let master = b"synthetic-import-master";
    assert_eq!(
        import_bytes(json, master, &destination).unwrap(),
        (2, 0, 1, 1)
    );
    let vault = Vault::open(&destination, master).unwrap();
    let expected =
        crate::totp::generate(b"12345678901234567890", 0, Algorithm::Sha256, Digits::Eight)
            .unwrap();
    assert_eq!(
        vault.totp_code(1, 59).unwrap().value.as_str(),
        expected.value.as_str()
    );
    assert_eq!(vault.totp_code(1, 59).unwrap().seconds_remaining, 1);
    assert!(matches!(
        vault.totp_code(3, 59),
        Err(crate::Error::MissingTotp)
    ));
}

#[cfg(test)]
#[test]
fn import_preserves_logins_but_reports_ambiguous_totp_as_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("metadata.eyrax");
    let json = br#"{"encrypted":false,"items":[
        {"type":1,"name":"Valid","login":{"password":"synthetic-password","totp":"otpauth://totp/ACME%20Co%3Aalice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=ACME%20Co"}},
        {"type":1,"name":"Ambiguous","login":{"password":"synthetic-password","totp":"otpauth://totp/Other:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=ACME"}}
    ]}"#;
    let master = b"synthetic-metadata-master";
    assert_eq!(
        import_bytes(json, master, &destination).unwrap(),
        (2, 0, 1, 1)
    );
    let vault = Vault::open(&destination, master).unwrap();
    assert_eq!(vault.totp_code(1, 59).unwrap().value.as_str(), "287082");
    assert!(matches!(
        vault.totp_code(3, 59),
        Err(crate::Error::MissingTotp)
    ));
    let ciphertext = std::fs::read(&destination).unwrap();
    for secret in [
        b"synthetic-password".as_slice(),
        b"GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".as_slice(),
    ] {
        assert!(!ciphertext.windows(secret.len()).any(|part| part == secret));
    }
}

#[cfg(test)]
#[test]
fn rejects_invalid_encrypted_empty_and_oversized_without_publishing() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("rejected.eyrax");
    let master = b"synthetic-import-master";
    for bytes in [b"invalid".as_slice(),br#"{"encrypted":true,"items":[]}"#.as_slice(),br#"{"encrypted":false,"items":[]}"#.as_slice(),br#"{"encrypted":false,"items":[{"type":1,"name":"A","login":{"password":"ficticia"}},{"type":1,"name":"B","login":null}]}"#.as_slice()] {
        assert!(import_bytes(bytes,master,&destination).is_err());
        assert!(!destination.exists());
    }
    assert!(import_bytes(&vec![0; MAX_EXPORT as usize + 1], master, &destination).is_err());
    assert!(!destination.exists());
    let source = dir.path().join("missing.json");
    let error = from_file(&source, &destination, b"eyrax-public-demo-only-2026").unwrap_err();
    assert!(error.to_string().contains("clave pública"));
}
