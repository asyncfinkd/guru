//! Project-wide serial selection saves. The latest pending choice is visible
//! across gate remounts while every save reaches the server in order.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    rc::Rc,
};

use futures::channel::oneshot;
use guru_api_client::ApiError;
use guru_contracts::ProductSelection;
use leptos::prelude::*;

use crate::queries::{ApiQueries, Invalidation, ProjectKey, QueryFamily, QueryKey};

#[derive(Debug, Clone, PartialEq)]
pub enum SelectionSaveError {
    Api(ApiError),
    SessionChanged,
}

struct Pending {
    selection: ProductSelection,
    response: oneshot::Sender<Result<ProductSelection, SelectionSaveError>>,
}

struct Queue {
    latest: ArcRwSignal<Option<ProductSelection>>,
    pending: RefCell<VecDeque<Pending>>,
    running: Cell<bool>,
}

impl Queue {
    fn new() -> Self {
        Self {
            latest: ArcRwSignal::new(None),
            pending: RefCell::new(VecDeque::new()),
            running: Cell::new(false),
        }
    }

    fn clear(&self) {
        for pending in self.pending.borrow_mut().drain(..) {
            let _ = pending
                .response
                .send(Err(SelectionSaveError::SessionChanged));
        }
        self.running.set(false);
        self.latest.set(None);
    }

    async fn run(self: Rc<Self>, queries: ApiQueries, key: ProjectKey) {
        while queries
            .cache
            .is_current(key.epoch().expect("project session"))
        {
            let next = self
                .pending
                .borrow()
                .front()
                .map(|pending| pending.selection.clone());
            let Some(selection) = next else {
                self.running.set(false);
                return;
            };
            let result = queries
                .api()
                .save_product_selection(key.project_id, &selection)
                .await;
            if !queries
                .cache
                .is_current(key.epoch().expect("project session"))
            {
                break;
            }
            if let Ok(saved) = &result {
                queries.selection.set_saved(key, saved.clone());
                let epoch = key.epoch().expect("project session");
                queries.cache.mutation_succeeded(
                    epoch,
                    &[Invalidation::ProjectFamily(
                        key.project_id,
                        QueryFamily::StartingPointStatus,
                    )],
                );
            }
            let (finished, latest) = {
                let mut pending = self.pending.borrow_mut();
                let finished = pending.pop_front();
                let latest = pending.back().map(|pending| pending.selection.clone());
                (finished, latest)
            };
            self.latest.set(latest);
            if let Some(finished) = finished {
                let _ = finished
                    .response
                    .send(result.map_err(SelectionSaveError::Api));
            }
        }
        self.clear();
    }
}

/// One instance for the app, shared by every picker and navigator action.
#[derive(Clone)]
pub struct SelectionMutations {
    queries: ApiQueries,
    queues: Rc<RefCell<HashMap<ProjectKey, Rc<Queue>>>>,
}

impl SelectionMutations {
    pub fn new(queries: ApiQueries) -> Self {
        let mutations = Self {
            queries,
            queues: Rc::new(RefCell::new(HashMap::new())),
        };
        let cleanup = mutations.clone();
        Effect::new(move |_| {
            cleanup.queries.cache.auth_epoch();
            cleanup.clear_old_sessions();
        });
        mutations
    }

    fn clear_old_sessions(&self) {
        let mut expired = Vec::new();
        self.queues.borrow_mut().retain(|key, queue| {
            let current = self
                .queries
                .cache
                .is_current(key.epoch().expect("project session"));
            if !current {
                expired.push(queue.clone());
            }
            current
        });
        for queue in expired {
            queue.clear();
        }
    }

    fn queue(&self, key: ProjectKey) -> Rc<Queue> {
        self.queues
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| Rc::new(Queue::new()))
            .clone()
    }

    pub fn latest(&self, key: ProjectKey) -> ArcRwSignal<Option<ProductSelection>> {
        if !self
            .queries
            .cache
            .is_current(key.epoch().expect("project session"))
        {
            return ArcRwSignal::new(None);
        }
        self.queue(key).latest.clone()
    }

    /// Whether a selection of this project is still being saved or queued.
    pub fn is_saving(&self, key: ProjectKey) -> bool {
        self.queues
            .borrow()
            .get(&key)
            .is_some_and(|queue| !queue.pending.borrow().is_empty())
    }

    /// Queue the pending selection synchronously, before returning the future
    /// the navigator may await. Other pickers immediately see the new choice.
    pub fn save(
        &self,
        key: ProjectKey,
        selection: ProductSelection,
    ) -> impl Future<Output = Result<ProductSelection, SelectionSaveError>> + 'static {
        let (response, receive) = oneshot::channel();
        if self
            .queries
            .cache
            .is_current(key.epoch().expect("project session"))
        {
            let queue = self.queue(key);
            let should_start = {
                let mut pending = queue.pending.borrow_mut();
                let start = !queue.running.replace(true);
                pending.push_back(Pending {
                    selection: selection.clone(),
                    response,
                });
                start
            };
            queue.latest.set(Some(selection));
            if should_start {
                leptos::task::spawn_local(queue.run(self.queries.clone(), key));
            }
        } else {
            let _ = response.send(Err(SelectionSaveError::SessionChanged));
        }
        async move {
            receive
                .await
                .unwrap_or(Err(SelectionSaveError::SessionChanged))
        }
    }
}

pub type SelectionMutationContext = StoredValue<Result<SelectionMutations, ApiError>, LocalStorage>;

pub fn use_selection_mutations() -> Result<SelectionMutations, ApiError> {
    expect_context::<SelectionMutationContext>().get_value()
}
