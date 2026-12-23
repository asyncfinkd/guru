//! React's uncontrolled forms (`defaultValue`, read with `FormData` on submit).

use chrono::NaiveDate;
use guru_api_client::ApiError;
use leptos::{ev::SubmitEvent, html, prelude::*, wasm_bindgen::JsCast};
use serde::de::DeserializeOwned;

use super::serial_save::js_trim;

/// A form field accepts values which the API refuses with a plain 422 and the
/// typed request cannot hold, such as an empty date: the same generic error.
pub fn refused() -> ApiError {
    ApiError::Http {
        status: 422,
        body: None,
        retry_after: None,
    }
}

/// The trimmed values of a submitted form.
pub struct FormValues(web_sys::FormData);

impl FormValues {
    /// Take over the submit event and read its form.
    pub fn submitted(event: &SubmitEvent) -> Option<Self> {
        event.prevent_default();
        let form = event
            .current_target()?
            .dyn_into::<web_sys::HtmlFormElement>()
            .ok()?;
        web_sys::FormData::new_with_form(&form).ok().map(Self)
    }
    pub fn get(&self, name: &str) -> String {
        js_trim(&self.0.get(name).as_string().unwrap_or_default()).to_owned()
    }
    pub fn optional(&self, name: &str) -> Option<String> {
        Some(self.get(name)).filter(|value| !value.is_empty())
    }
    /// A checked checkbox.
    pub fn has(&self, name: &str) -> bool {
        self.0.has(name)
    }
    pub fn date(&self, name: &str) -> Result<NaiveDate, ApiError> {
        self.get(name).parse().map_err(|_| refused())
    }
    /// An option value or another plain string of the API.
    pub fn choice<T: DeserializeOwned>(&self, name: &str) -> Result<T, ApiError> {
        serde_json::from_value(self.get(name).into()).map_err(|_| refused())
    }
}

/// `<input defaultValue>`: a later value reaches the input only while it has
/// never held one.
#[component]
pub fn DefaultInput(
    #[prop(into)] name: String,
    input_type: &'static str,
    #[prop(into)] value: Signal<String>,
    class: &'static str,
    #[prop(optional)] required: bool,
    #[prop(optional_no_strip)] min: Option<&'static str>,
    #[prop(optional_no_strip)] max: Option<&'static str>,
    #[prop(optional_no_strip)] step: Option<&'static str>,
    #[prop(optional_no_strip)] maxlength: Option<&'static str>,
) -> impl IntoView {
    let node = NodeRef::<html::Input>::new();
    node.on_load(move |input| {
        let initial = value.get_untracked();
        if !initial.is_empty() {
            input.set_value(&initial);
        }
    });
    view! {
        <input node_ref=node name=name type=input_type required=required value=move || value.get()
            class=class min=min max=max step=step maxlength=maxlength />
    }
}

/// `<select defaultValue>`: only its first value counts. Without a matching
/// option the first one stays selected.
#[component]
pub fn DefaultSelect(
    name: String,
    #[prop(into)] value: String,
    class: &'static str,
    #[prop(optional)] required: bool,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    node.on_load(move |select| {
        let options = select.options();
        let found = (0..options.length()).find(|index| {
            options
                .item(*index)
                .and_then(|option| option.dyn_into::<web_sys::HtmlOptionElement>().ok())
                .is_some_and(|option| option.value() == value)
        });
        if let Some(index) = found {
            select.set_selected_index(index as i32);
        }
    });
    view! {
        <select node_ref=node name=name class=class required=required disabled=disabled>{children()}</select>
    }
}
