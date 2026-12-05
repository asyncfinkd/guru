use utoipa::OpenApi;

use crate::error::{ErrorBody, ErrorDetail};
use crate::routes::{auth, gates, health, projects};

#[derive(OpenApi)]
#[openapi(
    info(title = "GURU API", version = "0.1.0", description = "GURU marketing operating system API. Session cookie auth."),
    paths(
        health::healthz, health::readyz,
        gates::list_gates,
        auth::register, auth::login, auth::logout, auth::me,
        projects::list_projects, projects::create_project, projects::get_project, projects::update_project,
    ),
    components(schemas(
        ErrorBody, ErrorDetail,
        guru_domain::GateDefinition, guru_domain::GateSlug,
        auth::RegisterRequest, auth::LoginRequest, auth::Me,
        projects::Project, projects::ProjectLifecycle, projects::CreateProjectRequest, projects::UpdateProjectRequest,
    )),
    tags((name = "health"), (name = "gates"), (name = "auth"), (name = "projects")),
)]
struct ApiDoc;

/// The OpenAPI document as pretty JSON (source for `packages/api-client`).
pub fn openapi_json() -> String {
    ApiDoc::openapi()
        .to_pretty_json()
        .expect("openapi serializes")
}
