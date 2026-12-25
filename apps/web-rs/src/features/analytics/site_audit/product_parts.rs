//! Photos, conditions, reviews and copying of «Карточка товара». Port of
//! `site-audit-product-parts.tsx`.

use futures::future::join_all;
use guru_contracts::{
    DeliveryCondition, ProductPageCopyBlock, ProductPageSource, ProductPhotoInput,
    ProductPhotosInput, SiteAuditFieldInput, Uuid,
};
use guru_ui::use_controlled_select;
use leptos::prelude::*;

use super::image::upload;
use super::product::{Product, tp};
use super::site::{SMALL_BUTTON, SiteHint, SitePhoto};
use super::state::{Saver, ts, ts_args};
use super::text::Text;
use super::view::{image_src, uploaded_name};
use crate::app::AppConfig;
use crate::i18n::{Options, translate};

const MAX_PHOTOS: usize = 4;
/// «×» on a photo of the page editor.
const REMOVE: &str = "grid size-5 place-items-center rounded-[5px] border border-line bg-surface text-xs leading-none text-ink hover:bg-canvas";

fn tp_n(key: &str, n: usize) -> String {
    ts_args(&format!("product.{key}"), &[("n", &n.to_string())])
}

/// «Добавлено максимум: 4» and the like.
fn limit(key: &str) -> String {
    let options = Options {
        count: Some(MAX_PHOTOS as f64),
        ..Options::default()
    };
    translate(
        &format!("analytics.siteAudit.product.photos.{key}"),
        options,
    )
}

/// The address of a picture in this application.
fn use_src() -> impl Fn(&str) -> String + Copy + Send + Sync + 'static {
    let origin = StoredValue::new(expect_context::<AppConfig>().api_origin);
    move |value| origin.with_value(|origin| image_src(value, origin))
}

/// Uploads of picked files: their progress and failures.
#[derive(Clone, Copy)]
struct Upload {
    busy: RwSignal<bool>,
    error: RwSignal<String>,
}

impl Upload {
    fn new() -> Self {
        Self {
            busy: RwSignal::new(false),
            error: RwSignal::new(String::new()),
        }
    }

    /// `done` gets the values of the files that were uploaded, also after the
    /// page has gone.
    fn run(
        self,
        saver: Saver,
        files: Vec<web_sys::File>,
        done: impl FnOnce(&Saver, Vec<String>) + 'static,
    ) {
        self.error.set(String::new());
        self.busy.set(true);
        leptos::task::spawn_local(async move {
            let answers = join_all(files.iter().map(|file| upload(&saver, file))).await;
            let (mut values, mut failures) = (Vec::new(), Vec::new());
            for (file, answer) in files.iter().zip(answers) {
                match answer {
                    Ok(value) => values.push(value),
                    Err(message) => failures.push(format!("{}: {message}", file.name())),
                }
            }
            if !failures.is_empty() {
                self.error.try_set(failures.join("\n"));
            }
            self.busy.try_set(false);
            done(&saver, values);
        });
    }

    fn message(self) -> impl IntoView {
        move || {
            Some(self.error.get())
                .filter(|error| !error.is_empty())
                .map(|error| view! { <span role="alert" class="whitespace-pre-line text-xs text-danger">{error}</span> })
        }
    }
}

/// «+ Добавить фото».
#[component]
fn AddPhoto(
    #[prop(optional)] multiple: bool,
    #[prop(into)] label: Signal<String>,
    busy: RwSignal<bool>,
    on_files: impl Fn(Vec<web_sys::File>) + 'static,
) -> impl IntoView {
    let pick = move |event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let files = input.files().map_or_else(Vec::new, |files| {
            (0..files.length()).filter_map(|i| files.get(i)).collect()
        });
        input.set_value("");
        if !files.is_empty() {
            on_files(files);
        }
    };
    let text = move || {
        if busy.get() {
            ts("image.uploading")
        } else {
            label.get()
        }
    };
    view! {
        <label class="inline-flex min-h-8 w-max cursor-pointer items-center self-start rounded-[7px] border border-line bg-surface px-2.5 py-1.5 text-[11px] font-extrabold text-ink hover:bg-canvas focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink">
            <input type="file" class="sr-only" accept="image/jpeg,image/png,image/webp" multiple=multiple disabled=busy on:change=pick />
            <span>{text}</span>
        </label>
    }
}

/// «Галерея изделия», also the main photo and the thumbnails of the first
/// screen: a click makes a photo the main one, × removes it.
#[component]
pub fn Gallery(of: Product, #[prop(optional)] hero: bool) -> impl IntoView {
    let src = use_src();
    let id = of.id;
    let upload = Upload::new();
    let photos = of.pick(|page| page.photos.clone());
    let main = of.pick(|page| page.main_photo.clone().unwrap_or_default());
    let full = Memo::new(move |_| photos.with(Vec::len) >= MAX_PHOTOS);
    let any = Memo::new(move |_| photos.with(|photos| !photos.is_empty()));
    let pick = move |mut files: Vec<web_sys::File>| {
        let room = MAX_PHOTOS.saturating_sub(photos.with_untracked(Vec::len));
        let more = files.len() > room;
        files.truncate(room);
        upload.run(of.audit.saver(), files, move |saver, values| {
            if !values.is_empty() {
                saver.save(async move |api, project| {
                    let body = ProductPhotosInput { values };
                    api.add_product_page_photos(project, id, &body).await
                });
            }
            if more {
                upload.error.try_set(limit("tooMany"));
            }
        });
    };
    let add = move || {
        if full.get() {
            view! { <span class="self-center text-xs text-ink-faint">{limit("limit")}</span> }
                .into_any()
        } else {
            view! { <AddPhoto multiple=true label=tp("photos.add") busy=upload.busy on_files=pick /> }
                .into_any()
        }
    };
    let tile = move |value: String| {
        let photo = StoredValue::new(value.clone());
        let is_main = Memo::new(move |_| photo.with_value(|photo| main.with(|main| main == photo)));
        let n = Memo::new(move |previous: Option<&usize>| {
            let at =
                photo.with_value(|photo| photos.with(|all| all.iter().position(|of| of == photo)));
            at.map(|at| at + 1).or(previous.copied()).unwrap_or(1)
        });
        let name = uploaded_name(&value);
        let alt = move || {
            if name.is_empty() {
                tp_n("photos.photo", n.get())
            } else {
                name.clone()
            }
        };
        let size = if hero {
            "size-[60px] rounded-[7px]"
        } else {
            "aspect-[4/3] w-full rounded-lg"
        };
        let class = move || {
            let mark = if is_main.get() {
                "outline-2 outline-offset-1 outline-ink-muted"
            } else {
                ""
            };
            format!("relative overflow-hidden border border-line bg-ink/[0.07] {size} {mark}")
        };
        let make_main = move |_| {
            let body = ProductPhotoInput {
                value: photo.get_value(),
            };
            of.audit.saver().save(async move |api, project| {
                api.set_product_page_main_photo(project, id, &body).await
            });
        };
        let remove = move |_| {
            let body = ProductPhotoInput {
                value: photo.get_value(),
            };
            of.audit.saver().save(async move |api, project| {
                api.remove_product_page_photo(project, id, &body).await
            });
        };
        view! {
            <div class=class>
                <button type="button" aria-label=move || tp_n("photos.makeMain", n.get())
                    aria-pressed=move || if is_main.get() { "true" } else { "false" }
                    on:click=make_main class="block size-full cursor-pointer">
                    <img src=src(&value) alt=alt class="size-full object-cover" />
                </button>
                <button type="button" aria-label=move || tp_n("photos.remove", n.get()) on:click=remove
                    class=format!("absolute top-0.5 right-0.5 {REMOVE}")>
                    "×"
                </button>
            </div>
        }
    };
    let tiles =
        move || view! { <For each=move || photos.get() key=|value| value.clone() children=tile /> };
    if hero {
        let shown = move || {
            let main = main.get();
            if main.is_empty() {
                return view! {
                    <SitePhoto title=tp("photos.mainEmpty") hint=tp("photos.mainEmptyHint") class="text-xs font-extrabold" />
                }
                .into_any();
            }
            let alt = Some(uploaded_name(&main)).filter(|name| !name.is_empty());
            let alt = alt.unwrap_or_else(|| tp("photos.mainAlt"));
            view! { <img src=src(&main) alt=alt class="size-full object-cover" /> }.into_any()
        };
        view! {
            <div class="flex min-w-0 flex-col gap-2.5">
                <SiteHint text=tp("photos.main") />
                <div class="grid aspect-[4/3] min-w-0 place-items-center overflow-hidden rounded-[10px] border border-line bg-ink/[0.07] text-center text-ink-muted">
                    {shown}
                </div>
                <div class="flex flex-wrap items-center gap-[7px]">
                    {move || if any.get() {
                        tiles().into_any()
                    } else {
                        view! {
                            <span class="grid size-[60px] place-items-center rounded-[7px] border border-dashed border-ink-faint text-center text-[9px] font-extrabold text-ink-muted">
                                {tp("photos.thumbs")}
                            </span>
                        }.into_any()
                    }}
                    {add}
                </div>
                {upload.message()}
            </div>
        }
        .into_any()
    } else {
        view! {
            <div class="flex flex-col gap-2">
                <div class="grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] items-start gap-3">
                    {move || if any.get() {
                        tiles().into_any()
                    } else {
                        view! {
                            <SitePhoto title=tp("photos.galleryEmpty") hint=tp("photos.galleryEmptyHint") class="rounded-lg" />
                        }.into_any()
                    }}
                    {add}
                </div>
                {upload.message()}
            </div>
        }
        .into_any()
    }
}

/// One picked photo of the text `key`.
fn pick_one(of: Product, upload: Upload, key: String) -> impl Fn(Vec<web_sys::File>) + 'static {
    let id = of.id;
    move |mut files: Vec<web_sys::File>| {
        files.truncate(1);
        let key = key.clone();
        upload.run(of.audit.saver(), files, move |saver, values| {
            let Some(value) = values.into_iter().next() else {
                return;
            };
            saver.save(async move |api, project| {
                let body = SiteAuditFieldInput { key, value };
                api.set_product_page_field(project, id, &body).await
            });
        });
    }
}

/// The address and the name of the photo in `value`.
fn picture(value: Memo<String>, label: String) -> (Memo<String>, Memo<String>) {
    let src = use_src();
    let alt = Memo::new(move |_| {
        let name = value.with(|value| uploaded_name(value));
        if name.is_empty() { label.clone() } else { name }
    });
    (Memo::new(move |_| value.with(|value| src(value))), alt)
}

/// «Фото · Иллюстрация смысла товара».
#[component]
pub fn MeaningPhoto(of: Product) -> impl IntoView {
    const KEY: &str = "meaning_photo";
    let upload = Upload::new();
    let label = tp("photos.meaning");
    let (src, alt) = picture(of.value(KEY), label.clone());
    let has = Memo::new(move |_| src.with(|src| !src.is_empty()));
    let add = move || {
        (!has.get()).then(|| {
            view! { <AddPhoto label=tp("photos.add") busy=upload.busy on_files=pick_one(of, upload, KEY.to_owned()) /> }
        })
    };
    let photo = move || {
        if has.get() {
            view! {
                <div class="relative grid min-h-[180px] place-items-center overflow-hidden rounded-[9px] border border-line bg-surface">
                    <img src=src alt=alt class="block max-h-[420px] w-full object-contain" />
                    <button type="button" aria-label=tp("photos.meaningRemove") on:click=move |_| of.set(KEY, String::new())
                        class=format!("absolute top-2 right-2 {REMOVE}")>
                        "×"
                    </button>
                </div>
            }
            .into_any()
        } else {
            view! {
                <div class="grid min-h-[140px] place-content-center justify-items-center gap-1.5 rounded-[9px] border border-line bg-surface p-5 text-center text-ink-muted">
                    <span aria-hidden="true" class="text-[26px] leading-none">"▧"</span>
                    <strong class="text-xs font-black">{tp("photos.meaningEmpty")}</strong>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <div class="flex min-w-0 flex-col gap-2.5 rounded-xl border border-line bg-canvas p-3">
            <div class="flex items-center justify-between gap-2.5">
                <SiteHint text=label />
                {add}
            </div>
            {photo}
            {upload.message()}
        </div>
    }
}

/// The round photo of a review.
#[component]
fn ReviewPhoto(of: Product, key: String) -> impl IntoView {
    let upload = Upload::new();
    let label = tp("review.photo");
    let (src, alt) = picture(of.value(key.clone()), label.clone());
    let has = Memo::new(move |_| src.with(|src| !src.is_empty()));
    let photo = move || {
        if has.get() {
            view! { <img src=src alt=alt class="size-full object-cover" /> }.into_any()
        } else {
            view! { <span>{tp("review.photoEmpty")}</span> }.into_any()
        }
    };
    let add = Signal::derive(move || {
        tp(if has.get() {
            "photos.replace"
        } else {
            "photos.add"
        })
    });
    let own = StoredValue::new(key.clone());
    view! {
        <div class="flex flex-col items-start gap-[7px]">
            <SiteHint text=label />
            <div class="grid size-[84px] place-items-center overflow-hidden rounded-full border border-line bg-ink/[0.07] text-center text-[10px] text-ink-muted">
                {photo}
            </div>
            <div class="flex flex-wrap gap-2">
                <AddPhoto label=add busy=upload.busy on_files=pick_one(of, upload, key) />
                {move || has.get().then(|| view! {
                    <button type="button" class=SMALL_BUTTON on:click=move |_| of.set(own.get_value(), String::new())>
                        {tp("review.photoRemove")}
                    </button>
                })}
            </div>
            {upload.message()}
        </div>
    }
}

/// «Скопировать из карточки»: another product's block replaces this one, after a
/// question when this one has content.
#[component]
pub fn CopyFromCard(
    block: ProductPageCopyBlock,
    sources: Memo<Vec<ProductPageSource>>,
    filled: Memo<bool>,
    #[prop(into)] on_copy: Callback<Uuid>,
) -> impl IntoView {
    let from = RwSignal::new(String::new());
    let any = Memo::new(move |_| sources.with(|sources| !sources.is_empty()));
    let text = move |part: &str| format!("product.copy.{}{part}", block.as_str());
    let copy = move |_| {
        let source = sources.with_untracked(|sources| {
            let mut sources = sources.iter();
            from.with_untracked(|from| sources.find(|s| s.product_id.to_string() == *from).cloned())
        });
        let Some(source) = source else { return };
        if filled.get_untracked() {
            let question = ts_args(&text("Confirm"), &[("name", &source.name)]);
            if !window().confirm_with_message(&question).unwrap_or(false) {
                return;
            }
        }
        on_copy.run(source.product_id);
        from.set(String::new());
    };
    let option = |source: ProductPageSource| {
        view! { <option value=source.product_id.to_string()>{source.name}</option> }
    };
    move || {
        any.get().then(|| {
            let node = NodeRef::new();
            use_controlled_select(node, from.into());
            view! {
                <div class="flex min-w-0 flex-wrap items-end gap-2.5">
                    <label class="inline-flex max-w-full flex-wrap items-center gap-[7px] text-[11px] font-bold text-ink-muted">
                        <span>{tp("copy.label")}</span>
                        <select node_ref=node aria-label=ts(&text("Aria")) on:change=move |event| from.set(event_target_value(&event))
                            class="min-h-8 max-w-[min(340px,100%)] min-w-0 rounded-lg border border-line bg-surface px-2.5 py-1 text-xs font-normal text-ink">
                            <option value="">{tp("copy.choose")}</option>
                            {move || sources.get().into_iter().map(option).collect_view()}
                        </select>
                    </label>
                    <button type="button" class=SMALL_BUTTON disabled=move || from.with(String::is_empty) on:click=copy>
                        {tp("copy.button")}
                    </button>
                </div>
            }
        })
    }
}

/// «Условие N» of «Доставка / оплата / гарантия».
#[component]
pub fn Conditions(of: Product) -> impl IntoView {
    let id = of.id;
    let conditions = of.pick(|page| page.conditions.clone());
    let ids = Memo::new(move |_| {
        conditions.with(|all| all.iter().map(|item| item.id).collect::<Vec<_>>())
    });
    let tc = |key: &str| tp(&format!("conditions.{key}"));
    let item = move |condition: Uuid| {
        let n = Memo::new(move |previous: Option<&usize>| {
            let at = ids.with(|ids| ids.iter().position(|of| *of == condition));
            at.map(|at| at + 1).or(previous.copied()).unwrap_or(1)
        });
        let text = move |read: fn(&DeliveryCondition) -> &String| {
            Memo::new(move |previous: Option<&String>| {
                conditions
                    .with(|all| {
                        all.iter()
                            .find(|item| item.id == condition)
                            .map(|item| read(item).clone())
                    })
                    .or_else(|| previous.cloned())
                    .unwrap_or_default()
            })
        };
        let change = move |key: &'static str| {
            move |value: String| {
                of.audit.saver().save(async move |api, project| {
                    let key = key.to_owned();
                    let body = SiteAuditFieldInput { key, value };
                    api.set_product_page_condition(project, id, condition, &body)
                        .await
                });
            }
        };
        let remove = move |_| {
            let question = tc("confirmRemove");
            if window().confirm_with_message(&question).unwrap_or(false) {
                of.audit.saver().save(async move |api, project| {
                    api.remove_product_page_condition(project, id, condition)
                        .await
                });
            }
        };
        view! {
            <article class="flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line p-5 max-[760px]:p-3.5">
                <div class="flex items-center justify-between gap-2.5">
                    <strong class="text-sm font-black">{move || tp_n("conditions.item", n.get())}</strong>
                    <button type="button" aria-label=move || tp_n("conditions.remove", n.get()) on:click=remove
                        class=format!("{SMALL_BUTTON} size-8 self-center px-0 text-[15px]")>
                        "×"
                    </button>
                </div>
                <Text label=tc("title") hint=Some(tc("titleHint")) value=text(|item| &item.title) placeholder=tp("titleEmpty")
                    multiline=true site=true on_save=change("title") />
                <Text label=tc("description") hint=Some(tc("descriptionHint")) value=text(|item| &item.description) placeholder=" "
                    multiline=true site=true on_save=change("description") />
            </article>
        }
    };
    let add = move |_| {
        of.audit
            .saver()
            .save(async move |api, project| api.add_product_page_condition(project, id).await);
    };
    view! {
        <div class="grid gap-5 @2xl:grid-cols-[minmax(0,calc(50%-10px))]">
            <For each=move || ids.get() key=|id| *id children=item />
        </div>
        <button type="button" class=SMALL_BUTTON on:click=add>{tc("add")}</button>
    }
}

/// The three cards of «Отзывы».
#[component]
pub fn Reviews(of: Product) -> impl IntoView {
    let review = move |n: u8| {
        let text = move |part: &'static str| {
            let key = format!("review_{n}_{part}");
            let label = |of: &str| tp(&format!("review.{part}{of}"));
            view! {
                <Text label=label("") hint=Some(label("Hint")) value=of.value(key.clone()) placeholder=label("Empty")
                    multiline=part == "text" site=true on_save=move |value: String| of.set(key.clone(), value) />
            }
        };
        view! {
            <article class="flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line p-5 max-[760px]:p-3.5">
                <ReviewPhoto of key=format!("review_{n}_photo") />
                {["name", "caption", "text"].map(text)}
            </article>
        }
    };
    view! { <div class="grid gap-5 @2xl:grid-cols-2">{[1, 2, 3].map(review)}</div> }
}
