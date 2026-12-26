//! The release notice in docs/DEPLOY.md «Новая версия».

use std::time::Duration;

use gloo_timers::{callback::Interval, future::TimeoutFuture};
use guru_api_client::ApiClient;
use leptos::{
    ev, html,
    leptos_dom::helpers::{set_interval_with_handle, window_event_listener},
    portal::Portal,
    prelude::*,
};
use wasm_bindgen::{JsCast, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCache, RequestInit, Response, VisibilityState};

use crate::{app::BUILD_ID, i18n::t};

const CHECK_INTERVAL: Duration = Duration::from_secs(30);
const SAVE_GRACE_MS: u32 = 700;
const MUTATION_POLL_MS: u32 = 50;

async fn deployed_build() -> Option<String> {
    let options = RequestInit::new();
    options.set_cache(RequestCache::NoStore);
    let request = Request::new_with_str_and_init(
        &format!("/version.json?t={}", js_sys::Date::now()),
        &options,
    )
    .ok()?;
    request.headers().set("Accept", "application/json").ok()?;
    let response: Response = JsFuture::from(window().fetch_with_request(&request))
        .await
        .ok()?
        .dyn_into()
        .ok()?;
    if !response.ok() {
        return None;
    }
    let text = JsFuture::from(response.text().ok()?)
        .await
        .ok()?
        .as_string()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let build = value.get("build")?.as_str()?;
    (!build.trim().is_empty()).then(|| build.to_owned())
}

#[component]
pub fn NewVersionGate(api: Option<ApiClient>) -> impl IntoView {
    let api = StoredValue::new_local(api);
    let found = RwSignal::new(false);
    if !cfg!(debug_assertions) {
        let running = RwSignal::new(false);
        Effect::new(move |_| {
            if found.get() {
                return;
            }
            let check = move || {
                if document().visibility_state() != VisibilityState::Visible
                    || running.get_untracked()
                {
                    return;
                }
                running.set(true);
                leptos::task::spawn_local(async move {
                    if deployed_build()
                        .await
                        .is_some_and(|build| build != BUILD_ID)
                    {
                        found.try_set(true);
                    }
                    running.try_set(false);
                });
            };
            check();
            let timer = set_interval_with_handle(check, CHECK_INTERVAL).ok();
            let focus = window_event_listener(ev::focus, move |_| check());
            let online = window_event_listener(ev::online, move |_| check());
            let visible = Closure::<dyn FnMut()>::new(check);
            let _ = document().add_event_listener_with_callback(
                "visibilitychange",
                visible.as_ref().unchecked_ref(),
            );
            let visible = StoredValue::new_local(visible);
            on_cleanup(move || {
                if let Some(timer) = timer {
                    timer.clear();
                }
                focus.remove();
                online.remove();
                visible.with_value(|callback| {
                    let _ = document().remove_event_listener_with_callback(
                        "visibilitychange",
                        callback.as_ref().unchecked_ref(),
                    );
                });
            });
        });
    }
    move || {
        found
            .get()
            .then(|| view! { <Portal><NewVersionDialog api /></Portal> })
    }
}

fn block_app() {
    if let Some(root) = document().get_element_by_id("root") {
        let _ = root.set_attribute("inert", "");
        let _ = root.set_attribute("aria-hidden", "true");
    }
    let overflow = document().body().and_then(|body| {
        let style = body.style();
        let previous = style.get_property_value("overflow").ok();
        let _ = style.set_property("overflow", "hidden");
        previous
    });
    on_cleanup(move || {
        if let Some(root) = document().get_element_by_id("root") {
            let _ = root.remove_attribute("inert");
            let _ = root.remove_attribute("aria-hidden");
        }
        if let Some((body, overflow)) = document().body().zip(overflow.as_deref()) {
            let _ = body.style().set_property("overflow", overflow);
        }
    });
}

#[component]
fn NewVersionDialog(api: StoredValue<Option<ApiClient>, LocalStorage>) -> impl IntoView {
    block_app();
    let requested = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let button = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if let Some(button) = button.get() {
            let _ = button.focus();
        }
    });
    let reload = move |_| {
        if requested.get_untracked() {
            return;
        }
        requested.set(true);
        let api = api.get_value();
        leptos::task::spawn_local(async move {
            let pending = move || api.as_ref().is_some_and(ApiClient::has_pending_mutations);
            let indicator = pending.clone();
            saving.set(indicator());
            let update = Interval::new(MUTATION_POLL_MS, move || {
                saving.try_set(indicator());
            });
            TimeoutFuture::new(SAVE_GRACE_MS).await;
            while pending() {
                TimeoutFuture::new(MUTATION_POLL_MS).await;
            }
            drop(update);
            let _ = window().location().reload();
        });
    };
    let label = move || {
        t(if !requested.get() {
            "newVersion.reload"
        } else if saving.get() {
            "newVersion.saving"
        } else {
            "newVersion.reloading"
        })
    };
    view! {
        <div
            class="fixed inset-0 z-[1000] flex items-center justify-center bg-ink/40 p-4 backdrop-blur-sm motion-safe:animate-[guru-fade_200ms_ease-out]"
            on:keydown=move |event| {
                if matches!(event.key().as_str(), "Escape" | "Tab") {
                    event.prevent_default();
                    if let Some(button) = button.get_untracked() {
                        let _ = button.focus();
                    }
                }
            }
        >
            <div
                role="alertdialog" aria-modal="true"
                aria-labelledby="new-version-title" aria-describedby="new-version-text"
                class="w-full max-w-md overflow-hidden rounded-2xl border border-line bg-surface shadow-2xl motion-safe:animate-[guru-pop_260ms_cubic-bezier(0.2,0.9,0.3,1.2)]"
            >
                <div class="flex flex-col items-center gap-3 bg-brand-soft px-8 pt-8 pb-6 text-center">
                    <span class="flex h-14 w-14 items-center justify-center rounded-full bg-brand text-on-brand shadow-lg">
                        <svg viewBox="0 0 24 24" class="h-7 w-7" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path stroke-linecap="round" stroke-linejoin="round" d="M12 3l1.9 4.6L18.5 9l-4.6 1.9L12 15.5l-1.9-4.6L5.5 9l4.6-1.4z" />
                            <path stroke-linecap="round" stroke-linejoin="round" d="M18 15l.8 1.9 1.9.8-1.9.8L18 20.4l-.8-1.9-1.9-.8 1.9-.8z" />
                        </svg>
                    </span>
                    <h2 id="new-version-title" class="text-xl font-semibold text-ink">{t("newVersion.title")}</h2>
                </div>
                <div class="flex flex-col gap-5 px-8 pt-5 pb-8 text-center">
                    <p id="new-version-text" class="text-sm leading-relaxed text-ink-muted">{t("newVersion.text")}</p>
                    <button node_ref=button type="button" disabled=move || requested.get() on:click=reload
                        class="inline-flex h-11 w-full items-center justify-center gap-2 rounded-lg bg-brand px-4 text-sm font-semibold text-on-brand transition-colors hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand disabled:cursor-wait disabled:opacity-80"
                    >
                        <svg viewBox="0 0 24 24"
                            class=move || if requested.get() { "h-4 w-4 motion-safe:animate-spin" } else { "h-4 w-4" }
                            fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path stroke-linecap="round" stroke-linejoin="round" d="M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5" />
                        </svg>
                        {label}
                    </button>
                    <p class="text-xs text-ink-faint">{t("newVersion.note")}</p>
                </div>
            </div>
        </div>
    }
}
