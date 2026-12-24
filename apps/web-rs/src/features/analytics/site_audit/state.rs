//! What the parts of the site audit share: the block and its serialized writes.
//! Port of `useSiteAudit` and
//! `SiteAuditContext` in `site-audit.tsx`.

use std::future::Future;

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    AuditCard, ProductDemandNotRelevantInput, SiteAudit, SiteAuditFieldInput, Uuid,
};
use leptos::prelude::*;

use crate::forms::serial_save::SerialQueue;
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

    /// «Не релевантна» of a product page's query: the mark lives in «Семантика и
    /// спрос», so this is not a write of the block, which is read again.
    pub fn mark_not_relevant(&self, product: Uuid, key: String, not_relevant: bool) {
        let saver = self.clone();
        self.report(None);
        leptos::task::spawn_local(async move {
            let body = ProductDemandNotRelevantInput { key, not_relevant };
            let answer = saver
                .api()
                .set_product_demand_not_relevant(saver.project, product, &body)
                .await;
            if let Err(error) = answer {
                saver.report(Some(error));
            }
            saver.queries.invalidate_project(saver.key);
        });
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
