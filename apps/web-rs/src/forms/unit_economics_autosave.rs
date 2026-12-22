//! Browser integration of the serial Unit Economics draft model.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use guru_api_client::ApiClient;
use guru_api_client::ApiError;
use guru_contracts::{ProductUnitEconomics, UnitModel, Uuid};
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;

use super::autosave::{Autosave, Failure};
use super::browser_storage::BrowserDraftStorage;

struct Inner {
    api: ApiClient,
    project: Uuid,
    product: Uuid,
    storage: BrowserDraftStorage,
    state: RefCell<Autosave<UnitModel, ApiError>>,
    timer: Cell<Option<TimeoutHandle>>,
    active: Cell<bool>,
    revision: ArcRwSignal<u64>,
    can_save: Box<dyn Fn() -> bool>,
    on_saved: Box<dyn Fn(ProductUnitEconomics)>,
    on_use_saved: Box<dyn Fn(ProductUnitEconomics)>,
}

impl Inner {
    fn cancel_timer(&self) {
        if let Some(timer) = self.timer.take() {
            timer.clear();
        }
    }

    fn notify(&self) {
        self.revision
            .update(|revision| *revision = revision.wrapping_add(1));
    }

    fn schedule(self: &Rc<Self>) {
        self.cancel_timer();
        if !self.active.get() || !(self.can_save)() {
            return;
        }
        let pending = {
            let state = self.state.borrow();
            state
                .next_delay()
                .zip(state.draft().map(|draft| draft.id.clone()))
        };
        let Some((delay, id)) = pending else {
            return;
        };
        let weak = Rc::downgrade(self);
        let scheduled_id = id.clone();
        match set_timeout_with_handle(
            move || {
                if let Some(inner) = weak.upgrade() {
                    inner.timer.take();
                    inner.start_save(&scheduled_id);
                }
            },
            Duration::from_millis(delay.into()),
        ) {
            Ok(timer) => self.timer.set(Some(timer)),
            Err(_) => self.start_save(&id),
        }
    }

    fn start_save(self: &Rc<Self>, id: &str) {
        if !self.active.get() || !(self.can_save)() {
            return;
        }
        let Some(sent) = self.state.borrow_mut().begin_save(id) else {
            return;
        };
        let inner = Rc::clone(self);
        leptos::task::spawn_local(async move {
            let result = inner
                .api
                .save_product_unit_economics(
                    inner.project,
                    inner.product,
                    sent.version,
                    &sent.model,
                )
                .await;
            match result {
                Ok(saved) => {
                    let update = inner.state.borrow_mut().saved(&sent.id, saved.version);
                    if let Some(update) = update {
                        inner.storage.apply(&update);
                    }
                    if (inner.can_save)() {
                        (inner.on_saved)(saved);
                    }
                }
                Err(error) => {
                    let failure = if error.status() == Some(409) {
                        Failure::Conflict(error)
                    } else {
                        Failure::Request(error)
                    };
                    inner.state.borrow_mut().failed(&sent.id, failure);
                }
            }
            inner.notify();
            inner.schedule();
        });
    }

    fn close(&self) {
        self.active.set(false);
        self.cancel_timer();
    }
}

// Outstanding HTTP requests own Inner separately from the mounted form. Dropping
// the last mounted handle cancels the debounce but lets an accepted save finish
// reconciling its own persisted draft through the storage identity check.
struct Mount {
    inner: Rc<Inner>,
}

impl Drop for Mount {
    fn drop(&mut self) {
        self.inner.close();
    }
}

#[derive(Clone)]
pub struct UnitEconomicsAutosave {
    mount: Rc<Mount>,
}

impl UnitEconomicsAutosave {
    pub fn new(
        api: ApiClient,
        user: Uuid,
        project: Uuid,
        product: Uuid,
        can_save: impl Fn() -> bool + 'static,
        on_saved: impl Fn(ProductUnitEconomics) + 'static,
        on_use_saved: impl Fn(ProductUnitEconomics) + 'static,
    ) -> Self {
        let storage = BrowserDraftStorage::unit_economics(
            &user.to_string(),
            &project.to_string(),
            &product.to_string(),
        );
        let state = Autosave::new(storage.read());
        let inner = Rc::new(Inner {
            api,
            project,
            product,
            storage,
            state: RefCell::new(state),
            timer: Cell::new(None),
            active: Cell::new(true),
            revision: ArcRwSignal::new(0),
            can_save: Box::new(can_save),
            on_saved: Box::new(on_saved),
            on_use_saved: Box::new(on_use_saved),
        });
        inner.schedule();
        Self {
            mount: Rc::new(Mount { inner }),
        }
    }

    fn inner(&self) -> &Rc<Inner> {
        &self.mount.inner
    }

    pub fn model(&self, saved: &UnitModel) -> UnitModel {
        let inner = self.inner();
        inner.revision.track();
        inner
            .state
            .borrow()
            .draft()
            .map_or_else(|| saved.clone(), |draft| draft.model.clone())
    }

    pub fn saving(&self) -> bool {
        let inner = self.inner();
        inner.revision.track();
        inner.state.borrow().saving()
    }

    pub fn error(&self) -> Option<ApiError> {
        let inner = self.inner();
        inner.revision.track();
        inner.state.borrow().failure().map(|failure| match failure {
            Failure::Conflict(error) | Failure::Request(error) => error.clone(),
        })
    }

    pub fn change(&self, model: UnitModel, server_version: i64, immediate: bool) {
        let inner = self.inner();
        if !inner.active.get() || !(inner.can_save)() {
            return;
        }
        let id = web_sys::window()
            .expect("browser window")
            .crypto()
            .expect("browser crypto")
            .random_uuid();
        inner
            .state
            .borrow_mut()
            .change(id, model, server_version, immediate, |draft| {
                inner.storage.write(Some(draft))
            });
        inner.notify();
        inner.schedule();
    }

    pub fn retry(&self) {
        let inner = self.inner();
        if !inner.active.get() || !(inner.can_save)() {
            return;
        }
        inner.state.borrow_mut().retry();
        inner.notify();
        inner.schedule();
    }

    pub fn conflict_snapshot(&self) -> Option<ProductUnitEconomics> {
        let error = self.error()?;
        if error.status() != Some(409) {
            return None;
        }
        serde_json::from_value(error.details()?.get("current")?.clone()).ok()
    }

    pub fn use_saved(&self) {
        let inner = self.inner();
        if !inner.active.get() || !(inner.can_save)() {
            return;
        }
        let Some(current) = self.conflict_snapshot() else {
            return;
        };
        inner.storage.write::<UnitModel>(None);
        inner.state.borrow_mut().use_saved();
        (inner.on_use_saved)(current);
        inner.notify();
        inner.schedule();
    }

    /// The form owner closes the mount during route cleanup. An in-flight save
    /// can still reconcile its original storage and the current session cache.
    pub fn close(&self) {
        self.inner().close();
    }
}
