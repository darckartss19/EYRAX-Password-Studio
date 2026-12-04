//! One-use, owner-approved release primitive. Caller must authenticate the channel
//! and revalidate the browser document before delivery. Not exposed by the host.
use crate::{Error, Result, Vault};
use std::time::{Duration, Instant};
use ureq::http::Uri;
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FormTarget {
    pub form_index: u32,
    pub username_index: u32,
    pub password_index: u32,
    pub action: String,
    pub method: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Context {
    pub extension_id: String,
    /// Assigned by the authenticated desktop channel, never by a web page.
    pub connection_id: [u8; 16],
    pub tab_id: u32,
    pub window_id: u32,
    pub frame_id: u32,
    pub document_id: String,
    /// Canonical HTTPS origin, no trailing slash or path.
    pub origin: String,
    /// Exact metadata inspected in the browser and shown by the trusted owner UI.
    pub form: FormTarget,
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Credential {
    pub username: String,
    pub password: String,
}

// Intentionally neither Clone nor serializable: release consumes the review.
pub struct Review {
    context: Context,
    owner_session: [u8; 16],
    revision: u64,
    entry_id: u64,
    created_at: Instant,
}

fn origin(url: &str) -> Result<String> {
    if url.len() > 4096 || !url.is_ascii() || url.contains(['\\', '#']) {
        return Err(Error::BrowserAuthorization);
    }
    let uri: Uri = url.parse().map_err(|_| Error::BrowserAuthorization)?;
    let authority = uri.authority().ok_or(Error::BrowserAuthorization)?;
    let host = authority.host();
    if uri.scheme_str() != Some("https")
        || authority.as_str().contains('@')
        || host.is_empty()
        || host.ends_with('.')
        || host.contains('%')
    {
        return Err(Error::BrowserAuthorization);
    }
    // http::Uri accepts authorities whose out-of-range port appears as None.
    // Inspect the textual suffix to avoid treating them as default HTTPS.
    let suffix = &authority.as_str()[host.len()..];
    let port = if suffix.is_empty() {
        None
    } else {
        let digits = suffix
            .strip_prefix(':')
            .ok_or(Error::BrowserAuthorization)?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::BrowserAuthorization);
        }
        Some(
            digits
                .parse::<u16>()
                .map_err(|_| Error::BrowserAuthorization)?,
        )
    };
    let host = host.to_ascii_lowercase();
    Ok(match port {
        None | Some(443) => format!("https://{host}"),
        Some(0) => return Err(Error::BrowserAuthorization),
        Some(port) => format!("https://{host}:{port}"),
    })
}

impl Context {
    /// Structural validation only; caller identity must come from authenticated IPC.
    pub fn validate(&self) -> Result<()> {
        if self.extension_id.len() != 32
            || !self
                .extension_id
                .bytes()
                .all(|b| (b'a'..=b'p').contains(&b))
            || self.connection_id == [0; 16]
            || self.frame_id != 0
            || self.document_id.is_empty()
            || self.document_id.len() > 128
            || !self
                .document_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || origin(&self.origin)? != self.origin
            || self.form.method != "post"
            || self.form.username_index == self.form.password_index
            || origin(&self.form.action)? != self.origin
        {
            return Err(Error::BrowserAuthorization);
        }
        Ok(())
    }
}

impl Vault {
    pub fn prepare_browser_fill(
        &self,
        entry_id: u64,
        context: Context,
        now: Instant,
    ) -> Result<Review> {
        context.validate()?;
        let entry = self
            .entries()
            .find(|(id, _)| *id == entry_id)
            .ok_or(Error::MissingEntry)?
            .1;
        if origin(&entry.url)? != context.origin {
            return Err(Error::BrowserAuthorization);
        }
        Ok(Review {
            context,
            owner_session: self.session_id,
            revision: self.revision(),
            entry_id,
            created_at: now,
        })
    }
}

impl Review {
    pub fn context(&self) -> &Context {
        &self.context
    }

    /// Consumes even a rejected review. Approval must originate in trusted desktop UI.
    pub fn release(
        self,
        vault: &Vault,
        current: &Context,
        confirmed: bool,
        now: Instant,
    ) -> Result<Credential> {
        let elapsed = now
            .checked_duration_since(self.created_at)
            .ok_or(Error::BrowserAuthorization)?;
        current.validate()?;
        if !confirmed
            || elapsed >= Duration::from_secs(30)
            || current != &self.context
            || vault.session_id != self.owner_session
            || vault.revision() != self.revision
        {
            return Err(Error::BrowserAuthorization);
        }
        let entry = vault
            .entries()
            .find(|(id, _)| *id == self.entry_id)
            .ok_or(Error::MissingEntry)?
            .1;
        if origin(&entry.url)? != current.origin {
            return Err(Error::BrowserAuthorization);
        }
        Ok(Credential {
            username: entry.username.clone(),
            password: entry.password().to_owned(),
        })
    }
}
