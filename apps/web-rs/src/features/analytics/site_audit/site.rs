//! Pieces of the company page cards drawn as the site the visitor sees. Port of
//! `site-audit-company.tsx` and `SiteFrame` in `site-audit-site.tsx`.

use guru_contracts::{
    AuditCard, CategoryDescriptionInput, CategoryMoveInput, HomeCategory, MoveDirection, Uuid,
};
use leptos::{html, prelude::*};

use super::image::SiteImage;
use super::state::{Saver, ts, ts_args, use_audit};
use super::text::{SiteCtaField, SiteInput, SiteLook};
use super::view::char_count;

/// A boxed group of the page.
pub const SITE_CARD: &str =
    "flex min-w-0 flex-col gap-2 rounded-[10px] border border-line bg-surface p-3";
/// A small white action on the page.
pub const PAGE_BUTTON: &str = "inline-flex min-h-8 items-center justify-center gap-1 self-start rounded-lg border border-line bg-surface px-3 py-1 text-xs font-bold text-ink hover:bg-canvas disabled:cursor-default disabled:opacity-40";
/// An empty state inside the page («Категории не добавлены»…).
pub const SITE_EMPTY: &str = "self-start rounded-md border border-line px-2 py-1 text-[11px] leading-snug font-semibold text-ink-muted";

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
pub fn CategoryCard(
    category: Memo<HomeCategory>,
    /// Whether the card is the first and the last one.
    #[prop(into)]
    ends: Signal<(bool, bool)>,
    node: NodeRef<html::Article>,
    image_summary: String,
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
    let arrow = move |direction: MoveDirection| {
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
                summary=image_summary on_save=on_image />
            <div class="flex min-w-0 flex-col gap-3 p-3.5">
                <div class="flex items-start justify-between gap-2">
                    <h3 class="text-lg leading-snug font-bold" title=ts("home.categoryName")>{name}</h3>
                    <span class="flex gap-0.5">{arrow(MoveDirection::Up)}{arrow(MoveDirection::Down)}</span>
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
