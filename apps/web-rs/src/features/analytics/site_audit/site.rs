//! Pieces of the company page cards drawn as the site the visitor sees. Port of
//! `site-audit-company.tsx` and `SiteFrame` in `site-audit-site.tsx`.

use guru_contracts::{
    AuditCard, CategoryDescriptionInput, CategoryMoveInput, HomeCategory, MoveDirection, Uuid,
};
use guru_ui::use_controlled_select;
use leptos::{html, prelude::*};

use super::image::SiteImage;
use super::state::{Saver, ts, ts_args, use_audit};
use super::text::{PageTexts, SiteCtaField, SiteInput, SiteLook};
use super::view::char_count;
use crate::features::analytics::keyed_rows::KeyedRows;

/// A boxed group of the page.
pub const SITE_CARD: &str =
    "flex min-w-0 flex-col gap-2 rounded-[10px] border border-line bg-surface p-3";
/// A small white action on the page.
pub const PAGE_BUTTON: &str = "inline-flex min-h-8 items-center justify-center gap-1 self-start rounded-lg border border-line bg-surface px-3 py-1 text-xs font-bold text-ink hover:bg-canvas disabled:cursor-default disabled:opacity-40";
/// An empty state inside the page («Категории не добавлены»…).
pub const SITE_EMPTY: &str = "self-start rounded-md border border-line px-2 py-1 text-[11px] leading-snug font-semibold text-ink-muted";

/// A small muted line over a page block («Помощь с выбором», «Отзывы и кейсы»).
pub const SITE_KICKER: &str =
    "text-[11px] leading-snug font-extrabold tracking-[0.04em] text-ink-muted uppercase";

/// The box of a text typed in place on a product page: the place it stands in
/// adds the size and the font.
pub const SITE_BOX: &str = "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted placeholder:font-normal";
/// The common page field: 15 px text in a 42 px box.
pub const SITE_FIELD: &str = "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted placeholder:font-normal w-full min-h-[42px] px-[11px] py-[9px] text-[15px] leading-normal";
/// Sizes of the page headings typed in place.
pub const SITE_H1: &str =
    "min-h-11 px-1 py-0.5 text-[clamp(28px,3vw,40px)] leading-[1.2] font-bold tracking-[-0.025em]";
pub const SITE_H2: &str = "min-h-11 px-1 py-0.5 text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em]";
/// A small white action inside a product page.
pub const SMALL_BUTTON: &str = "inline-flex min-h-8 items-center justify-center gap-1 self-start rounded-full border border-ink-faint/60 bg-surface px-3 py-1 text-[13px] font-semibold text-ink hover:bg-canvas disabled:cursor-default disabled:opacity-50";

/// The page as a browser window with its address.
#[component]
pub fn SiteWindow(
    #[prop(into)] url: Signal<String>,
    label: String,
    children: Children,
) -> impl IntoView {
    let address = move || {
        Some(url.get())
            .filter(|url| !url.is_empty())
            .unwrap_or_else(|| ts("site.noUrl"))
    };
    view! {
        <section aria-label=label class="overflow-hidden rounded-xl border border-line bg-surface">
            <div class="flex items-center gap-2 border-b border-line bg-canvas px-3 py-2">
                <span aria-hidden="true" class="flex gap-1">
                    {[(); 3].map(|()| view! { <span class="size-2.5 rounded-full bg-line"></span> })}
                </span>
                <span class="min-w-0 flex-1 truncate rounded-md border border-line bg-surface px-2 py-0.5 text-xs text-ink-muted">
                    {address}
                </span>
            </div>
            <div class="flex flex-col gap-3 p-3">{children()}</div>
        </section>
    }
}

/// The grey place of a picture.
#[component]
pub fn SitePhoto(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] hint: Option<Signal<String>>,
    #[prop(default = "")] class: &'static str,
) -> impl IntoView {
    view! {
        <span class=format!("grid aspect-[4/3] min-w-0 place-content-center gap-2 overflow-hidden rounded-[10px] border border-line bg-ink/[0.07] text-center text-ink-muted {class}")>
            <b class="text-xs font-black">{title}</b>
            {hint.map(|hint| view! { <small class="text-[11px]">{hint}</small> })}
        </span>
    }
}

/// A muted bold caption of a page area.
#[component]
pub fn SiteHint(text: String) -> impl IntoView {
    view! { <span class="block text-[11px] leading-snug font-bold text-ink-muted">{text}</span> }
}

/// The page inside the editor: a white page with its own padding.
#[component]
pub fn SiteFrame(children: Children) -> impl IntoView {
    view! {
        <div class="@container flex min-w-0 flex-col gap-5 rounded-[11px] border border-line bg-surface p-[clamp(14px,2.4vw,28px)]">
            {children()}
        </div>
    }
}

/// A grid of page cards: one column on a narrow page, two or three on a wide one.
#[component]
pub fn SiteGrid(#[prop(optional)] two: bool, children: Children) -> impl IntoView {
    let class = if two {
        "grid min-w-0 gap-4 @lg:grid-cols-2"
    } else {
        "grid min-w-0 gap-4 @lg:grid-cols-2 @2xl:grid-cols-3"
    };
    view! { <div class=class>{children()}</div> }
}

/// A category card: the photo area, the name with ↑ / ↓ of the registry, the
/// registry description with its meter, the CTA shared with «Каталог (хаб)».
#[component]
fn CategoryCard(
    category: Memo<HomeCategory>,
    /// Whether the card is the first and the last one, when it can be moved.
    ends: Option<Memo<(bool, bool)>>,
    node: NodeRef<html::Article>,
    image_summary: String,
    image_label: Option<String>,
    cta_title: String,
    on_image: impl Fn(&Saver, String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    const ARROW: &str = "rounded-md px-1.5 text-sm text-ink-muted hover:bg-canvas hover:text-ink disabled:opacity-30";
    let audit = use_audit();
    let id: Uuid = category.with_untracked(|category| category.id);
    let text = move |read: fn(&HomeCategory) -> &String| {
        Memo::new(move |_| category.with(|category| read(category).clone()))
    };
    let name = text(|c| &c.name);
    let description = text(|c| &c.description);
    let count = RwSignal::new(description.with_untracked(|text| char_count(text)));
    let arrow = move |ends: Memo<(bool, bool)>, direction: MoveDirection| {
        let up = direction == MoveDirection::Up;
        let (title, label, sign) = if up {
            ("home.up", "home.moveUp", "↑")
        } else {
            ("home.down", "home.moveDown", "↓")
        };
        view! {
            <button type="button" class=ARROW title=ts(title)
                aria-label=move || ts_args(label, &[("name", &name.get())])
                disabled=move || { let (first, last) = ends.get(); if up { first } else { last } }
                on:click=move |_| audit.saver().save(async move |api, project| {
                    api.move_site_audit_category(project, id, &CategoryMoveInput { direction }).await
                })>
                {sign}
            </button>
        }
    };
    let describe = move |value: String| {
        audit.saver().save(async move |api, project| {
            let body = CategoryDescriptionInput { value };
            api.set_site_audit_category_description(project, id, &body)
                .await
        });
    };
    view! {
        <article node_ref=node class="flex min-w-0 flex-col overflow-hidden rounded-[14px] border border-line bg-surface">
            <SiteImage class_name="[&>label]:aspect-[4/3] [&>label]:rounded-none" value=text(|c| &c.image)
                summary=image_summary label=image_label on_save=on_image />
            <div class="flex min-w-0 flex-col gap-3 p-3.5">
                <div class="flex items-start justify-between gap-2">
                    <h3 class="text-lg leading-snug font-bold" title=ts("home.categoryName")>{name}</h3>
                    {ends.map(|ends| view! {
                        <span class="flex gap-0.5">{arrow(ends, MoveDirection::Up)}{arrow(ends, MoveDirection::Down)}</span>
                    })}
                </div>
                <div class="flex min-w-0 flex-col gap-1">
                    <span class="flex flex-wrap justify-between gap-x-2 text-[11px] leading-snug">
                        <span class="font-[650] text-ink">{ts("home.categoryDescription")}</span>
                        <small aria-hidden="true" class="text-[11px] text-ink-muted">
                            {move || ts_args("home.meter", &[("count", &count.get().to_string())])}
                        </small>
                    </span>
                    <SiteInput label=ts("home.categoryDescription") value=description multiline=true
                        placeholder=ts("home.categoryPlaceholder") class=SiteLook::Area.class()
                        on_input=Callback::new(move |text: String| count.set(char_count(&text))) on_save=describe />
                </div>
                <span class="flex">
                    <SiteCtaField label=ts("cta") caption=ts("cta") title=cta_title value=text(|c| &c.cta)
                        placeholder=ts("home.ctaPlaceholder")
                        on_save=move |value| audit.saver().set_field(AuditCard::CatalogHub, format!("cta:{id}"), value) />
                </span>
            </div>
        </article>
    }
}

/// The registry's categories in order, or `empty`.
#[component]
pub fn CategoryGrid(
    categories: Memo<Vec<HomeCategory>>,
    /// «↑ / ↓» of the registry.
    #[prop(optional)]
    movable: bool,
    empty: String,
    image_summary: String,
    #[prop(optional, into)] image_label: Option<String>,
    cta_title: String,
    on_image: impl Fn(&Saver, Uuid, String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let order = Memo::new(move |_| {
        categories.with(|all| all.iter().map(|c| c.id.to_string()).collect::<Vec<_>>())
    });
    let none = Memo::new(move |_| order.with(Vec::is_empty));
    let keyed = KeyedRows::new(order);
    let texts = StoredValue::new((image_summary, image_label, cta_title));
    let card = move |key: String| {
        let row = StoredValue::new(key.clone());
        let id: Uuid = key.parse().unwrap_or_default();
        let category = Memo::new(move |previous: Option<&HomeCategory>| {
            categories
                .with(|all| all.iter().find(|c| c.id == id).cloned())
                .or_else(|| previous.cloned())
                .expect("a listed category exists when it is mounted")
        });
        let ends = movable.then(|| {
            Memo::new(move |_| {
                order.with(|order| {
                    row.with_value(|key| (order.first() == Some(key), order.last() == Some(key)))
                })
            })
        });
        let (image_summary, image_label, cta_title) = texts.get_value();
        view! {
            <CategoryCard category ends node=keyed.row(key) image_summary image_label cta_title
                on_image=move |saver, value| on_image(saver, id, value) />
        }
    };
    move || {
        if none.get() {
            view! { <p class=SITE_EMPTY>{empty.clone()}</p> }.into_any()
        } else {
            view! {
                <SiteGrid>
                    <For each=move || keyed.mounted() key=|id| id.clone() children=card />
                </SiteGrid>
            }
            .into_any()
        }
    }
}

/// «3 фактоида» of «Главная»: each fact typed in its own card.
#[component]
pub fn FactCard(
    label: String,
    hint: String,
    #[prop(into)] value: Signal<String>,
    placeholder: String,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    let (aria, caption) = (label.clone(), label.clone());
    view! {
        <div role="group" aria-label=aria class="flex min-w-0 flex-col gap-1 rounded-[14px] border border-line p-3">
            <span class="flex flex-wrap items-baseline gap-x-[7px] text-[11px] leading-snug font-[650]">
                {caption}
                <small class="text-[11px] font-normal text-ink-muted">{hint}</small>
            </span>
            <SiteInput label value placeholder class=SiteLook::Text.class() on_save />
        </div>
    }
}

/// The section's own settings under the page: «Есть отзывы/кейсы», «Обложка»…
#[component]
pub fn SiteSettings(children: Children) -> impl IntoView {
    view! { <div class="flex flex-wrap items-center gap-x-6 gap-y-3 border-t border-line pt-3">{children()}</div> }
}

/// One setting of `SiteSettings`: its label on the left, the choice on the right.
#[component]
pub fn SiteSetting(
    label: String,
    #[prop(into)] value: Signal<String>,
    /// Values with their labels.
    #[prop(into)]
    options: Signal<Vec<(&'static str, String)>>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    let node = NodeRef::new();
    use_controlled_select(node, value.into());
    let change = move |event| {
        let chosen = event_target_value(&event);
        // Controlled: the choice changes with the answer.
        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&value.get_untracked());
        on_change.run(chosen);
    };
    view! {
        <label class="flex items-center gap-3 text-[11px] leading-snug font-bold">
            <span class="max-w-28">{label}</span>
            <select node_ref=node on:change=change
                class="min-h-[42px] min-w-40 rounded-[10px] border border-line bg-surface px-2 text-sm font-semibold">
                {move || options.get().into_iter().map(|(value, label)| view! { <option value=value>{label}</option> }).collect_view()}
            </select>
        </label>
    }
}

/// «Есть отзывы/кейсы» of the hub and the category pages.
#[component]
pub fn ReviewsSetting(texts: PageTexts) -> impl IntoView {
    const KEY: &str = "trust_has_reviews";
    let options = ["", "yes", "no"].map(|v| (v, ts(&format!("hub.reviews.{v}"))));
    view! {
        <SiteSettings>
            <SiteSetting label=ts("hub.hasReviews") value=texts.value(KEY) options=options.to_vec()
                on_change=move |value: String| texts.set(KEY, value) />
        </SiteSettings>
    }
}
