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

use guru_contracts::{GateDefinition, GateSlug, Uuid};

#[cfg(target_arch = "wasm32")]
use crate::features::passport::PassportPage;
use crate::{AppConfig, BUILD_ID, features::gates::GateHeader, i18n::t, queries::use_api_queries};

#[cfg(target_arch = "wasm32")]
macro_rules! routed_view {
    ($loader:expr, $view:expr) => {{
        #[cfg(feature = "split-release")]
        {
            deferred_page($loader)
        }
        #[cfg(not(feature = "split-release"))]
        {
            $view
        }
    }};
}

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
    #[cfg(all(target_arch = "wasm32", feature = "split-release"))]
    view! { <AuthGuard>{deferred_page(load_projects)}</AuthGuard> }
    #[cfg(not(all(target_arch = "wasm32", feature = "split-release")))]
    view! { <AuthGuard><projects::ProjectsPage /></AuthGuard> }
}

#[component]
pub fn ProjectLayout() -> impl IntoView {
    let params = use_params_map();
    view! {
        <AuthGuard>
            <div class="contents" data-project-id=move || params.read().get("projectId")>
                {
                    #[cfg(all(target_arch = "wasm32", feature = "split-release"))]
                    { deferred_page(load_project_shell) }
                    #[cfg(not(all(target_arch = "wasm32", feature = "split-release")))]
                    { view! { <shell::ProjectShell /> } }
                }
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
    #[cfg(target_arch = "wasm32")]
    {
        let config = expect_context::<AppConfig>();
        let params = use_params_map();
        // The shell shows the project error instead for an invalid id.
        let project = Memo::new(move |_| {
            params
                .read()
                .get("projectId")
                .and_then(|id| id.parse::<Uuid>().ok())
        });
        view! {
            <div data-route="passport" data-build-id=BUILD_ID data-api-origin=config.api_origin>
                {move || project.get().map(|project| routed_view!(move |owner| load_passport(project, owner), view! { <PassportPage project /> }))}
            </div>
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    view! { <FoundationRoute route="passport" /> }
}

/// React `GatePage`: nothing until the gate list has loaded, then the page of the
/// gate, the calendar redirect or the not-found text inside the shell.
#[component]
pub fn GateRoute() -> impl IntoView {
    let params = use_params_map();
    let gates = use_api_queries()
        .ok()
        .map(|queries| queries.gates.observe(|| Some(())));
    // Memoized: a refetch of the gate list keeps the mounted page.
    let page = Memo::new(move |_| {
        let params = params.read();
        let slug = params.get("gateSlug").unwrap_or_default();
        let gate = gates?
            .data()?
            .into_iter()
            .find(|gate| gate.slug.as_str() == slug);
        Some((params.get("projectId").unwrap_or_default(), gate))
    });
    move || {
        let (project, gate) = page.get()?;
        let Some(gate) = gate else {
            return Some(view! { <p class="text-ink-muted">{t("errors.notFound")}</p> }.into_any());
        };
        if gate.slug == GateSlug::Calendar {
            let path = format!(
                "{}#marketing-calendar",
                project_gate(&project, "implementation")
            );
            return Some(view! { <Redirect path=path options=replace_navigation() /> }.into_any());
        }
        // The shell shows the project error instead for an invalid id.
        Some(gate_page(gate, project.parse().ok()?))
    }
}

/// Pages that are not migrated yet show the shared header above the foundation
/// marker.
fn gate_page(gate: GateDefinition, project: Uuid) -> AnyView {
    let slug = gate.slug;
    #[cfg(target_arch = "wasm32")]
    {
        // Migrated pages carry their own route marker with the same build and
        // API identity as the foundation placeholders.
        let config = expect_context::<AppConfig>();
        if slug == GateSlug::StartingPoint {
            return view! {
                <div data-route="gate-starting-point-company" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_starting_point(gate, project, owner), view! { <starting_point::StartingPointGate gate project /> })}
                </div>
            }
            .into_any();
        }
        if slug == GateSlug::TrafficReadiness {
            return view! {
                <div data-route="gate-traffic-readiness" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_traffic(gate, project, owner), view! { <crate::features::traffic::page::TrafficGate gate project /> })}
                </div>
            }
            .into_any();
        }
        if slug == GateSlug::Implementation {
            return view! {
                <div data-route="gate-implementation" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_implementation(gate, project, owner), view! { <crate::features::implementation::page::ImplementationGate gate project /> })}
                </div>
            }
            .into_any();
        }
        if slug == GateSlug::Evaluation {
            return view! {
                <div data-route="gate-evaluation" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_evaluation(gate, project, owner), view! { <crate::features::evaluation::page::EvaluationGate gate project /> })}
                </div>
            }
            .into_any();
        }
        if slug == GateSlug::Reports {
            return view! {
                <div data-route="gate-reports" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_reports(gate, project, owner), view! { <crate::features::reports::page::ReportsGate gate project /> })}
                </div>
            }
            .into_any();
        }
        if slug == GateSlug::Forecasting {
            return view! {
                <div data-route="gate-forecasting" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_forecasting(gate, project, owner), view! { <crate::features::forecasting::page::ForecastingGate gate project /> })}
                </div>
            }
            .into_any();
        }
        if slug == GateSlug::Analytics {
            return view! {
                <div data-route="gate-unit-economics" data-gate-slug=slug.as_str() data-build-id=BUILD_ID
                    data-api-origin=config.api_origin>
                    {routed_view!(move |owner| load_analytics(gate, project, owner), view! { <analytics::AnalyticsGate gate project /> })}
                </div>
            }
            .into_any();
        }
    }
    view! {
        <div class="flex flex-col gap-10" data-gate-slug=slug.as_str()>
            <GateHeader gate project />
            <FoundationRoute route="gate" />
        </div>
    }
    .into_any()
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
    }
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
fn deferred_page<F: std::future::Future<Output = AnyView> + Send + 'static>(
    load: impl FnOnce(Owner) -> F + Send + 'static,
) -> impl IntoView {
    let owner = Owner::current().expect("project route owner");
    view! { <Suspense fallback=|| ()>{Suspend::new(load(owner))}</Suspense> }
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_traffic(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| view! { <crate::features::traffic::page::TrafficGate gate project /> }.into_any())
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_implementation(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| {
        view! { <crate::features::implementation::page::ImplementationGate gate project /> }
            .into_any()
    })
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_evaluation(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| {
        view! { <crate::features::evaluation::page::EvaluationGate gate project /> }.into_any()
    })
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_reports(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| view! { <crate::features::reports::page::ReportsGate gate project /> }.into_any())
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_forecasting(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| {
        view! { <crate::features::forecasting::page::ForecastingGate gate project /> }.into_any()
    })
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_starting_point(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| view! { <starting_point::StartingPointGate gate project /> }.into_any())
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_analytics(gate: GateDefinition, project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| view! { <analytics::AnalyticsGate gate project /> }.into_any())
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_passport(project: Uuid, owner: Owner) -> AnyView {
    owner.with(|| view! { <PassportPage project /> }.into_any())
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_projects(owner: Owner) -> AnyView {
    owner.with(|| view! { <projects::ProjectsPage /> }.into_any())
}

#[cfg(all(target_arch = "wasm32", feature = "split-release"))]
#[leptos::lazy]
fn load_project_shell(owner: Owner) -> AnyView {
    owner.with(|| view! { <shell::ProjectShell /> }.into_any())
}
