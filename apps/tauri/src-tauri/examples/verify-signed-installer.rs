use eyrax_studio_tauri::signed_updates::verify_cached_release;
use std::{error::Error, fs::File, io::Read, path::Path};
use tauri_plugin_updater::UpdaterExt;

fn read_limited(path: &Path, limit: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Err("regular file required".into());
    }
    let file = File::open(path)?;
    if file.metadata()?.len() > limit as u64 {
        return Err("file too large".into());
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() > limit {
        return Err("file size".into());
    }
    Ok(bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err("usage: verify-signed-installer PUBLIC_KEY MANIFEST INSTALLER".into());
    }
    let public_key = String::from_utf8(read_limited(Path::new(&args[0]), 4096)?)?;
    let manifest = read_limited(Path::new(&args[1]), 64 * 1024)?;
    let mut artifact = read_limited(Path::new(&args[2]), 512 * 1024 * 1024)?;
    if artifact.len() < 64 || &artifact[..2] != b"MZ" {
        return Err("Windows executable required".into());
    }
    let pe = u32::from_le_bytes(artifact[60..64].try_into()?) as usize;
    if artifact.get(pe..pe.saturating_add(4)) != Some(b"PE\0\0".as_slice()) {
        return Err("PE header required".into());
    }
    let mut context = tauri::generate_context!();
    context
        .config_mut()
        .plugins
        .0
        .insert("updater".into(), serde_json::json!({"pubkey":""}));
    let app = tauri::test::mock_builder()
        .plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(public_key.trim())
                .build(),
        )
        .build(context)?;
    let builder = || app.updater_builder().target("windows-x86_64");
    let release = verify_cached_release(builder(), &manifest, &artifact)?;
    let last = artifact.len() - 1;
    artifact[last] ^= 1;
    if verify_cached_release(builder(), &manifest, &artifact).is_ok() {
        return Err("modified installer was accepted".into());
    }
    println!(
        "{}",
        serde_json::json!({"version":release.version,"bytes":artifact.len(),"signatureVerified":true,"modifiedBytesRejected":true,"installed":false})
    );
    Ok(())
}
