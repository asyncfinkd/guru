//! «Сортировка по «Примерное количество запросов»» of «Ключевые слова
//! компании», shared with «Сравнение · Компания» (same order). Screen state per
//! project, kept in this browser. Port of `analytics/demand-sort.ts`.

use std::{cell::RefCell, collections::HashMap};

use guru_contracts::Uuid;
use leptos::prelude::*;

use super::demand_view::DemandSort;

thread_local! {
    static SORTS: RefCell<HashMap<Uuid, ArcRwSignal<DemandSort>>> = RefCell::default();
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn key(project: Uuid) -> String {
    format!("{project}:analytics:demand-sort")
}

fn read(project: Uuid) -> DemandSort {
    let saved = storage().and_then(|storage| storage.get_item(&key(project)).ok().flatten());
    DemandSort::parse(&saved.unwrap_or_default())
}

/// The order and its setter. Without storage the order stays the default.
pub fn use_demand_sort(project: Uuid) -> (Signal<DemandSort>, Callback<DemandSort>) {
    let sort = SORTS.with(|sorts| {
        sorts
            .borrow_mut()
            .entry(project)
            .or_insert_with(|| ArcRwSignal::new(DemandSort::default()))
            .clone()
    });
    let saved = read(project);
    if sort.get_untracked() != saved {
        sort.set(saved);
    }
    let order = sort.clone();
    let set = Callback::new(move |next: DemandSort| {
        if let Some(storage) = storage() {
            let _ = storage.set_item(&key(project), next.as_str());
        }
        sort.set(read(project));
    });
    (Signal::derive(move || order.get()), set)
}
