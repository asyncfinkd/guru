use axum::routing::get;
use axum::{Json, Router};
use guru_domain::{GateDefinition, gate::all_gates};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/gates", get(list_gates))
}

/// Static gate definitions in navigation order.
#[utoipa::path(get, path = "/api/gates", tag = "gates", responses((status = 200, body = [GateDefinition])))]
pub async fn list_gates() -> Json<Vec<GateDefinition>> {
    Json(all_gates())
}
