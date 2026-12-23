//! Shared authenticated app header and browser-local theme preference.
use guru_ui::{Button, ButtonVariant};
use leptos::prelude::*;
use leptos_router::{NavigateOptions, components::A, hooks::use_navigate};

use crate::{i18n::t, queries::use_api_queries};

#[cfg(target_arch = "wasm32")]
const THEME_KEY: &str = "guru:theme";
const THEMES: &[&str] = &["system", "light", "dark"];

#[cfg(target_arch = "wasm32")]
fn read_theme() -> &'static str {
    match web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(THEME_KEY).ok().flatten())
        .as_deref()
    {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => "system",
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn read_theme() -> &'static str {
    "system"
}

#[cfg(target_arch = "wasm32")]
fn apply_theme(theme: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Some(root) = window
        .document()
        .and_then(|document| document.document_element())
    {
        if theme == "system" {
            let _ = root.remove_attribute("data-theme");
        } else {
            let _ = root.set_attribute("data-theme", theme);
        }
    }
    if let Ok(Some(storage)) = window.local_storage() {
        if theme == "system" {
            let _ = storage.remove_item(THEME_KEY);
        } else {
            let _ = storage.set_item(THEME_KEY, theme);
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn apply_theme(_theme: &str) {}

#[component]
fn ThemeSwitch() -> impl IntoView {
    let theme = RwSignal::new(read_theme());
    view! {
        <div role="group" aria-label=t("theme.label") class="flex rounded-lg border border-line p-0.5">
            {THEMES.iter().map(|&option| view! {
                <button type="button" aria-pressed=move || if theme.get() == option { "true" } else { "false" }
                    on:click=move |_| { theme.set(option); apply_theme(option); }
                    class="rounded-md px-2 py-1 text-xs text-ink-muted hover:text-ink aria-pressed:bg-brand-soft aria-pressed:font-medium aria-pressed:text-brand">
                    {t(&format!("theme.{option}"))}
                </button>
            }).collect_view()}
        </div>
    }
}

#[component]
pub fn AppHeader() -> impl IntoView {
    let queries = use_api_queries().expect("authenticated API context");
    let cache = queries.cache;
    let user = queries.me.observe(move || Some(cache.auth_epoch()));
    let navigate = use_navigate();
    let logout = Action::new_local(move |(): &()| {
        let queries = queries.clone();
        let navigate = navigate.clone();
        async move {
            let epoch = queries.cache.auth_epoch();
            queries.api().logout().await?;
            if queries.clear_session(epoch) {
                navigate("/login", NavigateOptions::default());
            }
            Ok::<_, guru_api_client::ApiError>(())
        }
    });
    view! {
        <header class="border-b border-line bg-surface">
            <div class="flex min-h-14 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2 sm:px-6">
                <A href="/" attr:class="flex items-center gap-2 font-semibold">
                    <span class="flex h-7 w-7 items-center justify-center rounded-lg bg-brand text-sm text-on-brand">"Г"</span>
                    {t("app.name")}
                </A>
                <div class="flex min-w-0 flex-wrap items-center gap-2 text-sm sm:gap-3">
                    <ThemeSwitch />
                    <span class="min-w-0 break-words text-ink-muted">{move || user.data().map(|user| user.name).unwrap_or_default()}</span>
                    <Button variant=ButtonVariant::Ghost class_name="h-8 px-3" on:click=move |_| { if !logout.pending().get_untracked() { logout.dispatch_local(()); } }>
                        {t("auth.logout")}
                    </Button>
                </div>
            </div>
        </header>
    }
}
