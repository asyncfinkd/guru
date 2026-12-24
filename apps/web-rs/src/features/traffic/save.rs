//! One React mutation of the company checklist: every write answers the whole
//! `TrafficReadiness`, which replaces the shared query.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{TrafficReadiness, Uuid};
use leptos::prelude::*;

use crate::queries::{ApiQueries, ProjectKey, use_api_queries};

#[derive(Clone, Copy)]
pub struct Save {
    project: Uuid,
    pub pending: RwSignal<bool>,
    pub error: RwSignal<Option<ApiError>>,
    call: StoredValue<u32>,
}

impl Save {
    pub fn new(project: Uuid) -> Self {
        Self {
            project,
            pending: RwSignal::new(false),
            error: RwSignal::new(None),
            call: StoredValue::new(0),
        }
    }

    /// The answer reaches the query even when the component is gone. `pending`,
    /// `error` and `saved` belong to the latest call of a mounted component.
    pub fn run(
        self,
        request: impl AsyncFnOnce(ApiClient) -> Result<TrafficReadiness, ApiError> + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        self.send(
            request,
            |queries, key, next| queries.traffic_readiness.set_saved(key, next),
            saved,
        );
    }

    /// The same for an answer that belongs to another query.
    pub fn send<T: 'static>(
        self,
        request: impl AsyncFnOnce(ApiClient) -> Result<T, ApiError> + 'static,
        apply: impl FnOnce(&ApiQueries, ProjectKey, T) + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        let Ok(queries) = use_api_queries() else {
            return;
        };
        let Some(key) = queries.cache.project_key(Some(self.project)) else {
            return;
        };
        let call = self.call.get_value() + 1;
        self.call.set_value(call);
        self.pending.set(true);
        self.error.set(None);
        leptos::task::spawn_local(async move {
            let answer = request(queries.api()).await;
            let latest = self.call.try_get_value() == Some(call);
            let failure = match answer {
                Ok(next) => {
                    apply(&queries, key, next);
                    // Any saved change may move a block status in the sidebar.
                    queries.cache.mutation_succeeded(key.session.epoch, &[]);
                    None
                }
                Err(error) => Some(error),
            };
            if !latest {
                return;
            }
            self.pending.try_set(false);
            if failure.is_none() {
                saved();
            }
            self.error.try_set(failure);
        });
    }
}
