use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};

use leptos::{
    ev,
    leptos_dom::helpers::{
        WindowListenerHandle, window_event_listener, window_event_listener_untyped,
    },
    prelude::*,
};

use super::{NavigatorState, storage_key};

const CHANGE_EVENT: &str = "guru:navigator";

thread_local! {
    static STORES: RefCell<HashMap<String, Weak<Inner>>> = RefCell::new(HashMap::new());
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn read_raw(key: &str) -> Result<Option<String>, ()> {
    storage().ok_or(())?.get_item(key).map_err(|_| ())
}

#[derive(Clone)]
struct Snapshot {
    key: String,
    last_raw: Arc<Mutex<Option<String>>>,
    state: ArcRwSignal<NavigatorState>,
}

impl Snapshot {
    fn new(key: String) -> Self {
        let raw = read_raw(&key).ok().flatten();
        Self {
            state: ArcRwSignal::new(NavigatorState::from_storage(raw.as_deref())),
            last_raw: Arc::new(Mutex::new(raw)),
            key,
        }
    }

    fn refresh(&self) {
        let Ok(raw) = read_raw(&self.key) else {
            // Keep the last in-memory preference while storage is inaccessible.
            return;
        };
        let mut last_raw = self.last_raw.lock().expect("navigator raw state");
        if *last_raw == raw {
            return;
        }
        let state = NavigatorState::from_storage(raw.as_deref());
        *last_raw = raw;
        drop(last_raw);
        if self.state.get_untracked() != state {
            self.state.set(state);
        }
    }

    fn update(&self, change: impl FnOnce(&mut NavigatorState)) {
        // Incorporate a write from another tab even if its storage event has
        // not reached this page yet.
        self.refresh();
        let previous = self.state.get_untracked();
        let mut next = previous.clone();
        change(&mut next);
        if previous == next {
            return;
        }
        if let Ok(encoded) = serde_json::to_string(&next)
            && storage().is_some_and(|storage| storage.set_item(&self.key, &encoded).is_ok())
        {
            *self.last_raw.lock().expect("navigator raw state") = Some(encoded);
        }
        self.state.set(next);
        if let Some(window) = web_sys::window()
            && let Ok(event) = web_sys::Event::new(CHANGE_EVENT)
        {
            let _ = window.dispatch_event(&event);
        }
    }
}

struct Inner {
    snapshot: Snapshot,
    listeners: Vec<WindowListenerHandle>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        for listener in self.listeners.drain(..) {
            listener.remove();
        }
    }
}

/// A project-scoped reactive preference shared by all consumers in one tab.
/// Browser events synchronize other tabs and legacy consumers. The last
/// mounted handle removes its listeners.
#[derive(Clone)]
pub struct NavigatorStore(Arc<Inner>);

impl NavigatorStore {
    pub fn for_project(project_id: &str) -> Self {
        let key = storage_key(project_id);
        let existing = STORES.with(|stores| {
            let mut stores = stores.borrow_mut();
            stores.retain(|_, entry| entry.strong_count() > 0);
            stores.get(&key).and_then(Weak::upgrade)
        });
        if let Some(existing) = existing {
            existing.snapshot.refresh();
            return Self(existing);
        }
        let snapshot = Snapshot::new(key.clone());
        let storage_snapshot = snapshot.clone();
        let change_snapshot = snapshot.clone();
        let listeners = vec![
            window_event_listener(ev::storage, move |event| {
                if event.key().is_none_or(|key| key == storage_snapshot.key) {
                    storage_snapshot.refresh();
                }
            }),
            window_event_listener_untyped(CHANGE_EVENT, move |_| change_snapshot.refresh()),
        ];
        let inner = Arc::new(Inner {
            snapshot,
            listeners,
        });
        STORES.with(|stores| stores.borrow_mut().insert(key, Arc::downgrade(&inner)));
        Self(inner)
    }

    pub fn state(&self) -> NavigatorState {
        self.0.snapshot.state.get()
    }

    pub fn state_untracked(&self) -> NavigatorState {
        self.0.snapshot.state.get_untracked()
    }

    pub fn update(&self, change: impl FnOnce(&mut NavigatorState)) {
        self.0.snapshot.update(change);
    }
}
