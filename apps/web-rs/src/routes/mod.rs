//! Canonical routing entry points. F05 and individual gate workstreams supply the real screens.
pub mod sidebar_anchors;

use leptos::prelude::*;
use leptos_router::{
    NavigateOptions,
    components::{Outlet, Redirect},
    hooks::use_params_map,
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::{AppConfig, BUILD_ID};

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
pub fn LoginRoute() -> impl IntoView {
    view! { <FoundationRoute route="login" /> }
}

#[component]
pub fn RegisterRoute() -> impl IntoView {
    view! { <FoundationRoute route="register" /> }
}

#[component]
pub fn ProjectsRoute() -> impl IntoView {
    view! { <FoundationRoute route="projects" /> }
}

#[component]
pub fn ProjectLayout() -> impl IntoView {
    let params = use_params_map();
    view! {
        <div data-project-id=move || params.read().get("projectId")>
            <Outlet />
        </div>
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
        } else if GATE_SLUGS.contains(&gate.as_str()) {
            view! { <div data-gate-slug=gate><FoundationRoute route="gate" /></div> }.into_any()
        } else {
            view! { <NotFoundRoute /> }.into_any()
        }
    }
}

#[component]
pub fn NotFoundRoute() -> impl IntoView {
    view! { <FoundationRoute route="not-found" /> }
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
