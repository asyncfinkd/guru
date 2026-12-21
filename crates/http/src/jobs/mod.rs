//! The job handlers of the API (TECH.md «Background jobs», crate `guru-jobs`). `guru-api serve` runs a
//! [`guru_jobs::Worker`] with [`handlers`] next to the HTTP server and [`schedule_maintenance`] at start.

pub mod cleanup;
pub(crate) mod direct_auxiliary;
pub(crate) mod direct_goal_report;
pub mod direct_import;
pub(crate) mod metrika_landing;
pub mod passport_fetch;
pub(crate) mod passport_page_fetch;
pub(crate) mod webmaster_landing;
pub mod webmaster_product_index;

use std::sync::Arc;

use guru_jobs::Handler;

use crate::AppState;

/// Every handler: the hourly cleanup, the Direct report import and the passport fetches (Metrika, Direct, Webmaster).
pub fn handlers(state: AppState) -> Vec<Arc<dyn Handler>> {
    vec![
        Arc::new(cleanup::Cleanup {
            pool: state.pool.clone(),
        }),
        Arc::new(direct_import::DirectImport {
            state: state.clone(),
        }),
        Arc::new(passport_fetch::PassportFetch {
            state: state.clone(),
            source: guru_domain::yandex::Source::Metrika,
        }),
        Arc::new(passport_fetch::PassportFetch {
            state: state.clone(),
            source: guru_domain::yandex::Source::Direct,
        }),
        Arc::new(passport_fetch::PassportFetch {
            state: state.clone(),
            source: guru_domain::yandex::Source::Webmaster,
        }),
        Arc::new(passport_page_fetch::PageFetch {
            state: state.clone(),
        }),
        Arc::new(webmaster_product_index::WebmasterProductIndex { state }),
    ]
}

/// Queues the recurring maintenance (the hourly cleanup) unless it is already queued.
pub async fn schedule_maintenance(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    let mut job = guru_jobs::NewJob::new(cleanup::KIND, serde_json::json!({}));
    job.dedupe_key = Some(cleanup::KIND.into());
    guru_jobs::enqueue(pool, &job).await.map(|_| ())
}
