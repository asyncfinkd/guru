//! «Добавить изображение · по желанию»: click the preview to upload a file, or
//! paste a direct link. Port of `Image` in `site-audit-parts.tsx` and
//! `uploadSiteImage` in `lib/api.ts`.

use std::sync::atomic::{AtomicU32, Ordering};

use guru_api_client::ApiError;
use guru_ui::Disclosure;
use leptos::{prelude::*, wasm_bindgen::JsCast, wasm_bindgen::prelude::*};
use wasm_bindgen_futures::JsFuture;

use super::state::{Saver, ts, use_audit};
use super::text::Text;
use super::view::{image_src, is_uploaded, uploaded_name};
use crate::app::AppConfig;

const MAX_SIDE: f64 = 1200.0;

/// The message of a failed browser call, if it has one.
fn js_message(error: JsValue) -> String {
    js_sys::Reflect::get(&error, &"message".into())
        .ok()
        .and_then(|message| message.as_string())
        .unwrap_or_default()
}

/// The image scaled down to `MAX_SIDE`, as WebP at 0.82.
async fn webp_image(file: &web_sys::File, invalid: &str) -> Result<Vec<u8>, String> {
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
    let encoded = encode(&bitmap, invalid).await;
    bitmap.close();
    let bytes = JsFuture::from(encoded?.array_buffer())
        .await
        .map_err(js_message)?;
    Ok(js_sys::Uint8Array::new(&bytes).to_vec())
}

async fn encode(bitmap: &web_sys::ImageBitmap, invalid: &str) -> Result<web_sys::Blob, String> {
    let (width, height) = (f64::from(bitmap.width()), f64::from(bitmap.height()));
    let scale = (MAX_SIDE / width.max(height)).min(1.0);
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

/// React shows the message of the thrown error.
fn api_message(error: &ApiError) -> String {
    error
        .server_message()
        .map_or_else(|| error.to_string(), str::to_owned)
}

async fn upload(saver: &Saver, file: &web_sys::File) -> Result<String, String> {
    let bytes = webp_image(file, &ts("image.invalid")).await?;
    saver
        .api()
        .upload_site_image(saver.project, &file.name(), bytes)
        .await
        .map(|image| image.value)
        .map_err(|error| api_message(&error))
}

/// A grey picture area of the page with `summary` («Вставить URL») on it.
/// `on_save` gets the saver: an upload may end after the page has gone.
#[component]
pub fn SiteImage(
    #[prop(into)] value: Signal<String>,
    summary: String,
    /// Instead of «Изображение · прямая ссылка на файл».
    #[prop(optional_no_strip)]
    label: Option<String>,
    class_name: &'static str,
    on_save: impl Fn(&Saver, String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let id = format!("site-image-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let audit = use_audit();
    let origin = StoredValue::new(expect_context::<AppConfig>().api_origin);
    let broken = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let src = Memo::new(move |_| {
        if broken.get() {
            return String::new();
        }
        value.with(|value| origin.with_value(|origin| image_src(value, origin)))
    });
    let name = Memo::new(move |_| value.with(|value| uploaded_name(value)));
    let link = Memo::new(move |_| {
        value.with(|value| {
            if is_uploaded(value) {
                String::new()
            } else {
                value.clone()
            }
        })
    });
    let pick = move |event: web_sys::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        let saver = audit.saver();
        busy.set(true);
        error.set(String::new());
        leptos::task::spawn_local(async move {
            match upload(&saver, &file).await {
                Ok(next) => {
                    broken.try_set(false);
                    on_save(&saver, next);
                }
                Err(message) => {
                    let message = Some(message).filter(|message| !message.is_empty());
                    error.try_set(message.unwrap_or_else(|| ts("image.failed")));
                }
            }
            busy.try_set(false);
        });
    };
    let preview = move || {
        let src = src.get();
        if src.is_empty() {
            let text = move || {
                ts(if busy.get() {
                    "image.uploading"
                } else {
                    "image.add"
                })
            };
            return view! { <span>{text}</span> }.into_any();
        }
        view! {
            <img src=src alt="" class="max-h-64 w-full rounded-lg object-cover" on:error=move |_| broken.set(true) />
            {move || Some(name.get()).filter(|name| !name.is_empty())
                .map(|name| view! { <small class="font-normal">{name}</small> })}
        }
        .into_any()
    };
    let for_id = id.clone();
    let hint = label.is_none().then(|| ts("image.hint"));
    let label = label.unwrap_or_else(|| ts("image.label"));
    view! {
        <div class=format!("relative flex min-w-0 flex-col {class_name}")>
            <label for=for_id title=ts("image.upload")
                class="grid min-h-40 w-full flex-1 cursor-pointer place-content-center gap-1 overflow-hidden rounded-[10px] bg-ink/[0.07] p-3 text-center text-xs font-bold text-ink-muted hover:bg-ink/10">
                {preview}
                <input id=id type="file" class="sr-only" accept="image/png,image/jpeg,image/webp,image/gif"
                    aria-label=ts("image.upload") disabled=busy on:change=pick />
            </label>
            {move || Some(error.get()).filter(|error| !error.is_empty())
                .map(|error| view! { <small role="alert" class="text-xs text-danger">{error}</small> })}
            <Disclosure preference=format!("image:{summary}") class_name="absolute right-2 bottom-2">
                <summary class="cursor-pointer list-none rounded-md border border-line bg-surface px-2 py-1 text-[11px] font-bold text-ink [&::-webkit-details-marker]:hidden">
                    {summary}
                </summary>
                <div class="absolute right-0 bottom-full z-10 mb-1 w-72 max-w-[80vw] rounded-lg border border-line bg-surface p-2 shadow-lg">
                    <Text label hint value=link placeholder="https://..."
                        on_save=move |value| {
                            broken.set(false);
                            on_save(&audit.saver(), value);
                        } />
                </div>
            </Disclosure>
        </div>
    }
}
