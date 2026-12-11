use super::{
    prepare_release, release_metadata, VerifiedRelease, CHANNEL_URL, MAX_ARTIFACT, MAX_MANIFEST,
};
use reqwest::{header, Client, ClientBuilder, StatusCode};
use std::{
    future::Future,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri_plugin_updater::UpdaterBuilder;
use zeroize::Zeroizing;

pub struct GitLabChannel {
    client: Client,
}

pub struct DownloadedRelease {
    metadata: VerifiedRelease,
    artifact: Vec<u8>,
}

impl DownloadedRelease {
    pub fn metadata(&self) -> &VerifiedRelease {
        &self.metadata
    }
    pub fn artifact(&self) -> &[u8] {
        &self.artifact
    }
}

fn client_builder() -> ClientBuilder {
    // Match the updater's ring initialization without replacing an existing provider.
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    Client::builder()
        .https_only(true)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
}

impl GitLabChannel {
    pub fn new() -> Result<Self, &'static str> {
        Ok(Self {
            client: client_builder().build().map_err(|_| "HTTP configuration")?,
        })
    }

    /// Access is supplied by trusted backend code per operation, never embedded or
    /// stored here. HTTP libraries may retain copies in memory until request drop.
    pub async fn download_verified(
        &self,
        builder: UpdaterBuilder,
        access: &str,
        cancel: &AtomicBool,
    ) -> Result<DownloadedRelease, &'static str> {
        if access.is_empty() || access.len() > 4096 || !access.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err("invalid access");
        }
        let bearer = Zeroizing::new(format!("Bearer {access}"));
        let mut authorization =
            header::HeaderValue::from_str(&bearer).map_err(|_| "invalid access")?;
        authorization.set_sensitive(true);
        let manifest = self
            .get(CHANNEL_URL, &authorization, MAX_MANIFEST, cancel)
            .await?;
        let update = prepare_release(builder, &manifest)?;
        let artifact = self
            .get(
                update.download_url.as_str(),
                &authorization,
                MAX_ARTIFACT,
                cancel,
            )
            .await?;
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        update.verify(&artifact).map_err(|_| "invalid signature")?;
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        Ok(DownloadedRelease {
            metadata: release_metadata(&update),
            artifact,
        })
    }

    async fn get(
        &self,
        url: &str,
        authorization: &header::HeaderValue,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>, &'static str> {
        let request = self
            .client
            .get(url)
            .header(header::AUTHORIZATION, authorization.clone())
            .header(header::ACCEPT_ENCODING, "identity")
            .send();
        let mut response = cancelable(request, cancel).await?;
        if response.status() != StatusCode::OK {
            return Err("HTTP status");
        }
        if response
            .headers()
            .get(header::CONTENT_ENCODING)
            .is_some_and(|v| v != "identity")
        {
            return Err("content encoding");
        }
        if response
            .content_length()
            .is_some_and(|n| n == 0 || n > limit as u64)
        {
            return Err("download size");
        }
        let mut body = Vec::new();
        while let Some(chunk) = cancelable(response.chunk(), cancel).await? {
            if chunk.len() > limit - body.len() {
                return Err("download size");
            }
            body.try_reserve(chunk.len())
                .map_err(|_| "download memory")?;
            body.extend_from_slice(&chunk);
        }
        if body.is_empty() {
            return Err("download size");
        }
        Ok(body)
    }
}

async fn cancelable<T>(
    future: impl Future<Output = Result<T, reqwest::Error>>,
    cancel: &AtomicBool,
) -> Result<T, &'static str> {
    tokio::pin!(future);
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        tokio::select! {
            result = &mut future => return result.map_err(|_| "network error"),
            _ = tokio::time::sleep(Duration::from_millis(100)) => {}
        }
    }
}

#[cfg(test)]
pub(super) fn test_client_builder() -> ClientBuilder {
    client_builder()
}

#[cfg(test)]
pub(super) fn test_channel(client: Client) -> GitLabChannel {
    GitLabChannel { client }
}
