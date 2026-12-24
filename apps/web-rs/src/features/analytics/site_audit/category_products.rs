//! «Товары · список» of a category page: the category's positions in order,
//! «Что мешает готовности», card settings. Port of `Products`, `ProductCard`
//! and `CtaInput` in `site-audit-categories.tsx`.

use guru_contracts::{CategoryProduct, MoveDirection, ProductMoveInput, UrlIssue, Uuid};
use guru_ui::Disclosure;
use leptos::context::Provider;
use leptos::{prelude::*, wasm_bindgen::JsCast};

use super::categories::{Page, tc, tc_args};
use super::cta::{CtaPicker, ProductCtas};
use super::site::{SITE_EMPTY, SiteGrid};
use super::state::use_leave;
use super::view::image_src;
use crate::app::AppConfig;
use crate::features::analytics::keyed_rows::KeyedRows;
use crate::features::gates::jump;
use crate::forms::serial_save::js_trim;

const INPUT: &str = "w-full rounded-lg border border-line bg-surface px-2 py-1.5";

fn tp(key: &str) -> String {
    tc(&format!("products.{key}"))
}

fn description_id(page: Uuid, product: Uuid) -> String {
    format!("category-description-{page}-{product}")
}

/// Open the card's settings at its description.
fn show_description(page: Uuid, product: Uuid) {
    let Some(input) = document().get_element_by_id(&description_id(page, product)) else {
        return;
    };
    let details = input.closest("details").ok().flatten();
    if let Some(details) = details.and_then(|d| d.dyn_into::<web_sys::HtmlDetailsElement>().ok()) {
        details.set_open(true);
    }
    let _ = input.unchecked_into::<web_sys::HtmlElement>().focus();
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Problem {
    Description,
    NoUrl,
    BadUrl,
}

#[component]
pub fn Products(page: Page) -> impl IntoView {
    let order = page.pick(|page| {
        let products = page.products.iter();
        products.map(|x| x.id.to_string()).collect::<Vec<_>>()
    });
    let none = Memo::new(move |_| order.with(Vec::is_empty));
    let issues = page.pick(|page| {
        let mut issues = Vec::new();
        for x in page.products.iter().filter(|_| page.category_id.is_some()) {
            if js_trim(&x.description).is_empty() {
                issues.push((x.id, Problem::Description, x.name.clone()));
            }
            match x.url_issue {
                UrlIssue::None => {}
                UrlIssue::Missing => issues.push((x.id, Problem::NoUrl, x.name.clone())),
                UrlIssue::Invalid => issues.push((x.id, Problem::BadUrl, x.name.clone())),
            }
        }
        issues
    });
    let blocked = Memo::new(move |_| issues.with(|issues| !issues.is_empty()));
    let issue = move |(product, problem, name): (Uuid, Problem, String)| {
        let (text, action) = match problem {
            Problem::Description => ("noDescription", "fillDescription"),
            Problem::NoUrl => ("noUrl", "setUrl"),
            Problem::BadUrl => ("badUrl", "fixUrl"),
        };
        view! {
            <li>
                {tc_args(&format!("products.{text}"), &[("name", &name)])}
                " "
                <button type="button" class="underline" on:click=move |_| match problem {
                    Problem::Description => show_description(page.id, product),
                    _ => jump("marketing-system"),
                }>
                    {tp(action)}
                </button>
            </li>
        }
    };
    let keyed = KeyedRows::new(order);
    let list = move || {
        view! {
            <div class="flex flex-col gap-3">
                {move || blocked.get().then(|| view! {
                    <aside aria-live="polite" class="rounded-lg border border-line bg-canvas p-2 text-xs">
                        <strong>{tp("readiness")}</strong>
                        <ul class="mt-1 list-disc pl-4">
                            <For each=move || issues.get() key=|issue| issue.clone() children=issue />
                        </ul>
                    </aside>
                })}
                <SiteGrid>
                    <For each=move || keyed.mounted() key=|id| id.clone() children=move |key| view! {
                        <Provider value=keyed><ProductCard page order key keyed /></Provider>
                    } />
                </SiteGrid>
            </div>
        }
    };
    move || {
        if none.get() {
            view! { <p class=SITE_EMPTY>{tp("empty")}</p> }.into_any()
        } else {
            list().into_any()
        }
    }
}

#[component]
fn ProductCard(
    page: Page,
    order: Memo<Vec<String>>,
    key: String,
    keyed: KeyedRows,
) -> impl IntoView {
    let id: Uuid = key.parse().unwrap_or_default();
    let product = page.pick(move |page| page.products.iter().find(|x| x.id == id).cloned());
    let product = Memo::new(move |previous: Option<&CategoryProduct>| {
        product
            .get()
            .or_else(|| previous.cloned())
            .expect("a listed product exists when it is mounted")
    });
    let text = move |read: fn(&CategoryProduct) -> &String| {
        Memo::new(move |_| product.with(|x| read(x).clone()))
    };
    let (name, image, description, price) = (
        text(|x| &x.name),
        text(|x| &x.image),
        text(|x| &x.description),
        text(|x| &x.price),
    );
    let (place, of) = (key.clone(), key.clone());
    let first = Memo::new(move |_| order.with(|order| order.first() == Some(&place)));
    let last = Memo::new(move |_| order.with(|order| order.last() == Some(&of)));

    let origin = expect_context::<AppConfig>().api_origin;
    let broken = RwSignal::new(false);
    let photo = Memo::new(move |_| !broken.get() && image.with(|image| !image.is_empty()));
    let src = Memo::new(move |_| {
        let src = image.with(|image| image_src(image, &origin));
        (!src.is_empty()).then_some(src)
    });
    let picture = move || {
        if photo.get() {
            view! {
                <img src=move || src.get() alt=name class="h-full w-full object-cover" on:error=move |_| broken.set(true) />
            }
            .into_any()
        } else {
            tp("photoLater").into_any()
        }
    };

    let arrow = move |direction: MoveDirection| {
        let (title, label, sign, end) = match direction {
            MoveDirection::Up => ("up", "products.moveUp", "↑", first),
            MoveDirection::Down => ("down", "products.moveDown", "↓", last),
        };
        let category = page.pick(|page| page.category_id);
        let shift = move |_| {
            let Some(category) = category.get_untracked() else {
                return;
            };
            page.audit.saver().save(async move |api, project| {
                let body = ProductMoveInput { direction };
                api.move_category_product(project, category, id, &body)
                    .await
            });
        };
        view! {
            <button type="button" class="rounded border border-line px-1.5 text-xs disabled:opacity-40" title=tp(title)
                aria-label=move || tc_args(label, &[("name", &name.get())]) disabled=end on:click=shift>
                {sign}
            </button>
        }
    };
    let save =
        move |part: &str, value: String| page.set_field(format!("product:{id}:{part}"), value);
    let source = move || tc_args("products.source", &[("name", &name.get())]);
    let details = text(|x| &x.details);
    let ordered = text(|x| &x.order);
    let choices = Memo::new(move |_| product.with(|x| x.cta_choices.clone()));
    let describe = Signal::derive(move || {
        let text = description.get();
        if text.is_empty() {
            tp("descriptionPlaceholder")
        } else {
            text
        }
    });
    view! {
        <article node_ref=keyed.row(key)
            class="flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line bg-surface p-3.5">
            <div class="grid aspect-[4/3] place-content-center overflow-hidden rounded-[10px] bg-ink/[0.07] text-center text-xs font-bold text-ink-muted">
                {picture}
            </div>
            <div class="flex items-start justify-between gap-2">
                <h3 class="text-base leading-snug font-bold">
                    {name}
                    " "
                    <button type="button" class="text-ink-muted" aria-label=source title=source
                        on:click=move |_| jump("marketing-system")>
                        "↗"
                    </button>
                </h3>
                <div class="flex gap-1">{arrow(MoveDirection::Up)}{arrow(MoveDirection::Down)}</div>
            </div>
            <p class=move || if description.with(String::is_empty) { "text-sm font-semibold text-ink-muted" } else { "text-sm" }>
                {move || Some(description.get()).filter(|text| !text.is_empty()).unwrap_or_else(|| tp("descriptionMissing"))}
            </p>
            {move || Some(price.get()).filter(|price| !price.is_empty())
                .map(|price| view! { <strong class="text-base">{price}</strong> })}
            <div class="flex flex-wrap gap-2 text-[13px] font-semibold">
                <span class="rounded-[7px] border border-brand bg-brand px-3 py-1.5 text-on-brand">{ordered}</span>
                <span class="rounded-[7px] border border-brand px-3 py-1.5 text-brand">{details}</span>
            </div>
            <Disclosure preference="site-audit-categories:ProductCard">
                <summary class="cursor-pointer text-xs text-ink-muted">{tp("customize")}</summary>
                <div class="flex flex-col gap-2 pt-2">
                    <CardInput label=tp("image") value=image placeholder=Signal::stored("https://...".to_owned())
                        on_save=move |value| save("image", value) />
                    <CardInput label=tp("description") id=description_id(page.id, id) value=text(|x| &x.description_input)
                        placeholder=describe on_save=move |value| save("description", value) />
                    <CardInput label=tp("price") value=price placeholder=Signal::stored(tp("pricePlaceholder"))
                        on_save=move |value| save("price", value) />
                    <Provider value=ProductCtas(choices.into())>
                        <CardInput label=tp("order") value=ordered placeholder=ordered pick_cta=true
                            on_save=move |value| save("order", value) />
                        <CardInput label=tp("details") value=details placeholder=details pick_cta=true
                            on_save=move |value| save("details", value) />
                    </Provider>
                </div>
            </Disclosure>
        </article>
    }
}

/// A setting of the card; another saved value starts a new field.
#[component]
fn CardInput(
    label: String,
    #[prop(optional, into)] id: Option<String>,
    value: Memo<String>,
    #[prop(into)] placeholder: Signal<String>,
    /// The button texts offer the CTAs of the product.
    #[prop(optional)]
    pick_cta: bool,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    let leave = use_leave();
    let open = RwSignal::new(false);
    let input = move |saved: String| {
        let initial = saved.clone();
        let left = Callback::new(move |next: String| {
            if next != saved {
                on_save.run(next);
            }
        });
        view! {
            <input id=id.clone() class=INPUT prop:value=initial placeholder=placeholder
                aria-haspopup=pick_cta.then_some("dialog")
                on:click=move |_| if pick_cta { open.set(true) }
                on:blur=move |event| leave(&event, left) />
        }
    };
    let input =
        view! { <For each=move || [value.get()] key=|value| value.clone() children=input /> };
    let field = if pick_cta {
        view! {
            <span class="relative flex items-start gap-1">
                {input}
                <CtaPicker open value on_pick=on_save />
            </span>
        }
        .into_any()
    } else {
        input.into_any()
    };
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-xs text-ink-muted">{label}</span>
            {field}
        </label>
    }
}
