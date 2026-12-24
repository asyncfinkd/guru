//! Images uploaded to a project (`POST /projects/{id}/site-images`). Port of
//! `webpImage` and `uploadSiteImage` in `lib/api.ts`.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::Uuid;
use leptos::{prelude::*, wasm_bindgen::JsCast, wasm_bindgen::prelude::*};
use wasm_bindgen_futures::JsFuture;

pub enum UploadError {
    /// The message of the browser, or `invalid`; it may be empty.
    Browser(String),
    Api(ApiError),
}

/// Upload an image scaled down to `max_side` px as WebP; the answer is the value
/// its field keeps. `invalid` is the message for a file that is no image.
pub async fn upload_site_image(
    api: &ApiClient,
    project: Uuid,
    file: &web_sys::File,
    invalid: &str,
    max_side: f64,
) -> Result<String, UploadError> {
    let bytes = webp_image(file, invalid, max_side)
        .await
        .map_err(UploadError::Browser)?;
    let image = api
        .upload_site_image(project, &file.name(), bytes)
        .await
        .map_err(UploadError::Api)?;
    Ok(image.value)
}

/// The message of a failed browser call, if it has one.
fn js_message(error: JsValue) -> String {
    js_sys::Reflect::get(&error, &"message".into())
        .ok()
        .and_then(|message| message.as_string())
        .unwrap_or_default()
}

/// The image scaled down to `max_side`, as WebP at 0.82.
async fn webp_image(file: &web_sys::File, invalid: &str, max_side: f64) -> Result<Vec<u8>, String> {
    let kind = file.type_().to_ascii_lowercase();
    if !["image/png", "image/jpeg", "image/webp", "image/gif"].contains(&kind.as_str()) {
        return Err(invalid.to_owned());
    }
    let decoded = window()
        .create_image_bitmap_with_blob(file)
        .map_err(js_message)?;
    let bitmap: web_sys::ImageBitmap = JsFuture::from(decoded)
        .await
        .map_err(js_message)?
        .unchecked_into();
    let encoded = encode(&bitmap, invalid, max_side).await;
    bitmap.close();
    let bytes = JsFuture::from(encoded?.array_buffer())
        .await
        .map_err(js_message)?;
    Ok(js_sys::Uint8Array::new(&bytes).to_vec())
}

async fn encode(
    bitmap: &web_sys::ImageBitmap,
    invalid: &str,
    max_side: f64,
) -> Result<web_sys::Blob, String> {
    let (width, height) = (f64::from(bitmap.width()), f64::from(bitmap.height()));
    let scale = (max_side / width.max(height)).min(1.0);
    let side = |length: f64| js_sys::Math::round(length * scale).max(1.0);
    let canvas: web_sys::HtmlCanvasElement = document()
        .create_element("canvas")
        .map_err(js_message)?
        .unchecked_into();
    canvas.set_width(side(width) as u32);
    canvas.set_height(side(height) as u32);
    if let Ok(Some(context)) = canvas.get_context("2d") {
        context
            .unchecked_into::<web_sys::CanvasRenderingContext2d>()
            .draw_image_with_image_bitmap_and_dw_and_dh(bitmap, 0.0, 0.0, side(width), side(height))
            .map_err(js_message)?;
    }
    let blob = js_sys::Promise::new(&mut |resolve, reject| {
        let answer = Closure::once_into_js(move |blob: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &blob);
        });
        if let Err(error) = canvas.to_blob_with_type_and_encoder_options(
            answer.unchecked_ref(),
            "image/webp",
            &0.82.into(),
        ) {
            let _ = reject.call1(&JsValue::NULL, &error);
        }
    });
    JsFuture::from(blob)
        .await
        .map_err(js_message)?
        .dyn_into()
        .map_err(|_| invalid.to_owned())
}
