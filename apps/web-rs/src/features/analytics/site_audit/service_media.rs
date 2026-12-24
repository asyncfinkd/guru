//! Pictures of «Страница услуги»: a photo with «До», and lists whose cards keep
//! their text and photos together. Port of `site-audit-service-media.tsx`.

use std::{cell::RefCell, rc::Rc};

use guru_contracts::{SiteAuditFieldInput, Uuid};
use leptos::prelude::*;
use serde::{Deserialize, Serialize, Serializer, ser::SerializeStruct};
use wasm_bindgen_futures::JsFuture;

use super::image::upload;
use super::site::{SITE_FIELD, SMALL_BUTTON, SitePhoto};
use super::state::{Saver, ts, ts_args, use_audit};
use super::text::{PageTexts, SiteInput};
use super::view::{image_src, join_site_cards, site_cards};
use crate::app::AppConfig;
use crate::forms::serial_save::js_trim;

fn tp(key: &str) -> String {
    ts(&format!("service.site.{key}"))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Photo {
    url: String,
    alt: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Photos {
    after: Option<Photo>,
    before: Option<Photo>,
}

impl Photos {
    fn edit(&mut self, before: bool, edit: Edit) {
        let photo = if before {
            &mut self.before
        } else {
            &mut self.after
        };
        match edit {
            Edit::Url(url) => {
                let alt = photo.take().map(|photo| photo.alt).unwrap_or_default();
                *photo = Some(Photo { url, alt });
            }
            Edit::Alt(alt) => {
                if let Some(photo) = photo {
                    photo.alt = alt;
                }
            }
            Edit::Remove => *photo = None,
        }
    }
}

/// A change of one photo.
enum Edit {
    Url(String),
    Alt(String),
    Remove,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct MediaCard {
    id: String,
    text: String,
    photos: Photos,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct MediaCards {
    /// The list text the cards were made from.
    source: String,
    cards: Vec<MediaCard>,
    /// React writes an edited list with its cards first.
    #[serde(skip)]
    edited: bool,
}

impl Serialize for MediaCards {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut object = serializer.serialize_struct("MediaCards", 2)?;
        if self.edited {
            object.serialize_field("cards", &self.cards)?;
            object.serialize_field("source", &self.source)?;
        } else {
            object.serialize_field("source", &self.source)?;
            object.serialize_field("cards", &self.cards)?;
        }
        object.end()
    }
}

impl MediaCards {
    fn joined(&self) -> String {
        let texts: Vec<&str> = self.cards.iter().map(|card| card.text.as_str()).collect();
        join_site_cards(&texts)
    }
}

/// The saved cards of `source`; a list text changed elsewhere finds the photos of
/// its cards by their texts. Empty cards fill it up to `min`.
fn saved_cards(source: &str, wire: &str, min: usize) -> MediaCards {
    let saved = serde_json::from_str::<MediaCards>(wire).ok();
    let (from, saved) = saved.map_or_else(
        || (source.to_owned(), Vec::new()),
        |list| (list.source, list.cards),
    );
    let mut cards = if from == source && !saved.is_empty() {
        saved
    } else {
        let mut available = saved.clone();
        let of = site_cards(source).into_iter().enumerate().map(|(i, text)| {
            if let Some(at) = available.iter().position(|card| card.text == text) {
                return available.remove(at);
            }
            let mut id = format!("legacy-new-{i}");
            while saved.iter().any(|card| card.id == id) {
                id.push_str("-new");
            }
            MediaCard {
                id,
                text,
                photos: Photos::default(),
            }
        });
        of.collect()
    };
    // A saved empty card may have such an id after earlier removals.
    let mut i = 0;
    while cards.len() < min {
        let id = format!("empty-{i}");
        if !cards.iter().any(|card| card.id == id) {
            cards.push(MediaCard {
                id,
                text: String::new(),
                photos: Photos::default(),
            });
        }
        i += 1;
    }
    MediaCards {
        source: source.to_owned(),
        cards,
        edited: false,
    }
}

struct State<T> {
    latest: T,
    /// What the server has, and as it was sent.
    confirmed: (T, String),
    pending: Option<u32>,
    updates: u32,
}

/// The body of a write: the new value, the confirmed one and its text.
type Body<T> = fn(&T, &T, String) -> serde_json::Value;

/// Edits stay shown until their own save succeeds, also while an upload finishes
/// or after the page has gone.
struct Draft<T: Send + Sync + 'static> {
    state: Rc<RefCell<State<T>>>,
    shown: RwSignal<Option<T>>,
    failed: RwSignal<bool>,
    saver: Saver,
    product: Uuid,
    field: &'static str,
    body: Body<T>,
}

impl<T: Send + Sync + 'static> Clone for Draft<T> {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            saver: self.saver.clone(),
            ..*self
        }
    }
}

impl<T: Clone + PartialEq + Serialize + Send + Sync + 'static> Draft<T> {
    fn new(
        saved: Memo<(T, String)>,
        saver: Saver,
        product: Uuid,
        field: &'static str,
        body: Body<T>,
    ) -> Self {
        let first = saved.get_untracked();
        let draft = Self {
            state: Rc::new(RefCell::new(State {
                latest: first.0.clone(),
                confirmed: first,
                pending: None,
                updates: 0,
            })),
            shown: RwSignal::new(None),
            failed: RwSignal::new(false),
            saver,
            product,
            field,
            body,
        };
        let state = draft.state.clone();
        Effect::new(move |_| {
            let saved = saved.get();
            let mut state = state.borrow_mut();
            if state.pending.is_none() {
                state.latest = saved.0.clone();
                state.confirmed = saved;
            }
        });
        draft
    }

    /// `edit` answers whether it changed anything.
    fn update(&self, edit: impl FnOnce(&mut T) -> bool) {
        let mut state = self.state.borrow_mut();
        let mut next = state.latest.clone();
        if !edit(&mut next) {
            return;
        }
        state.latest = next.clone();
        state.updates += 1;
        let update = state.updates;
        state.pending = Some(update);
        drop(state);
        self.shown.try_set(Some(next.clone()));
        self.failed.try_set(false);
        let Self {
            product,
            field,
            body,
            ..
        } = *self;
        let (before, sent) = (self.state.clone(), next.clone());
        let draft = self.clone();
        self.saver.save_then(
            // Its turn comes after the earlier saves: the confirmed value is theirs.
            async move |api, project| {
                let value = {
                    let state = before.borrow();
                    let (value, wire) = &state.confirmed;
                    body(&sent, value, wire.clone()).to_string()
                };
                let body = SiteAuditFieldInput {
                    key: field.to_owned(),
                    value,
                };
                api.set_service_page_field(project, product, &body).await
            },
            move |answer| {
                let mut state = draft.state.borrow_mut();
                let saved = answer.is_some();
                if saved {
                    let wire = json(&next);
                    state.confirmed = (next, wire);
                }
                if state.pending != Some(update) {
                    return;
                }
                if saved {
                    state.pending = None;
                    drop(state);
                    draft.shown.try_set(None);
                } else {
                    drop(state);
                    draft.failed.try_set(true);
                }
            },
        );
    }
}

fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

type OnEdit = Rc<dyn Fn(Edit)>;

/// The address of a picture that opens.
async fn linked(value: String) -> Result<String, String> {
    let url = web_sys::Url::new(&value).ok().filter(|url| {
        url.protocol() == "https:" && url.username().is_empty() && url.password().is_empty()
    });
    let url = url.ok_or_else(|| tp("imageHttps"))?;
    let unavailable = |_| tp("imageUnavailable");
    let image = web_sys::HtmlImageElement::new().map_err(unavailable)?;
    image.set_src(&url.href());
    JsFuture::from(image.decode()).await.map_err(unavailable)?;
    Ok(value)
}

/// A photo with its file, link and alternative text.
#[component]
fn PhotoEditor(
    #[prop(into)] label: Signal<String>,
    photo: Memo<Option<Photo>>,
    on_edit: OnEdit,
) -> impl IntoView {
    const TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];
    let audit = use_audit();
    let origin = StoredValue::new(expect_context::<AppConfig>().api_origin);
    let on_edit = StoredValue::new_local(on_edit);
    let url = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let broken = RwSignal::new(false);
    let begin = move || {
        busy.set(true);
        error.set(String::new());
        on_edit.get_value()
    };
    let finish = move |answer: Result<String, String>, on_edit: OnEdit| {
        match answer {
            Ok(next) => {
                broken.try_set(false);
                on_edit(Edit::Url(next));
                url.try_set(String::new());
            }
            Err(message) => {
                let message = Some(message).filter(|message| !message.is_empty());
                error.try_set(message.unwrap_or_else(|| tp("imageUnavailable")));
            }
        }
        busy.try_set(false);
    };
    let pick = move |event: web_sys::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        let on_edit = begin();
        let saver = audit.saver();
        leptos::task::spawn_local(async move {
            let answer = if TYPES.contains(&file.type_().as_str()) {
                upload(&saver, &file).await
            } else {
                Err(tp("imageFormat"))
            };
            finish(answer, on_edit);
        });
    };
    let attach = move |_| {
        let on_edit = begin();
        let value = js_trim(&url.get_untracked()).to_owned();
        leptos::task::spawn_local(async move { finish(linked(value).await, on_edit) });
    };
    let named = move |key: &str| {
        let name = ts(key);
        Signal::derive(move || format!("{} · {name}", label.get()))
    };
    let address = Memo::new(move |_| photo.with(|photo| photo.as_ref().map(|p| p.url.clone())));
    let alt = Memo::new(move |_| {
        photo.with(|photo| photo.as_ref().map(|p| p.alt.clone()).unwrap_or_default())
    });
    let has_photo = Memo::new(move |_| address.with(Option::is_some));
    let picture = move || match address.get().filter(|_| !broken.get()) {
        Some(url) => {
            let src = origin.with_value(|origin| image_src(&url, origin));
            view! {
                <img src=src alt=alt class="aspect-[16/9] w-full rounded-lg bg-canvas object-contain"
                    on:error=move |_| broken.set(true) />
            }
            .into_any()
        }
        None => {
            let hint = move || {
                tp(if broken.get() {
                    "imageUnavailable"
                } else {
                    "imageMissing"
                })
            };
            view! { <SitePhoto title=label hint=Signal::derive(hint) class="aspect-[16/9]!" /> }
                .into_any()
        }
    };
    let link = move || {
        let url = address.get().filter(|url| url.starts_with("https://"))?;
        let href = url.clone();
        Some(view! {
            <a class="text-xs break-all text-brand underline" href=href target="_blank" rel="noreferrer">{url}</a>
        })
    };
    let own = move || {
        has_photo.get().then(|| {
            view! {
                {link}
                <SiteInput label=named("service.site.imageAlt") placeholder=tp("imageAlt") value=alt class=SITE_FIELD
                    on_save=move |alt| on_edit.get_value()(Edit::Alt(alt)) />
                <button type="button" class=SMALL_BUTTON disabled=busy on:click=move |_| {
                    broken.set(false);
                    on_edit.get_value()(Edit::Remove);
                }>
                    {tp("imageRemove")}
                </button>
            }
        })
    };
    view! {
        <fieldset class="flex min-w-0 flex-col gap-2">
            <legend class="text-xs font-semibold text-ink-muted">{label}</legend>
            {picture}
            <label class=SMALL_BUTTON>
                <input type="file" accept="image/jpeg,image/png,image/webp" class="sr-only" aria-label=named("image.upload")
                    disabled=busy on:change=pick />
                {move || ts(if busy.get() { "image.uploading" } else { "image.upload" })}
            </label>
            <div class="flex flex-wrap gap-1">
                <input type="url" aria-label=named("service.site.imageUrl") placeholder="https://..."
                    class=format!("{SITE_FIELD} min-w-0 flex-1") prop:value=url disabled=busy
                    on:input=move |event| url.set(event_target_value(&event)) />
                <button type="button" class=SMALL_BUTTON on:click=attach
                    disabled=move || busy.get() || url.with(|url| js_trim(url).is_empty())>
                    {tp("imageAttach")}
                </button>
            </div>
            {own}
            {move || Some(error.get()).filter(|error| !error.is_empty())
                .map(|error| view! { <small role="alert" class="text-danger">{error}</small> })}
        </fieldset>
    }
}

/// The photo, and with `pair` its «До».
#[component]
fn PhotoPair(
    #[prop(into)] title: Signal<String>,
    photos: Memo<Photos>,
    pair: bool,
    on_edit: Rc<dyn Fn(bool, Edit)>,
) -> impl IntoView {
    let edit = |before: bool| -> OnEdit {
        let on_edit = on_edit.clone();
        Rc::new(move |edit| on_edit(before, edit))
    };
    let before = pair.then(|| {
        let label = Signal::derive(move || format!("{} · {}", title.get(), tp("imageBefore")));
        let photo = Memo::new(move |_| photos.with(|photos| photos.before.clone()));
        view! { <PhotoEditor label photo on_edit=edit(true) /> }
    });
    let after = Memo::new(move |_| photos.with(|photos| photos.after.clone()));
    view! {
        <div class="grid min-w-0 gap-3">
            <PhotoEditor label=title photo=after on_edit=edit(false) />
            {before}
        </div>
    }
}

fn retry<T: Clone + PartialEq + Serialize + Send + Sync + 'static>(
    draft: StoredValue<Draft<T>, LocalStorage>,
) -> impl IntoView {
    let failed = draft.with_value(|draft| draft.failed);
    move || {
        failed.get().then(|| {
            view! {
                <button type="button" class=SMALL_BUTTON on:click=move |_| draft.get_value().update(|_| true)>
                    {tp("imageRetry")}
                </button>
            }
        })
    }
}

#[component]
pub fn ServiceMedia(
    texts: PageTexts,
    product: Uuid,
    field: &'static str,
    title: String,
    #[prop(optional)] pair: bool,
) -> impl IntoView {
    let wire = texts.value(field);
    let saved = Memo::new(move |_| {
        let wire = wire.get();
        let photos = serde_json::from_str::<Photos>(&wire).unwrap_or_default();
        (photos, wire)
    });
    let body: Body<Photos> =
        |next, _, wire| serde_json::json!({ "previous_media": wire, "value": json(next) });
    let draft = Draft::new(saved, use_audit().saver(), product, field, body);
    let shown = draft.shown;
    let photos = Memo::new(move |_| {
        let draft = shown.get();
        draft.unwrap_or_else(|| saved.with(|saved| saved.0.clone()))
    });
    let draft = StoredValue::new_local(draft);
    let own = draft.get_value();
    let edit = move |before, edit| {
        own.update(|photos| {
            photos.edit(before, edit);
            true
        });
    };
    view! {
        <div class="min-w-0">
            <PhotoPair title photos pair on_edit=Rc::new(edit) />
            {retry(draft)}
        </div>
    }
}

/// A list text whose cards have photos.
#[component]
pub fn ServiceMediaCards(
    texts: PageTexts,
    product: Uuid,
    /// The list text.
    source: Memo<String>,
    field: &'static str,
    label: String,
    title: String,
    placeholder: String,
    min: usize,
    grid: &'static str,
    #[prop(optional)] pair: bool,
    /// What stands above the photos of a card.
    head: fn(Signal<usize>) -> AnyView,
) -> impl IntoView {
    let wire = texts.value(field);
    let saved = Memo::new(move |_| {
        let wire = wire.get();
        (source.with(|source| saved_cards(source, &wire, min)), wire)
    });
    let body: Body<MediaCards> = |next, previous, wire| {
        serde_json::json!({
            "previous_source": previous.source,
            "previous_media": wire,
            "value": json(next),
        })
    };
    let draft = Draft::new(saved, use_audit().saver(), product, field, body);
    let shown = draft.shown;
    let list = Memo::new(move |_| {
        let draft = shown.get();
        draft.unwrap_or_else(|| saved.with(|saved| saved.0.clone()))
    });
    let draft = StoredValue::new_local(draft);
    let ids = Memo::new(move |_| {
        list.with(|list| {
            list.cards
                .iter()
                .map(|card| card.id.clone())
                .collect::<Vec<_>>()
        })
    });
    let strings = StoredValue::new((label, title, placeholder));
    let card = move |id: String| {
        let id = StoredValue::new(id);
        let at = Memo::new(move |previous: Option<&usize>| {
            let at = ids.with(|ids| id.with_value(|id| ids.iter().position(|of| of == id)));
            at.or(previous.copied()).unwrap_or_default()
        });
        let own = Memo::new(move |previous: Option<&MediaCard>| {
            let find = |list: &MediaCards| {
                let mut cards = list.cards.iter();
                id.with_value(|id| cards.find(|card| card.id == *id).cloned())
            };
            list.with(find)
                .or_else(|| previous.cloned())
                .expect("a listed card exists when it is mounted")
        });
        let (label, title, placeholder) = strings.get_value();
        let edit_card = {
            let (draft, id) = (draft.get_value(), id.get_value());
            Rc::new(move |edit: &mut dyn FnMut(&mut MediaCard), text: bool| {
                draft.update(|list| {
                    let Some(card) = list.cards.iter_mut().find(|card| card.id == id) else {
                        return false;
                    };
                    edit(card);
                    if text {
                        list.source = list.joined();
                    }
                    list.edited = true;
                    true
                });
            })
        };
        let photo = {
            let edit_card = edit_card.clone();
            move |before: bool, edit: Edit| {
                let mut edit = Some(edit);
                edit_card(
                    &mut |card| {
                        if let Some(edit) = edit.take() {
                            card.photos.edit(before, edit);
                        }
                    },
                    false,
                );
            }
        };
        let edit_card = StoredValue::new_local(edit_card);
        let save = move |text: String| {
            edit_card.get_value()(&mut |card| card.text.clone_from(&text), true);
        };
        let remove = move |_| {
            draft.get_value().update(|list| {
                let id = id.get_value();
                let Some(at) = list.cards.iter().position(|card| card.id == id) else {
                    return false;
                };
                let removed = list.cards.remove(at);
                if !js_trim(&removed.text).is_empty() {
                    list.source = list.joined();
                }
                list.edited = true;
                true
            });
        };
        let numbered =
            move |text: String| Signal::derive(move || format!("{text} · {}", at.get() + 1));
        let remove_label = {
            let label = label.clone();
            move || {
                let n = (at.get() + 1).to_string();
                ts_args("service.site.remove", &[("label", &label), ("n", &n)])
            }
        };
        view! {
            <article class="flex min-w-0 flex-col gap-3 rounded-[14px] border border-line bg-surface p-4">
                {head(at.into())}
                <PhotoPair title=numbered(title) pair on_edit=Rc::new(photo)
                    photos=Memo::new(move |_| own.with(|card| card.photos.clone())) />
                <SiteInput label=numbered(label) placeholder multiline=true on_save=save
                    value=Memo::new(move |_| own.with(|card| card.text.clone()))
                    class=format!("{SITE_FIELD} min-h-[52px] resize-y") />
                <button type="button" class=SMALL_BUTTON on:click=remove>{remove_label}</button>
            </article>
        }
    };
    let add = move |_| {
        draft.get_value().update(|list| {
            let id = window().crypto().expect("crypto").random_uuid();
            list.cards.push(MediaCard {
                id,
                text: String::new(),
                photos: Photos::default(),
            });
            true
        });
    };
    view! {
        <div class="flex min-w-0 flex-col gap-3">
            <div class=format!("grid min-w-0 items-start gap-5 {grid}")>
                <For each=move || ids.get() key=|id| id.clone() children=card />
            </div>
            <button type="button" class=SMALL_BUTTON disabled=move || ids.with(|ids| ids.len() >= 50) on:click=add>
                {tp("add")}
            </button>
            {retry(draft)}
        </div>
    }
}
