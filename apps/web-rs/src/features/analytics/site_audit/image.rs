//! «Добавить изображение · по желанию»: click the preview to upload a file, or
//! paste a direct link. Port of `Image` in `site-audit-parts.tsx`.

use std::sync::atomic::{AtomicU32, Ordering};

use guru_ui::Disclosure;
use leptos::prelude::*;

use super::state::{Saver, ts, use_audit};
use super::text::Text;
use super::view::{image_src, is_uploaded, uploaded_name};
use crate::app::AppConfig;
use crate::forms::site_image::{UploadError, upload_site_image};

const MAX_SIDE: f64 = 1200.0;

/// React shows the message of the thrown error.
fn message(error: UploadError) -> String {
    match error {
        UploadError::Browser(message) => message,
        UploadError::Api(error) => error
            .server_message()
            .map_or_else(|| error.to_string(), str::to_owned),
    }
}

pub async fn upload(saver: &Saver, file: &web_sys::File) -> Result<String, String> {
    let invalid = ts("image.invalid");
    upload_site_image(&saver.api(), saver.project, file, &invalid, MAX_SIDE)
        .await
        .map_err(message)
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
