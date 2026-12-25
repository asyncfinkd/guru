use leptos::{context::Provider, html, prelude::*};
use serde::{Serialize, de::DeserializeOwned};
use std::{cell::RefCell, collections::HashMap, marker::PhantomData};

#[derive(Clone)]
struct ScopeKey(Option<String>);

#[derive(Clone)]
struct ProjectIdentity(Option<String>);

// Like the React tab-local cache, shared preferences survive route remounts if
// browser storage is unavailable. Owned signals remain valid across route owners.
thread_local! {
    static PREFERENCES: RefCell<HashMap<String, ArcRwSignal<Option<String>>>> = RefCell::new(HashMap::new());
}

/// JavaScript `encodeURIComponent`.
pub fn encode_component(value: &str) -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut encoded = String::new();
    for &byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    encoded
}

fn child_scope(scope: Option<String>, name: Option<&str>) -> Option<String> {
    scope.map(|scope| match name.filter(|name| !name.is_empty()) {
        Some(name) => format!("{scope}/{}", encode_component(name)),
        None => scope,
    })
}

fn storage_key(scope: Option<String>, name: Option<&str>) -> Option<String> {
    let name = name.filter(|name| !name.is_empty())?;
    scope.map(|scope| format!("guru:disclosure:{scope}/{}", encode_component(name)))
}

#[component]
pub fn ProjectDisclosureScope(
    #[prop(optional, into)] user_id: Option<String>,
    #[prop(into)] project_id: String,
    children: Children,
) -> impl IntoView {
    let identity = user_id.filter(|id| !id.is_empty()).map(|user_id| {
        serde_json::to_string(&[user_id, project_id]).expect("serialize string array")
    });
    view! {
        <Provider value=ProjectIdentity(identity.clone())>
            <Provider value=ScopeKey(identity)>{children()}</Provider>
        </Provider>
    }
}

#[component]
pub fn DisclosureScope(
    #[prop(optional, into)] name: Option<String>,
    children: Children,
) -> impl IntoView {
    let scope = use_context::<ScopeKey>().and_then(|scope| scope.0);
    view! {
        <Provider value=ScopeKey(child_scope(scope, name.as_deref()))>{children()}</Provider>
    }
}

pub fn project_disclosure_identity() -> Option<String> {
    use_context::<ProjectIdentity>().and_then(|identity| identity.0)
}

pub fn disclosure_storage_key(name: Option<&str>) -> Option<String> {
    storage_key(use_context::<ScopeKey>().and_then(|scope| scope.0), name)
}

#[derive(Clone)]
pub struct DisclosurePreference<T> {
    key: Option<String>,
    raw: ArcRwSignal<Option<String>>,
    value_type: PhantomData<T>,
}

impl<T: Serialize + DeserializeOwned> DisclosurePreference<T> {
    pub fn get(&self) -> Option<T> {
        self.raw
            .get()
            .and_then(|value| serde_json::from_str(&value).ok())
    }

    pub fn set(&self, value: T) {
        if let Ok(value) = serde_json::to_string(&value) {
            if let Some(key) = &self.key {
                persist(key, &value);
            }
            self.raw.set(Some(value));
        }
    }
}

/// Generic preference supporting booleans, selected objects, and explicit
/// null values, scoped exactly like the React application.
pub fn disclosure_preference<T: Serialize + DeserializeOwned>(
    name: Option<&str>,
) -> DisclosurePreference<T> {
    let key = disclosure_storage_key(name);
    let raw = match &key {
        Some(key) => PREFERENCES.with(|preferences| {
            preferences
                .borrow_mut()
                .entry(key.clone())
                .or_insert_with(|| ArcRwSignal::new(read(key)))
                .clone()
        }),
        None => ArcRwSignal::new(None),
    };
    DisclosurePreference {
        key,
        raw,
        value_type: PhantomData,
    }
}

#[cfg(target_arch = "wasm32")]
fn read(key: &str) -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(key)
        .ok()
        .flatten()
}

#[cfg(not(target_arch = "wasm32"))]
fn read(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn persist(key: &str, value: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn persist(_key: &str, _value: &str) {}

/// Native details with the same preference key and manual/programmatic distinction
/// as React. Clicking links, nested details or other interactive controls does
/// not record a change. Programmatically revealing a detail never persists it.
#[component]
pub fn Disclosure(
    #[prop(optional, into)] preference: Option<String>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(default = false.into(), into)] open: Signal<bool>,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(default = true)] scope_children: bool,
    #[prop(optional)] on_toggle: Option<Callback<bool>>,
    #[prop(optional)] on_manual_toggle: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let name = preference.or_else(|| id.clone());
    let saved = disclosure_preference::<bool>(name.as_deref());
    let current = saved.clone();
    let node = NodeRef::<html::Details>::new();
    let manual = StoredValue::new(None::<bool>);
    let child_name = if scope_children { name } else { None };
    view! {
        <details
            id=id
            node_ref=node
            open=move || current.get().unwrap_or_else(|| open.get())
            class=move || class_name.get().to_string()
            on:click=move |event| {
                if let Some(details) = node.get_untracked() && manual_activation(&event, &details) { manual.set_value(Some(!details.open())); }
            }
            on:toggle=move |_| {
                if let Some(details) = node.get_untracked() {
                    let next = details.open();
                    if manual.get_value() == Some(next) {
                        saved.set(next);
                        if let Some(callback) = on_manual_toggle { callback.run(next); }
                    }
                    manual.set_value(None);
                    if let Some(callback) = on_toggle { callback.run(next); }
                }
            }
        >
            <DisclosureScope name=child_name.unwrap_or_default()>{children()}</DisclosureScope>
        </details>
    }
}

/// Whether a click on the summary will open or close the disclosure itself.
/// Also for native details that keep their state elsewhere.
#[cfg(target_arch = "wasm32")]
pub fn manual_activation(
    event: &web_sys::MouseEvent,
    details: &web_sys::HtmlDetailsElement,
) -> bool {
    use wasm_bindgen::JsCast;
    if event.default_prevented() {
        return false;
    }
    let Some(target) = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
    else {
        return false;
    };
    let summary = target.closest("summary").ok().flatten();
    let parent = summary.and_then(|summary| summary.parent_element());
    parent.is_some_and(|parent| parent.is_same_node(Some(details)))
        && target
            .closest("a, button, input, select, textarea, label, [role=button]")
            .ok()
            .flatten()
            .is_none()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn manual_activation(
    _event: &leptos::web_sys::MouseEvent,
    _details: &leptos::web_sys::HtmlDetailsElement,
) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_match_react_encode_uri_component_and_project_scope() {
        let encoded = encode_component("a b/Коза:!~*'()");
        assert_eq!(encoded, "a%20b%2F%D0%9A%D0%BE%D0%B7%D0%B0%3A!~*'()");
        let scope = child_scope(
            Some("[\"user\",\"project\"]".into()),
            Some("gates/analytics"),
        );
        assert_eq!(
            storage_key(scope, Some("product:goat")),
            Some("guru:disclosure:[\"user\",\"project\"]/gates%2Fanalytics/product%3Agoat".into())
        );
        assert_eq!(storage_key(None, Some("a")), None);
        assert_eq!(storage_key(Some("scope".into()), None), None);
    }
}
