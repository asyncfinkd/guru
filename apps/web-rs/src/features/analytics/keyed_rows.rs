//! Row order of an editable table, as React keeps it. A saved value can sort
//! its row elsewhere while another cell of the table has the focus or a button
//! is being pressed. React then moves only the rows that go behind an earlier
//! one, ignores the blur that the move causes and gives the focus back.
//!
//! `<For>` over [`KeyedRows::mounted`] therefore only adds and removes rows;
//! their order is applied here.

use std::collections::HashMap;

use leptos::{html, prelude::*, wasm_bindgen::JsCast};

use super::demand_view::slots;
use crate::forms::blur::moving;

type Elements = HashMap<String, web_sys::Element>;

#[derive(Clone, Copy)]
pub struct KeyedRows {
    order: Memo<Vec<String>>,
    mounted: Memo<Vec<String>>,
    elements: RwSignal<Elements, LocalStorage>,
}

impl KeyedRows {
    pub fn new(order: Memo<Vec<String>>) -> Self {
        let mounted = Memo::new(move |previous: Option<&Vec<String>>| {
            order.with(|order| slots(previous.map_or(&[], Vec::as_slice), order))
        });
        let rows = Self {
            order,
            mounted,
            elements: RwSignal::new_local(HashMap::new()),
        };
        Effect::new(move |_| {
            rows.order.with(|order| {
                rows.elements.with(|elements| {
                    // A new row reports its element when it is mounted.
                    let ordered: Option<Vec<_>> =
                        order.iter().map(|key| elements.get(key).cloned()).collect();
                    if let Some(ordered) = ordered {
                        moving(|| place(&ordered));
                    }
                });
            });
        });
        rows
    }

    /// The keys to render; their places are only slots (see [`slots`]).
    pub fn mounted(self) -> Vec<String> {
        self.mounted.get()
    }

    /// The node reference of the row's element.
    pub fn row<E>(self, key: String) -> NodeRef<E>
    where
        E: html::ElementType + 'static,
        E::Output: JsCast + Clone + 'static,
    {
        let node = NodeRef::<E>::new();
        let id = key.clone();
        node.on_load(move |element| {
            self.elements.update(|elements| {
                elements.insert(id, element.unchecked_into());
            });
        });
        on_cleanup(move || {
            self.elements
                .try_update_untracked(|elements| elements.remove(&key));
        });
        node
    }
}

/// Put sibling rows into `order`, moving the rows that React would move.
fn place(order: &[web_sys::Element]) {
    let Some(parent) = order.first().and_then(|row| row.parent_node()) else {
        return;
    };
    let positions = js_sys::Map::new();
    for (i, row) in order.iter().enumerate() {
        positions.set(row, &(i as u32).into());
    }
    // Where each row is now, and what follows the last one.
    let mut current = vec![0; order.len()];
    let mut index = 0;
    let mut end = None;
    let mut child = parent.first_child();
    while let Some(node) = child {
        child = node.next_sibling();
        if let Some(i) = positions.get(&node).as_f64() {
            current[i as usize] = index;
            index += 1;
            end = child.clone();
        }
    }
    let mut last = 0;
    let stays: Vec<bool> = current
        .into_iter()
        .map(|index| {
            let stays = index >= last;
            last = last.max(index);
            stays
        })
        .collect();
    if stays.iter().all(|stays| *stays) {
        return;
    }
    let focused = document()
        .active_element()
        .filter(|element| order.iter().any(|row| row.contains(Some(element))));
    let mut next = end;
    for (row, stays) in order.iter().zip(stays).rev() {
        if !stays {
            let _ = parent.insert_before(row, next.as_ref());
        }
        next = Some(row.clone().into());
    }
    if let Some(element) =
        focused.and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        && document().active_element().as_ref() != Some(element.as_ref())
    {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = element.focus_with_options(&options);
    }
}
