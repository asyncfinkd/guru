//! «Экспорт структуры и контента» and «Экспорт всего проекта» (React
//! `features/gates/gate-exports.tsx`, docs/domain/03 «Gate header exports»): the
//! server assembles the JSON file; the browser saves it under the server's name.

use std::sync::Arc;

use guru_api_client::{ApiError, JsonAttachment};
use guru_contracts::{GateDefinition, Uuid};
use guru_ui::{Button, ButtonVariant};
use leptos::prelude::*;

use super::export_format::{attachment_name, file_size, seconds};
use crate::{
    i18n::{Options, t, translate},
    queries::use_api_queries,
};

#[derive(Clone)]
struct Downloaded {
    bytes: Arc<Vec<u8>>,
    name: String,
}

impl Downloaded {
    fn new<T>(file: JsonAttachment<T>, fallback: &str) -> Self {
        Self {
            name: attachment_name(file.content_disposition.as_deref(), fallback),
            bytes: Arc::new(file.bytes),
        }
    }

    fn save(&self) {
        browser::save(&self.bytes, &self.name);
    }
}

#[derive(Clone)]
enum Panel {
    Progress,
    Done {
        file: Downloaded,
        gates: u32,
        ms: f64,
    },
    Error(String),
}

fn export(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("gates.export.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

fn message(error: &ApiError) -> String {
    error
        .server_message()
        .map(str::to_owned)
        .unwrap_or_else(|| t("errors.generic"))
}

#[component]
pub fn GateExports(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let api = StoredValue::new_local(queries.api().clone());
    let label = format!("{}. {}", gate.display_number, gate.title);
    let slug = gate.slug;
    let panel = RwSignal::new(None::<Panel>);
    let progress = Memo::new(move |_| panel.with(|panel| matches!(panel, Some(Panel::Progress))));
    // Leaving the page does not cancel an export: the file is still saved.
    let export_gate = move |_| {
        let api = api.get_value();
        leptos::task::spawn_local(async move {
            match api.export_gate(project, slug).await {
                Ok(file) => Downloaded::new(file, &format!("{}.json", slug.as_str())).save(),
                Err(error) => {
                    browser::alert(&export("gateFailed", &[("error", &message(&error))]));
                }
            }
        });
    };
    let export_project = move |_| {
        if progress.get_untracked() {
            return;
        }
        let started = browser::now();
        panel.set(Some(Panel::Progress));
        let api = api.get_value();
        leptos::task::spawn_local(async move {
            let result = match api.export_project(project).await {
                Ok(file) => {
                    let gates = file.data.gate_count;
                    let file = Downloaded::new(file, "guru-project-all.json");
                    file.save();
                    Panel::Done {
                        file,
                        gates,
                        ms: browser::now() - started,
                    }
                }
                Err(error) => Panel::Error(message(&error)),
            };
            let _ = panel.try_set(Some(result));
        });
    };
    let shown = Memo::new(move |_| panel.with(Option::is_some));
    view! {
        <div class="mt-4 flex flex-col gap-3">
            <div class="flex flex-wrap gap-2">
                <Button variant=ButtonVariant::Secondary attr:title=export("gateTitle", &[("gate", &label)])
                    attr:aria-label=export("gateLabel", &[("gate", &label)]) on:click=export_gate>
                    {export("gate", &[])}
                </Button>
                <Button variant=ButtonVariant::Secondary attr:title=export("projectTitle", &[])
                    attr:aria-label=export("projectLabel", &[]) attr:disabled=move || progress.get()
                    on:click=export_project>
                    {export("project", &[])}
                </Button>
            </div>
            <Show when=move || shown.get()>
                <section role="status" aria-live="polite"
                    class="flex max-w-xl flex-col gap-1 rounded-lg border border-line bg-surface px-4 py-3 text-sm">
                    {move || panel.get().map(|current| panel_body(current, panel))}
                </section>
            </Show>
        </div>
    }
    .into_any()
}

fn panel_body(current: Panel, panel: RwSignal<Option<Panel>>) -> impl IntoView {
    let close = move || {
        view! {
            <Button variant=ButtonVariant::Ghost on:click=move |_| panel.set(None)>{export("close", &[])}</Button>
        }
    };
    match current {
        Panel::Progress => view! {
            <strong>{export("progressTitle", &[])}</strong>
            <p class="text-ink-muted">{export("progressLine", &[])}</p>
        }
        .into_any(),
        Panel::Done { file, gates, ms } => {
            let (unit, n) = file_size(file.bytes.len());
            let size = export(unit, &[("n", &n)]);
            let title = export("doneTitle", &[("file", &file.name), ("size", &size)]);
            view! {
                <strong>{title}</strong>
                <p class="text-ink-muted">{export("doneLine", &[])}</p>
                <p class="text-ink-muted">
                    {export("summary", &[("count", &gates.to_string()), ("seconds", &seconds(ms))])}
                </p>
                <div class="mt-2 flex flex-wrap gap-2">
                    <Button variant=ButtonVariant::Secondary on:click=move |_| file.save()>{export("again", &[])}</Button>
                    {close()}
                </div>
            }
            .into_any()
        }
        Panel::Error(error) => view! {
            <strong class="text-status-problem">{export("errorTitle", &[])}</strong>
            <p class="text-ink-muted">{export("errorLine", &[("error", &error)])}</p>
            <p class="text-ink-muted">{export("unchanged", &[])}</p>
            <div class="mt-2 flex flex-wrap gap-2">{close()}</div>
        }
        .into_any(),
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = performance)]
        pub fn now() -> f64;
    }

    pub fn alert(message: &str) {
        if let Some(window) = web_sys::window() {
            let _ = window.alert_with_message(message);
        }
    }

    pub fn save(bytes: &[u8], name: &str) {
        let _ = try_save(bytes, name);
    }

    fn try_save(bytes: &[u8], name: &str) -> Result<(), JsValue> {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or(JsValue::NULL)?;
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("application/json");
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let anchor = document
            .create_element("a")?
            .unchecked_into::<web_sys::HtmlAnchorElement>();
        anchor.set_href(&url);
        anchor.set_download(name);
        anchor.set_rel("noopener");
        document
            .body()
            .ok_or(JsValue::NULL)?
            .append_child(&anchor)?;
        anchor.click();
        anchor.remove();
        leptos::prelude::set_timeout(
            move || {
                let _ = web_sys::Url::revoke_object_url(&url);
            },
            std::time::Duration::from_millis(1500),
        );
        Ok(())
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod browser {
    pub fn now() -> f64 {
        0.0
    }
    pub fn alert(_message: &str) {}
    pub fn save(_bytes: &[u8], _name: &str) {}
}
