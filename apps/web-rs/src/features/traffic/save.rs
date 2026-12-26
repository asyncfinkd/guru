//! One React mutation of the company checklist: every write answers the whole
//! `TrafficReadiness`, which replaces the shared query.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{TrafficReadiness, Uuid};
use leptos::prelude::*;

use crate::forms::serial_save::{Serial, SerialQueue};
use crate::queries::{ApiQueries, ProjectKey, use_api_queries};

#[derive(Clone, Copy)]
pub struct Save {
    project: Uuid,
    pub pending: RwSignal<bool>,
    pub error: RwSignal<Option<ApiError>>,
    call: StoredValue<u32>,
    queue: Option<Serial>,
}

impl Save {
    pub fn new(project: Uuid) -> Self {
        Self {
            project,
            pending: RwSignal::new(false),
            error: RwSignal::new(None),
            call: StoredValue::new(0),
            queue: None,
        }
    }

    /// Saves that wait for each other, as React's mutations of one `scope`.
    pub fn queued(project: Uuid, queue: Serial) -> Self {
        Self {
            queue: Some(queue),
            ..Self::new(project)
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
        if let Some(ready) = self.prepare() {
            ready.send(request, apply, saved);
        }
    }

    /// What a save needs, for one that may start after its component has gone.
    pub fn prepare(self) -> Option<Prepared> {
        let queries = use_api_queries().ok()?;
        let key = queries.cache.project_key(Some(self.project))?;
        Some(Prepared {
            save: self,
            queries,
            key,
            queue: self.queue.map(Serial::queue),
        })
    }
}

pub struct Prepared {
    save: Save,
    queries: ApiQueries,
    key: ProjectKey,
    queue: Option<SerialQueue>,
}

impl Prepared {
    pub fn api(&self) -> ApiClient {
        self.queries.api()
    }

    /// See [`Save::run`] and [`Save::send`].
    pub fn send<T: 'static>(
        self,
        request: impl AsyncFnOnce(ApiClient) -> Result<T, ApiError> + 'static,
        apply: impl FnOnce(&ApiQueries, ProjectKey, T) + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        self.send_then(
            request,
            async move |queries: ApiQueries, key: ProjectKey, next| {
                apply(&queries, key, next);
                // Any saved change may move a block status in the sidebar.
                queries.cache.mutation_succeeded(key.session.epoch, &[]);
            },
            saved,
        );
    }

    /// `apply` also refreshes what the change moves, the sidebar included; the
    /// save stays pending until it has ended.
    pub fn send_then<T: 'static>(
        self,
        request: impl AsyncFnOnce(ApiClient) -> Result<T, ApiError> + 'static,
        apply: impl AsyncFnOnce(ApiQueries, ProjectKey, T) + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        let Self {
            save,
            queries,
            key,
            queue,
        } = self;
        let call = save.call.try_get_value().map(|call| call + 1);
        if let Some(call) = call {
            save.call.set_value(call);
            save.pending.try_set(true);
            save.error.try_set(None);
        }
        let task = async move {
            if !queries.cache.is_current(key.session.epoch) {
                return;
            }
            let failure = match request(queries.api()).await {
                Ok(next) => {
                    apply(queries, key, next).await;
                    None
                }
                Err(error) => Some(error),
            };
            if call.is_none() || save.call.try_get_value() != call {
                return;
            }
            save.pending.try_set(false);
            if failure.is_none() {
                saved();
            }
            save.error.try_set(failure);
        };
        match queue {
            Some(queue) => queue.run(task),
            None => leptos::task::spawn_local(task),
        }
    }
}
