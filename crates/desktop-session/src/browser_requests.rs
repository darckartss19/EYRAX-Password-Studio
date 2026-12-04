//! Bounded metadata inbox. No entry selection, approval or credential can arrive here.
use eyrax_vault::browser_fill::{Context, FormTarget};
use serde::{Deserialize, Serialize};
use std::{
    io,
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageContext {
    pub tab_id: u32,
    pub window_id: u32,
    pub frame_id: u32,
    pub document_id: String,
    pub origin: String,
    pub form: FormTarget,
}

#[derive(Clone, Serialize)]
pub struct RequestView {
    pub id: String,
    pub page: PageContext,
}

/// Owner-side review data only; never emitted by the browser transport worker.
#[derive(Serialize)]
pub struct OwnerReview {
    pub approval_id: String,
    pub request: RequestView,
    pub entry: crate::EntrySummary,
    pub revision: u64,
}

struct Pending {
    view: RequestView,
    context: Context,
    created: Instant,
}

#[derive(Default)]
pub struct Inbox {
    pending: Option<Pending>,
}

impl Inbox {
    fn expire(&mut self, now: Instant) {
        if self.pending.as_ref().is_some_and(|pending| {
            now.checked_duration_since(pending.created)
                .is_none_or(|elapsed| elapsed >= Duration::from_secs(30))
        }) {
            self.pending = None;
        }
    }

    pub fn enqueue(
        &mut self,
        extension_id: &str,
        page: PageContext,
        now: Instant,
    ) -> io::Result<RequestView> {
        self.expire(now);
        // Identity and connection nonce are assigned here, never deserialized from page input.
        let mut nonce = [0; 16];
        rustls::crypto::ring::default_provider()
            .secure_random
            .fill(&mut nonce)
            .map_err(|_| io::ErrorKind::Other)?;
        let context = Context {
            extension_id: extension_id.into(),
            connection_id: nonce,
            tab_id: page.tab_id,
            window_id: page.window_id,
            frame_id: page.frame_id,
            document_id: page.document_id.clone(),
            origin: page.origin.clone(),
            form: page.form.clone(),
        };
        context
            .validate()
            .map_err(|_| io::ErrorKind::InvalidInput)?;
        if self.pending.is_some() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let view = RequestView {
            id: data_encoding::HEXLOWER.encode(&nonce),
            page,
        };
        self.pending = Some(Pending {
            view: view.clone(),
            context,
            created: now,
        });
        Ok(view)
    }

    pub fn pending(&mut self, now: Instant) -> Option<RequestView> {
        self.expire(now);
        self.pending.as_ref().map(|pending| pending.view.clone())
    }

    pub fn cancel(&mut self, id: &str, now: Instant) -> bool {
        self.expire(now);
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.view.id == id)
        {
            self.pending = None;
            true
        } else {
            false
        }
    }

    /// Internal owner-side context; this is not approval and is never returned over TLS.
    pub fn context_for_owner(&mut self, id: &str, now: Instant) -> Option<Context> {
        self.expire(now);
        self.pending
            .as_ref()
            .filter(|pending| pending.view.id == id)
            .map(|pending| pending.context.clone())
    }
}
