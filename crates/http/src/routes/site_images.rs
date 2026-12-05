//! Image upload of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Image upload»).

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use guru_domain::site_image;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/site-images", post(upload_site_image))
        .route("/projects/{id}/site-images/{image}", get(get_site_image))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct UploadQuery {
    /// The file's name, shown under the preview.
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UploadedImage {
    /// What the image field stores: `/api/projects/<id>/site-images/<image>#<file name>`.
    pub value: String,
}

/// An image sent as the raw body (PNG, JPEG, WebP or GIF, ≤ 900 KB; the page scales it to 1200 px WebP first).
#[utoipa::path(post, path = "/api/projects/{id}/site-images", tag = "analytics",
    params(("id" = Uuid, Path), UploadQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, body = UploadedImage), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn upload_site_image(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<UploadQuery>,
    body: Bytes,
) -> ApiResult<Json<UploadedImage>> {
    require_project(&state, &user, id).await?;
    if body.len() > site_image::MAX_BYTES {
        return Err(ApiError::validation("file", "Изображение больше 900 КБ."));
    }
    let mime = site_image::kind(&body)
        .ok_or_else(|| ApiError::validation("file", "Выберите PNG, JPEG, WebP или GIF."))?;
    let name = site_image::file_name(&query.name);
    let image = guru_db::site_images::add(&state.pool, id, &name, mime, &body).await?;
    Ok(Json(UploadedImage {
        value: site_image::field_value(&id.to_string(), &image.to_string(), &name),
    }))
}

/// The image's bytes (members of the project only).
#[utoipa::path(get, path = "/api/projects/{id}/site-images/{image}", tag = "analytics",
    params(("id" = Uuid, Path), ("image" = Uuid, Path)),
    responses((status = 200, content_type = "image/webp", body = Vec<u8>), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody)))]
pub async fn get_site_image(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, image)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    let row = guru_db::site_images::get(&state.pool, user.id, id, image)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, row.mime),
            (
                header::CACHE_CONTROL,
                "private, max-age=31536000, immutable".to_owned(),
            ),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        row.bytes,
    )
        .into_response())
}
