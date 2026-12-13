//! Signed releases from the fixed GitLab project. No IPC or installer is registered.
//! The caller supplies a builder configured with the publisher's trusted public key.

use std::time::Duration;
use tauri_plugin_updater::{Update, UpdaterBuilder};

mod download;
pub use download::{DownloadedRelease, GitLabChannel};

const PACKAGE_ROOT: &str =
    "https://gitlab.com/api/v4/projects/89878601/packages/generic/eyrax-desktop/";
const MAX_MANIFEST: usize = 64 * 1024;
const MAX_ARTIFACT: usize = 512 * 1024 * 1024;
const CHANNEL_URL: &str = "https://gitlab.com/api/v4/projects/89878601/packages/generic/eyrax-update-channel/beta/latest.json";

#[derive(Debug, PartialEq, Eq)]
pub struct VerifiedRelease {
    pub version: String,
    pub download_url: String,
}

/// Verifies supplied bytes with Tauri's minisign implementation, including the
/// signed version. It does not authenticate GitLab metadata or inspect installers.
/// The builder/key must come from trusted application configuration, never IPC.
pub fn verify_cached_release(
    builder: UpdaterBuilder,
    manifest: &[u8],
    artifact: &[u8],
) -> Result<VerifiedRelease, &'static str> {
    if manifest.is_empty() || manifest.len() > MAX_MANIFEST {
        return Err("manifest size");
    }
    if artifact.is_empty() || artifact.len() > MAX_ARTIFACT {
        return Err("artifact size");
    }
    let update = prepare_release(builder, manifest)?;
    update.verify(artifact).map_err(|_| "invalid signature")?;
    Ok(release_metadata(&update))
}

fn prepare_release(builder: UpdaterBuilder, manifest: &[u8]) -> Result<Update, &'static str> {
    if manifest.is_empty() || manifest.len() > MAX_MANIFEST {
        return Err("manifest size");
    }
    let metadata = serde_json::from_slice(manifest).map_err(|_| "invalid manifest")?;
    let updater = builder
        .endpoints(vec![CHANNEL_URL
            .parse()
            .map_err(|_| "channel configuration")?])
        .map_err(|_| "channel configuration")?
        .version_comparator(|current, release| release.version > current)
        .timeout(Duration::from_secs(30))
        .no_proxy()
        .configure_client(|client| {
            client
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
        })
        .build()
        .map_err(|_| "updater configuration")?;
    // restore_update enforces a signed version even when the plugin config doesn't.
    let update = updater
        .restore_update(metadata)
        .map_err(|_| "invalid release")?
        .ok_or("no newer release")?;
    if update.target != "windows-x86_64" {
        return Err("unsupported target");
    }
    validate_package_url(update.download_url.as_str(), &update.version)?;
    Ok(update)
}

fn release_metadata(update: &Update) -> VerifiedRelease {
    VerifiedRelease {
        version: update.version.clone(),
        download_url: update.download_url.to_string(),
    }
}

fn validate_package_url(url: &str, version: &str) -> Result<(), &'static str> {
    // Match the entire canonical prefix and safe path components. No redirects,
    // query tokens, encoded separators, credentials, alternate ports or projects.
    let suffix = url.strip_prefix(PACKAGE_ROOT).ok_or("package source")?;
    let (release, name) = suffix.split_once('/').ok_or("package path")?;
    if release != version
        || name.is_empty()
        || name.len() > 128
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        || !name.ends_with(".exe")
        || name.starts_with('.')
    {
        return Err("package path");
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod download_tests;
