//! What the parts of the site audit share: the block, its serialized writes and
//! the blur of a field. Port of `useSiteAudit` and
//! `SiteAuditContext` in `site-audit.tsx`.

use std::future::Future;

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{AuditCard, SiteAudit, SiteAuditFieldInput, Uuid};
use leptos::{ev::FocusEvent, prelude::*};

use crate::features::analytics::keyed_rows::KeyedRows;
use crate::forms::{blur::on_leave, serial_save::SerialQueue};
use crate::i18n::t;
use crate::queries::{ApiQueries, ProjectKey};

pub fn ts(key: &str) -> String {
    t(&format!("analytics.siteAudit.{key}"))
}

pub fn ts_args(key: &str, args: &[(&str, &str)]) -> String {
    crate::features::starting_point::company::ta(&format!("analytics.siteAudit.{key}"), args)
}

/// Writes of the block, one after another. Every write answers with the whole
/// block. A saver also works after the page has gone, as React's closures do.
#[derive(Clone)]
pub struct Saver {
    pub project: Uuid,
    key: ProjectKey,
    queries: ApiQueries,
    queue: SerialQueue,
    error: RwSignal<Option<ApiError>>,
}

impl Saver {
    pub fn new(queries: ApiQueries, key: ProjectKey, error: RwSignal<Option<ApiError>>) -> Self {
        Self {
            project: key.project_id,
            key,
            queries,
            queue: SerialQueue::default(),
            error,
        }
    }

    pub fn api(&self) -> ApiClient {
        self.queries.api()
    }

    /// The outcome of a request that is not a write of the block.
    pub fn report(&self, error: Option<ApiError>) {
        self.error.try_set(error);
    }

    /// `done` gets the answer, or nothing when the write was refused; the error
    /// is shown above the cards.
    pub fn save_then<F: Future<Output = Result<SiteAudit, ApiError>>>(
        &self,
        request: impl FnOnce(ApiClient, Uuid) -> F + 'static,
        done: impl FnOnce(Option<&SiteAudit>) + 'static,
    ) {
        let Self {
            project,
            key,
            queries,
            error,
            ..
        } = self.clone();
        self.queue.run(async move {
            error.try_set(None);
            match request(queries.api(), project).await {
                Ok(next) => {
                    queries.site_audit_saved(key, next.clone());
                    done(Some(&next));
                }
                Err(failure) => {
                    error.try_set(Some(failure));
                    done(None);
                }
            }
        });
    }

    pub fn save<F: Future<Output = Result<SiteAudit, ApiError>>>(
        &self,
        request: impl FnOnce(ApiClient, Uuid) -> F + 'static,
    ) {
        self.save_then(request, |_| ());
    }

    /// A text of a page card by its key.
    pub fn set_field(&self, card: AuditCard, key: impl Into<String>, value: String) {
        let body = SiteAuditFieldInput {
            key: key.into(),
            value,
        };
        self.save(async move |api, project| api.set_site_audit_field(project, card, &body).await);
    }
}

/// The shown block and its writes for everything inside it.
#[derive(Clone, Copy)]
pub struct Audit {
    pub project: Uuid,
    pub data: Memo<SiteAudit>,
    saver: StoredValue<Saver, LocalStorage>,
}

impl Audit {
    pub fn new(data: Memo<SiteAudit>, saver: Saver) -> Self {
        Self {
            project: saver.project,
            data,
            saver: StoredValue::new_local(saver),
        }
    }

    pub fn saver(self) -> Saver {
        self.saver.get_value()
    }

    /// A value of the block which changes only with itself.
    pub fn pick<T: PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&SiteAudit) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| self.data.with(&read))
    }
}

pub fn use_audit() -> Audit {
    expect_context()
}

/// `on_leave` for the fields of the page: a card that `KeyedRows` moves (put
/// into the context by its list) also gets a blur which is not the user's.
pub fn use_leave() -> impl Fn(&FocusEvent, Callback<String>) + Copy {
    let rows = use_context::<KeyedRows>();
    move |event, leave| {
        if !rows.is_some_and(KeyedRows::is_moving) {
            on_leave(event, move |text| leave.run(text));
        }
    }
}
