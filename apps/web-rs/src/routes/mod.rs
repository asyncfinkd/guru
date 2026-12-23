//! Canonical routing entry points. F05 and individual gate workstreams supply the real screens.

#[cfg(target_arch = "wasm32")]
pub mod analytics;
pub mod auth;
pub mod header;
pub mod projects;
pub use auth::{AuthGuard, LoginRoute, RegisterRoute};
pub mod shell;
pub mod sidebar_anchors;
#[cfg(target_arch = "wasm32")]
pub mod starting_point;

use leptos::prelude::*;
use leptos_router::{NavigateOptions, components::Redirect, hooks::use_params_map};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::{AppConfig, BUILD_ID, i18n::t, queries::use_api_queries};

/// The seven gate routes and calendar alias follow the existing React router/API contract.
pub const GATE_SLUGS: &[&str] = &[
    "starting-point",
    "analytics",
    "traffic-readiness",
    "implementation",
    "evaluation",
    "forecasting",
    "reports",
];

const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

fn project_gate(project: &str, gate: &str) -> String {
    format!(
        "/projects/{}/gates/{gate}",
        utf8_percent_encode(project, PATH_SEGMENT)
    )
}

fn replace_navigation() -> NavigateOptions {
    NavigateOptions {
        replace: true,
        ..Default::default()
    }
}

/// Developer-only foundation marker; replaced by actual migration screens.
#[component]
fn FoundationRoute(route: &'static str) -> impl IntoView {
    let config = expect_context::<AppConfig>();
    view! {
        <main class="min-h-screen bg-canvas text-ink p-10"
            data-route=route data-build-id=BUILD_ID data-api-origin=config.api_origin>
            <p class="text-ink-muted" role="status">"GURU · Rust frontend foundation"</p>
        </main>
    }
}

#[component]
pub fn ProjectsRoute() -> impl IntoView {
    view! { <AuthGuard><projects::ProjectsPage /></AuthGuard> }
}

#[component]
pub fn ProjectLayout() -> impl IntoView {
    let params = use_params_map();
    view! {
        <AuthGuard>
            <div class="contents" data-project-id=move || params.read().get("projectId")>
                <shell::ProjectShell />
            </div>
        </AuthGuard>
    }
}

#[component]
pub fn ProjectIndexRoute() -> impl IntoView {
    let project = use_params_map().read().get("projectId").unwrap_or_default();
    view! { <Redirect path=project_gate(&project, "starting-point") options=replace_navigation() /> }
}

#[component]
pub fn PassportRoute() -> impl IntoView {
    view! { <FoundationRoute route="passport" /> }
}

#[component]
pub fn GateRoute() -> impl IntoView {
    let params = use_params_map();
    move || {
        let project = params.read().get("projectId").unwrap_or_default();
        let gate = params.read().get("gateSlug").unwrap_or_default();
        if gate == "calendar" {
            let path = format!(
                "{}#marketing-calendar",
                project_gate(&project, "implementation")
            );
            view! { <Redirect path=path options=replace_navigation() /> }.into_any()
        } else if cfg!(target_arch = "wasm32") && gate == "analytics" {
            analytics_gate()
        } else if cfg!(target_arch = "wasm32") && gate == "starting-point" {
            starting_point_gate()
        } else if GATE_SLUGS.contains(&gate.as_str()) {
            view! { <div data-gate-slug=gate><FoundationRoute route="gate" /></div> }.into_any()
        } else {
            view! { <GateNotFound /> }.into_any()
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn analytics_gate() -> AnyView {
    // The real Unit Economics view exposes its own route marker with the same
    // build and API identity as the remaining foundation placeholders.
    let config = expect_context::<AppConfig>();
    view! {
        <div data-route="gate-unit-economics" data-gate-slug="analytics" data-build-id=BUILD_ID
            data-api-origin=config.api_origin>
            <analytics::AnalyticsGate />
        </div>
    }
    .into_any()
}

#[cfg(not(target_arch = "wasm32"))]
fn analytics_gate() -> AnyView {
    view! { <FoundationRoute route="gate" /> }.into_any()
}

#[cfg(target_arch = "wasm32")]
fn starting_point_gate() -> AnyView {
    // The Gate 0 company section (G00a) has its own route marker with the same
    // build and API identity as the remaining foundation placeholders.
    let config = expect_context::<AppConfig>();
    view! {
        <div data-route="gate-starting-point-company" data-gate-slug="starting-point" data-build-id=BUILD_ID
            data-api-origin=config.api_origin>
            <starting_point::StartingPointGate />
        </div>
    }
    .into_any()
}

#[cfg(not(target_arch = "wasm32"))]
fn starting_point_gate() -> AnyView {
    view! { <FoundationRoute route="gate" /> }.into_any()
}

/// React `GatePage` for a slug outside `/api/gates`: shown in the shell once the
/// gate list has loaded (nothing while it loads).
#[component]
fn GateNotFound() -> impl IntoView {
    let gates = use_api_queries()
        .ok()
        .map(|queries| queries.gates.observe(|| Some(())));
    move || {
        gates
            .is_some_and(|gates| gates.data().is_some())
            .then(|| view! { <p class="text-ink-muted">{t("errors.notFound")}</p> })
    }
}

/// React's root `notFoundComponent`: a public page (no session check), rendered
/// directly in the root outlet for any path outside the route tree.
#[component]
pub fn NotFoundRoute() -> impl IntoView {
    let config = expect_context::<AppConfig>();
    view! {
        <p class="p-10 text-ink-muted"
            data-route="not-found" data-build-id=BUILD_ID data-api-origin=config.api_origin>
            {t("errors.notFound")}
        </p>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_gate_paths_preserve_project_scope() {
        assert_eq!(
            project_gate("sample-id", "starting-point"),
            "/projects/sample-id/gates/starting-point"
        );
        assert_eq!(GATE_SLUGS.len(), 7);
        assert!(!GATE_SLUGS.contains(&"calendar"));
    }
}
