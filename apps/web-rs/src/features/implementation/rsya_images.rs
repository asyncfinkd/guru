//! «Изображения · n/5» of a РСЯ ad: uploaded files, sent as they are, and direct
//! links, each with its Direct checks. Port of `rsya-images.tsx` and of
//! `uploadAdImage` and `measureLink` in `rsya-query.ts`.

use guru_api_client::ApiClient;
use guru_contracts::{RsyaAdList, RsyaGroupEdit, RsyaImage, RsyaImageView, Uuid};
use leptos::{prelude::*, wasm_bindgen::JsCast};
use wasm_bindgen_futures::JsFuture;

use super::message::kept;
use super::plan::SMALL;
use super::rsya::{ReadyEdit, tr, tra};
use super::rsya_ads::tad;
use super::tool_fields::{INPUT, LABEL, Leave, LeaveField, MUTED};
use crate::app::AppConfig;
use crate::features::analytics::site_audit::view::image_src;
use crate::forms::serial_save::js_trim;
use crate::queries::use_api_queries;

pub const IMAGES: usize = 5;
/// The API keeps uploads up to 900 KB; a bigger file goes by a direct link.
const UPLOAD_LIMIT: f64 = 900.0 * 1024.0;
const ACCEPT: &str = "image/jpeg,image/png,image/gif";

/// The images of an ad and the one its preview shows.
#[derive(Clone, Debug, PartialEq)]
pub struct AdImages {
    pub id: String,
    pub images: Vec<RsyaImage>,
    pub preview: String,
}

/// Why a file was not added.
#[derive(Clone, Copy, PartialEq)]
enum Refused {
    TooBig,
    Invalid,
}

/// Uploads an image as it is and measures it for the Direct checks.
async fn upload(
    api: &ApiClient,
    project: Uuid,
    file: &web_sys::File,
) -> Result<RsyaImage, Refused> {
    let mime = file.type_().to_ascii_lowercase();
    if !ACCEPT.split(',').any(|of| of == mime) {
        return Err(Refused::Invalid);
    }
    if file.size() > UPLOAD_LIMIT {
        return Err(Refused::TooBig);
    }
    let invalid = |_| Refused::Invalid;
    let decoded = window()
        .create_image_bitmap_with_blob(file)
        .map_err(invalid)?;
    let decoded = JsFuture::from(decoded).await.map_err(invalid)?;
    let bitmap: web_sys::ImageBitmap = decoded.unchecked_into();
    let (width, height) = (bitmap.width(), bitmap.height());
    bitmap.close();
    let bytes = JsFuture::from(file.array_buffer()).await.map_err(invalid)?;
    let bytes = js_sys::Uint8Array::new(&bytes).to_vec();
    let saved = api.upload_site_image(project, &file.name(), bytes).await;
    Ok(RsyaImage {
        id: String::new(),
        url: saved.map_err(|_| Refused::Invalid)?.value,
        name: file.name(),
        mime,
        size: file.size() as u64,
        width,
        height,
        link: false,
    })
}

/// The pixel size of a linked image, 0 × 0 when it does not load.
async fn measure(url: &str) -> (u32, u32) {
    let Ok(image) = web_sys::HtmlImageElement::new() else {
        return (0, 0);
    };
    let loaded = js_sys::Promise::new(&mut |resolve, reject| {
        image.set_onload(Some(&resolve));
        image.set_onerror(Some(&reject));
    });
    image.set_src(url);
    match JsFuture::from(loaded).await {
        Ok(_) => (image.natural_width(), image.natural_height()),
        Err(_) => (0, 0),
    }
}

/// The file name at the end of an address, nothing for a broken one.
fn link_name(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    let name = js_sys::decode_uri_component(path.rsplit('/').next()?);
    name.ok().map(String::from)
}

fn picked(event: &leptos::ev::Event, room: usize) -> Vec<web_sys::File> {
    let input: web_sys::HtmlInputElement = event_target(event);
    let files = input.files().into_iter().flat_map(|files| {
        let files = (0..files.length()).filter_map(move |at| files.get(at));
        files.collect::<Vec<_>>()
    });
    let files = files.take(room).collect();
    input.set_value("");
    files
}

#[component]
pub fn RsyaImages(
    project: Uuid,
    ad: Memo<AdImages>,
    checks: Memo<Vec<Option<RsyaImageView>>>,
    /// An edit of the group that may start later.
    ready: Callback<(), Option<ReadyEdit>>,
) -> impl IntoView {
    let id = StoredValue::new(ad.with_untracked(|ad| ad.id.clone()));
    let busy = RwSignal::new(false);
    let problem = RwSignal::new(None::<Refused>);
    let link = RwSignal::new(String::new());
    let run = move |edit| {
        if let Some(ready) = ready.run(()) {
            drop(ready(edit));
        }
    };
    let set = move |index: usize, image: RsyaImage| RsyaGroupEdit::ImageSet {
        ad: id.get_value(),
        image,
        index: index as u32,
    };
    let send_files = move |files: Vec<web_sys::File>, index: Option<usize>| {
        let Ok(queries) = use_api_queries() else {
            return;
        };
        if files.is_empty() {
            return;
        }
        problem.set(None);
        busy.set(true);
        let ad = id.get_value();
        let files: Vec<_> = files
            .into_iter()
            .filter_map(|file| Some((file, ready.run(())?)))
            .collect();
        leptos::task::spawn_local(async move {
            // One at a time: every edit reads the stored group.
            for (file, ready) in files {
                let saved = match upload(&queries.api(), project, &file).await {
                    Ok(image) => {
                        let ad = ad.clone();
                        let edit = match index {
                            Some(index) => RsyaGroupEdit::ImageSet {
                                ad,
                                image,
                                index: index as u32,
                            },
                            None => RsyaGroupEdit::ImageAdd { ad, image },
                        };
                        ready(edit).await.map_err(|_| Refused::Invalid)
                    }
                    Err(refused) => Err(refused),
                };
                if let Err(refused) = saved {
                    problem.try_set(Some(refused));
                    break;
                }
            }
            busy.try_set(false);
        });
    };
    let add_link = move |_| {
        let url = js_trim(&link.get_untracked()).to_owned();
        let ready = ready.run(()).filter(|_| !url.is_empty());
        let Some(ready) = ready else {
            return;
        };
        let ad = id.get_value();
        leptos::task::spawn_local(async move {
            let (width, height) = measure(&url).await;
            let Some(name) = link_name(&url) else {
                return;
            };
            let image = RsyaImage {
                id: String::new(),
                url,
                name,
                mime: String::new(),
                size: 0,
                width,
                height,
                link: true,
            };
            drop(ready(RsyaGroupEdit::ImageAdd { ad, image }));
            link.try_set(String::new());
        });
    };
    let ids = Memo::new(move |_| {
        ad.with(|ad| {
            let ids = ad.images.iter().map(|image| image.id.clone());
            ids.collect::<Vec<_>>()
        })
    });
    let room = Memo::new(move |_| IMAGES.saturating_sub(ids.with(Vec::len)));
    let count = move || {
        ad.with(|ad| {
            let images = ad.images.iter();
            images.filter(|of| !js_trim(&of.url).is_empty()).count()
        })
    };
    let origin = StoredValue::new(expect_context::<AppConfig>().api_origin);
    let row = move |key: String| {
        let key = StoredValue::new(key);
        let at =
            kept(move || ids.with(|ids| key.with_value(|key| ids.iter().position(|of| of == key))));
        let image = kept(move || {
            ad.with(|ad| key.with_value(|key| ad.images.iter().find(|of| of.id == *key).cloned()))
        });
        let check =
            Memo::new(move |_| checks.with(|checks| checks.get(at.get()).cloned().flatten()));
        let name = Memo::new(move |_| image.with(|image| image.name.clone()));
        let url = Memo::new(move |_| image.with(|image| image.url.clone()));
        let linked = Memo::new(move |_| image.with(|image| image.link));
        let shown =
            Memo::new(move |_| url.with(|url| origin.with_value(|origin| image_src(url, origin))));
        let photo = Memo::new(move |_| shown.with(|shown| !shown.is_empty()));
        let photo = move || {
            photo.get().then(|| {
                view! { <img src=shown alt=name class="h-20 w-28 rounded object-cover" /> }
            })
        };
        let rename = move |name| {
            let image = image.get_untracked();
            run(set(at.get_untracked(), RsyaImage { name, ..image }));
        };
        let relink = move |typed: String| {
            let url = js_trim(&typed).to_owned();
            let (index, image) = (at.get_untracked(), image.get_untracked());
            if url == image.url {
                return;
            }
            let Some(ready) = ready.run(()) else {
                return;
            };
            let ad = id.get_value();
            leptos::task::spawn_local(async move {
                let (width, height) = measure(&url).await;
                let image = RsyaImage {
                    url,
                    width,
                    height,
                    ..image
                };
                let index = index as u32;
                drop(ready(RsyaGroupEdit::ImageSet { ad, image, index }));
            });
        };
        let address = move || {
            linked.get().then(|| {
                view! {
                    <label class=LABEL>
                        <span class="text-ink-muted">{tad("directLink")}</span>
                        <LeaveField kind=Leave::Plain value=url on_save=relink />
                    </label>
                }
            })
        };
        let family = move || {
            check.get().map(|check| {
                view! { <span>{tad(&format!("family.{}", check.family.as_str()))}</span> }
            })
        };
        let size = move || {
            let (width, height, size) = image.with(|of| (of.width, of.height, of.size));
            if width == 0 || height == 0 {
                return tad("sizeUnknown");
            }
            let args = [
                ("width", width.to_string()),
                ("height", height.to_string()),
                ("kb", ((size + 512) / 1024).to_string()),
            ];
            tra("ads.size", &args)
        };
        let verdict = move || {
            let check = check.get()?;
            if check.issues.is_empty() {
                return Some(view! { <span>{tad("imageOk")}</span> }.into_any());
            }
            let lines = check.issues.into_iter().map(|issue| {
                view! { <li>{tr(&format!("image.{}", issue.as_str()))}</li> }
            });
            let lines = lines.collect_view();
            Some(view! { <ul class="list-disc pl-5 text-ink-muted">{lines}</ul> }.into_any())
        };
        let remove = move |_| {
            run(RsyaGroupEdit::ItemRemove {
                ad: id.get_value(),
                index: at.get_untracked() as u32,
                list: RsyaAdList::Images,
            });
        };
        let replace = move || {
            (!linked.get()).then(|| {
                let pick = move |event| send_files(picked(&event, 1), Some(at.get_untracked()));
                view! {
                    <label class=format!("{SMALL} cursor-pointer")>
                        {tad("replace")}
                        <input type="file" accept=ACCEPT class="sr-only" on:change=pick />
                    </label>
                }
            })
        };
        let shown_first =
            Memo::new(move |_| ad.with(|ad| key.with_value(|key| ad.preview == *key)));
        let preview = move || {
            if shown_first.get() {
                return view! { <span class="text-ink-muted">{tad("preview")}</span> }.into_any();
            }
            let choose = move |_| {
                run(RsyaGroupEdit::Preview {
                    ad: id.get_value(),
                    image: key.get_value(),
                });
            };
            view! {
                <button type="button" class=SMALL on:click=choose>{tad("makePreview")}</button>
            }
            .into_any()
        };
        view! {
            <div class="flex flex-wrap gap-3 rounded-lg border border-line px-2 py-2 text-xs">
                {photo}
                <div class="flex min-w-48 flex-1 flex-col gap-1">
                    <label class=LABEL>
                        <span class="text-ink-muted">{tad("fileName")}</span>
                        <LeaveField kind=Leave::Plain value=name on_save=rename />
                    </label>
                    {address}
                    {family}
                    <span class="text-ink-muted">{size}</span>
                    {verdict}
                    <div class="flex flex-wrap items-center gap-2">
                        <button type="button" class=SMALL on:click=remove>{tad("removeItem")}</button>
                        {replace}
                        {preview}
                    </div>
                </div>
            </div>
        }
    };
    let free = Memo::new(move |_| room.get() > 0);
    let add = move || {
        free.get().then(|| {
            let pick = move |event| send_files(picked(&event, room.get_untracked()), None);
            view! {
                <div class="flex flex-wrap items-center gap-2">
                    <label class=format!("{SMALL} cursor-pointer")>
                        {move || tad(if busy.get() { "uploading" } else { "upload" })}
                        <input type="file" multiple accept=ACCEPT class="sr-only"
                            disabled=move || busy.get() on:change=pick />
                    </label>
                    <input class=format!("{INPUT} max-w-xs") placeholder=tad("linkPlaceholder")
                        prop:value=move || link.get() on:input=move |event| link.set(event_target_value(&event)) />
                    <button type="button" class=SMALL on:click=add_link
                        disabled=move || link.with(|link| js_trim(link).is_empty())>
                        {tad("addLink")}
                    </button>
                </div>
            }
        })
    };
    let refusal = move || {
        problem.get().map(|refused| {
            let key = match refused {
                Refused::TooBig => "uploadTooBig",
                Refused::Invalid => "uploadInvalid",
            };
            view! { <span class=MUTED>{tad(key)}</span> }
        })
    };
    view! {
        <div class="flex flex-col gap-2">
            <span class="text-xs font-medium">
                {move || tra("ads.images", &[("count", count().to_string())])}
            </span>
            <For each=move || ids.get() key=String::clone children=row />
            {add}
            {refusal}
        </div>
    }
}
