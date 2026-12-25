//! The fields, the pictures and the saved text of an article. Port of
//! `blog-parts.tsx`.

use guru_contracts::{BlogBlockField, BlogEdit, BlogNode, BlogNodeKind, BlogSpan, Uuid};
use leptos::prelude::*;

use super::blog::{Blog, tb};
use super::plan::SMALL;
use crate::app::AppConfig;
use crate::features::analytics::site_audit::view::image_src;
use crate::forms::blur::on_leave;
use crate::forms::site_image::{UploadError, upload_site_image};
use crate::i18n::t;

const MAX_SIDE: f64 = 1200.0;

/// One article as its fields see it.
#[derive(Clone, Copy)]
pub(super) struct Editor {
    pub blog: Blog,
    pub article: Uuid,
    /// «Предпросмотр»: only the values, without the editors.
    pub preview: RwSignal<bool>,
}

impl Editor {
    pub fn edit(self, edit: BlogEdit) {
        self.blog.edit(self.article, edit);
    }

    pub fn block(self, block: Uuid, field: BlogBlockField, value: String) {
        self.edit(BlogEdit::Block {
            block,
            field,
            value,
        });
    }
}

/// A labelled textarea saved when it is left; in preview its value (`display`
/// when given), or the label in italics while it is empty.
#[component]
pub(super) fn InlineField(
    editor: Editor,
    label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] display: Option<Signal<String>>,
    #[prop(default = 1)] rows: u32,
    on_save: impl Fn(String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    // Another saved value starts the field anew.
    let value = Memo::new(move |_| value.get());
    let label = StoredValue::new(label);
    move || {
        let label = label.get_value();
        if editor.preview.get() {
            if value.with(String::is_empty) {
                return view! { <span class="italic text-ink-faint">{label}</span> }.into_any();
            }
            let text = move || display.map_or_else(|| value.get(), |display| display.get());
            return view! { <span class="whitespace-pre-wrap">{text}</span> }.into_any();
        }
        view! {
            <label class="flex w-full flex-col gap-0.5">
                <span class="text-[11px] font-normal text-ink-faint">{label.clone()}</span>
                {move || {
                    let label = label.clone();
                    let saved = value.get();
                    let default = saved.clone();
                    let leave = move |event| {
                        let saved = saved.clone();
                        on_leave(&event, move |typed| {
                            if typed != saved {
                                on_save(typed);
                            }
                        });
                    };
                    view! {
                        <textarea rows=rows aria-label=label.clone() placeholder=label prop:defaultValue=default
                            class="w-full resize-y rounded-md border border-dashed border-line bg-transparent px-2 py-1 font-[inherit] text-[length:inherit]"
                            on:blur=leave></textarea>
                    }
                }}
            </label>
        }
        .into_any()
    }
}

/// A plain input of «SEO, изображения и настройки», saved when it is left.
#[component]
pub(super) fn SettingInput(
    label: String,
    #[prop(into)] value: Signal<String>,
    on_save: impl Fn(String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let value = Memo::new(move |_| value.get());
    let name = label.clone();
    view! {
        <label class="flex flex-col gap-1 text-xs text-ink-muted">
            <span>{label}</span>
            {move || {
                let saved = value.get();
                let default = saved.clone();
                let leave = move |event| {
                    let saved = saved.clone();
                    on_leave(&event, move |typed| {
                        if typed != saved {
                            on_save(typed);
                        }
                    });
                };
                view! {
                    <input aria-label=name.clone() prop:defaultValue=default on:blur=leave
                        class="rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink" />
                }
            }}
        </label>
    }
}

/// The message of the failed upload, as React shows that of the thrown error.
fn upload_message(error: UploadError) -> String {
    let message = match error {
        UploadError::Browser(message) => message,
        UploadError::Api(error) => error
            .server_message()
            .map_or_else(|| error.to_string(), str::to_owned),
    };
    if message.is_empty() {
        return tb("image.failed");
    }
    message
}

/// The picture of a cover or a photo block: preview, upload and caption.
#[component]
pub(super) fn BlogImage(
    editor: Editor,
    /// The aspect ratio of the cover; a photo block has none.
    #[prop(optional, into)]
    ratio: Option<Signal<String>>,
    #[prop(into)] src: Signal<String>,
    #[prop(into)] alt: Signal<String>,
    #[prop(into)] caption: Signal<String>,
    /// The edit that keeps an uploaded picture.
    picked: impl Fn(String) -> BlogEdit + Copy + Send + Sync + 'static,
    on_caption: impl Fn(String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let cover = ratio.is_some();
    let origin = StoredValue::new(expect_context::<AppConfig>().api_origin);
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let url =
        Memo::new(move |_| src.with(|src| origin.with_value(|origin| image_src(src, origin))));
    let shown = Memo::new(move |_| url.with(|url| !url.is_empty()));
    let picture = move || {
        if !shown.get() {
            let empty = tb(if cover { "image.cover" } else { "image.photo" });
            return view! { <span class="italic text-ink-faint">{empty}</span> }.into_any();
        }
        view! {
            <img loading="lazy" src=move || url.get() alt=move || alt.get() class="h-full w-full object-cover" />
        }
        .into_any()
    };
    let pick = move |event: web_sys::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let (Some(file), Some(ready)) = (file, editor.blog.prepare()) else {
            return;
        };
        busy.set(true);
        error.set(String::new());
        let project = editor.blog.project;
        leptos::task::spawn_local(async move {
            let invalid = t("analytics.siteAudit.image.invalid");
            let api = ready.api();
            match upload_site_image(&api, project, &file, &invalid, MAX_SIDE).await {
                Ok(value) => editor.blog.edit_later(ready, editor.article, picked(value)),
                Err(failure) => {
                    error.try_set(upload_message(failure));
                }
            }
            busy.try_set(false);
        });
    };
    let upload = move || {
        let label = tb(if cover {
            "image.uploadCover"
        } else {
            "image.uploadPhoto"
        });
        (!editor.preview.get()).then(|| view! {
            <label class=format!("{SMALL} cursor-pointer self-start")>
                <input type="file" class="sr-only" accept="image/png,image/jpeg,image/webp,image/gif"
                    aria-label=label disabled=move || busy.get() on:change=pick />
                <span>{tb("image.pick")}</span>
            </label>
        })
    };
    let caption_label = tb(if cover {
        "field.cover_caption"
    } else {
        "block.caption"
    });
    view! {
        <figure class="flex flex-col gap-2">
            <div class="flex min-h-32 items-center justify-center overflow-hidden rounded-lg bg-canvas"
                style:aspect-ratio=move || ratio.map(|ratio| ratio.get())>{picture}</div>
            {upload}
            {move || Some(error.get()).filter(|error| !error.is_empty())
                .map(|error| view! { <small role="alert" class="text-xs text-danger">{error}</small> })}
            <figcaption class="text-xs text-ink-muted">
                <InlineField editor label=caption_label value=caption on_save=on_caption />
            </figcaption>
        </figure>
    }
}

fn spans(spans: Vec<BlogSpan>) -> impl IntoView {
    let spans = spans.into_iter().map(|span| match span.href {
        Some(href) if !href.is_empty() => view! {
            <a href=href target="_blank" rel="noopener noreferrer" class="underline">{span.text}</a>
        }
        .into_any(),
        _ => view! { <span>{span.text}</span> }.into_any(),
    });
    spans.collect_view()
}

fn node(node: BlogNode, origin: &str) -> Option<AnyView> {
    let view = match node.kind {
        BlogNodeKind::H2 => {
            view! { <h2 class="text-xl font-semibold">{spans(node.spans)}</h2> }.into_any()
        }
        BlogNodeKind::H3 => {
            view! { <h3 class="text-lg font-semibold">{spans(node.spans)}</h3> }.into_any()
        }
        BlogNodeKind::Paragraph => view! { <p>{spans(node.spans)}</p> }.into_any(),
        BlogNodeKind::Figure => {
            let src = image_src(&node.src, origin);
            if src.is_empty() {
                return None;
            }
            let caption = Some(node.caption).filter(|caption| !caption.is_empty());
            view! {
                <figure>
                    <img loading="lazy" src=src alt=node.alt class="rounded-lg" />
                    {caption.map(|caption| view! {
                        <figcaption class="text-xs text-ink-muted">{caption}</figcaption>
                    })}
                </figure>
            }
            .into_any()
        }
    };
    Some(view)
}

/// The saved main text as the API rendered it.
#[component]
pub(super) fn BodyView(nodes: Memo<Vec<BlogNode>>) -> impl IntoView {
    let origin = expect_context::<AppConfig>().api_origin;
    let body = move || {
        let nodes = nodes.get().into_iter();
        nodes.filter_map(|item| node(item, &origin)).collect_view()
    };
    view! { <div class="flex flex-col gap-3">{body}</div> }
}
