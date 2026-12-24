//! The product photo of a search or landing card. Port of
//! `analytics/product-comparison-photo.tsx`.

use super::*;
use crate::features::analytics::site_audit::view::image_src;
use crate::forms::site_image::{UploadError, upload_site_image};

/// The new value and what to do once it has been handled.
pub(super) type PhotoChange = Callback<(String, Done)>;

fn tph(key: &str) -> String {
    tp(&format!("form.photo.{key}"))
}

/// Without `change` it only shows the photo; with it the tile uploads one.
#[component]
pub(super) fn ProductPhoto(
    editor: Editor,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] alt: Signal<String>,
    size: &'static str,
    #[prop(optional_no_strip)] change: Option<PhotoChange>,
    #[prop(optional)] removable: bool,
) -> impl IntoView {
    let src = Memo::new(move |_| {
        let api = editor.queries.with_value(ApiQueries::api);
        let origin = api.origin().origin().ascii_serialization();
        value.with(|value| image_src(value, &origin))
    });
    let shown = Memo::new(move |_| !src.with(String::is_empty));
    let tile = format!(
        "{size} flex shrink-0 items-center justify-center overflow-hidden rounded bg-canvas text-center text-[10px] text-ink-muted"
    );
    let Some(change) = change else {
        return (move || {
            if shown.get() {
                view! {
                    <img src=move || src.get() alt=move || alt.get() class=format!("{size} shrink-0 rounded object-cover")
                        loading="lazy" />
                }
                .into_any()
            } else {
                view! { <span class=tile.clone()>{tp("grid.photo")}</span> }.into_any()
            }
        })
        .into_any();
    };

    let status = RwSignal::new(String::new());
    let pick = move |event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        if let Some(problem) = pv::photo_problem(&file.type_(), file.size()) {
            return status.set(tph(problem));
        }
        status.set(tph("preparing"));
        let api = editor.queries.get_value().api();
        let project = editor.project;
        leptos::task::spawn_local(async move {
            match upload_site_image(&api, project, &file, &tph("invalid"), 560.0).await {
                Ok(value) => {
                    let saved = move || {
                        status.try_set(tph("saved"));
                    };
                    change.try_run((value, Box::new(saved)));
                }
                Err(error) => {
                    let message = match &error {
                        UploadError::Api(error) => error.server_message(),
                        UploadError::Browser(_) => None,
                    };
                    status.try_set(message.map_or_else(|| tph("failed"), str::to_owned));
                }
            }
        });
    };
    let remove = move |_| {
        let removed = move || {
            status.try_set(tph("removed"));
        };
        change.run((String::new(), Box::new(removed)));
    };
    let has_status = Memo::new(move |_| !status.with(String::is_empty));
    let label = move |filled: &'static str, empty: &'static str| {
        move || tph(if shown.get() { filled } else { empty })
    };
    let content = move || {
        if shown.get() {
            view! { <img src=move || src.get() alt=move || alt.get() class="h-full w-full object-cover" loading="lazy" /> }
                .into_any()
        } else {
            tph("upload").into_any()
        }
    };
    view! {
        <div class="flex shrink-0 flex-col items-start gap-1">
            <div class="relative">
                <label class=format!("{tile} cursor-pointer hover:ring-2 hover:ring-line")
                    title=label("replaceTitle", "uploadTitle")>
                    {content}
                    <input type="file" accept="image/jpeg,image/png,image/webp" class="sr-only"
                        aria-label=label("replaceLabel", "uploadLabel") on:change=pick />
                </label>
                {move || (removable && shown.get()).then(|| view! {
                    <button type="button"
                        class="absolute -top-2 -right-2 h-5 w-5 rounded-full border border-line bg-surface text-xs leading-none"
                        aria-label=tph("remove") title=tph("remove") on:click=remove>
                        "×"
                    </button>
                })}
            </div>
            {move || has_status.get().then(|| view! {
                <small role="status" class="max-w-[10rem] text-[10px] text-ink-muted">{move || status.get()}</small>
            })}
        </div>
    }
    .into_any()
}
