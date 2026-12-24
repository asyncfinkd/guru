//! A change that is saved after a pause in the typing, or at once when its form
//! leaves the page.

use std::{cell::RefCell, rc::Rc, time::Duration};

use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;

type Commit = Box<dyn FnOnce()>;
type Pending = Rc<RefCell<Option<(Option<TimeoutHandle>, Commit)>>>;

#[derive(Clone, Copy)]
pub struct Later(StoredValue<Pending, LocalStorage>);

fn take(pending: &Pending) -> Option<Commit> {
    let (timer, commit) = pending.borrow_mut().take()?;
    if let Some(timer) = timer {
        timer.clear();
    }
    Some(commit)
}

impl Later {
    pub fn new() -> Self {
        let pending = Pending::default();
        let left = StoredValue::new_local(pending.clone());
        on_cleanup(move || {
            if let Some(commit) = left.try_get_value().as_ref().and_then(take) {
                commit();
            }
        });
        Self(StoredValue::new_local(pending))
    }

    /// Drop the change that waits.
    pub fn cancel(self) {
        drop(take(&self.0.get_value()));
    }

    /// `commit` instead of the change that waits, after `pause`.
    pub fn schedule(self, pause: Duration, commit: impl FnOnce() + 'static) {
        self.cancel();
        let pending = self.0.get_value();
        *pending.borrow_mut() = Some((None, Box::new(commit)));
        let due = pending.clone();
        let timer = set_timeout_with_handle(
            move || {
                if let Some(commit) = take(&due) {
                    commit();
                }
            },
            pause,
        );
        if let Some(waiting) = pending.borrow_mut().as_mut() {
            waiting.0 = timer.ok();
        }
    }
}
