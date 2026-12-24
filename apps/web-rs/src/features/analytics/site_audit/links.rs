//! «Пагинация + перелинковка» of a page. Port of `LinkItem`, `PagePicker` and
//! `PaginationPreview` in `site-audit-parts.tsx`.

use guru_contracts::{HubLink, LinkGroup, LinkSource};
use leptos::prelude::*;

use super::state::{ts, ts_args};
use super::view::{Shown, pagination};
use crate::features::gates::jump;

const GROUPS: [LinkGroup; 5] = [
    LinkGroup::Categories,
    LinkGroup::Hub,
    LinkGroup::Products,
    LinkGroup::Company,
    LinkGroup::Other,
];

pub fn tl(key: &str) -> String {
    ts(&format!("hub.links.{key}"))
}

pub fn tl_args(key: &str, args: &[(&str, &str)]) -> String {
    ts_args(&format!("hub.links.{key}"), args)
}

/// The names with commas between them, or `nobody`.
fn names(all: &[String], nobody: &str) -> String {
    if all.is_empty() {
        tl(nobody)
    } else {
        all.join(", ")
    }
}

/// The linked pages: name ↗, URL path (or «нет URL в Платформе · Указать»),
/// «ссылаются», ×.
#[component]
pub fn LinkList(
    links: Memo<Vec<HubLink>>,
    /// Gets the page's key.
    #[prop(into)]
    on_remove: Callback<String>,
) -> impl IntoView {
    let keys = Memo::new(move |_| {
        links.with(|links| links.iter().map(|l| l.key.clone()).collect::<Vec<_>>())
    });
    let item = move |key: String| {
        let of = key.clone();
        let link = Memo::new(move |previous: Option<&HubLink>| {
            links
                .with(|links| links.iter().find(|link| link.key == of).cloned())
                .or_else(|| previous.cloned())
                .expect("a listed page exists when it is mounted")
        });
        let label = move || {
            link.with(|link| {
                if link.available {
                    link.name.clone()
                } else {
                    tl("unavailable")
                }
            })
        };
        let shown = move || {
            let label = label();
            if link.with(|link| link.available) {
                label
            } else {
                format!("{label} ?")
            }
        };
        let has_path = Memo::new(move |_| link.with(|link| !link.path.is_empty()));
        let available = Memo::new(move |_| link.with(|link| link.available));
        let address = move || {
            if has_path.get() {
                return view! { {move || link.with(|link| link.path.clone())} }.into_any();
            }
            view! {
                {tl("noUrl")}
                " "
                {move || available.get().then(|| view! {
                    <button type="button" class="underline" on:click=move |_| jump("marketing-system")>{tl("set")}</button>
                })}
            }
            .into_any()
        };
        view! {
            <div class="flex flex-col gap-0.5 rounded-lg border border-line p-2">
                <div class="flex items-start justify-between gap-2">
                    <span class=move || if has_path.get() { "font-medium" } else { "font-medium text-ink-faint" }>
                        {shown}
                        {move || has_path.get().then(|| view! { <span aria-hidden="true">" ↗"</span> })}
                    </span>
                    <button type="button" class="text-ink-muted hover:text-ink" title=tl("removeTitle")
                        aria-label=move || tl_args("remove", &[("name", &label())])
                        on:click=move |_| on_remove.run(key.clone())>
                        "×"
                    </button>
                </div>
                <small class="text-xs text-ink-muted">{address}</small>
                <small class="text-xs text-ink-faint">
                    {move || tl_args("incoming", &[("names", &link.with(|link| names(&link.incoming, "nobody")))])}
                </small>
            </div>
        }
    };
    view! {
        <div class="grid gap-2 sm:grid-cols-2">
            <For each=move || keys.get() key=|key| key.clone() children=item />
        </div>
    }
}

/// «Смотрите также» over the linked pages.
pub fn see_also() -> impl IntoView {
    view! {
        <span class="text-xs font-semibold uppercase tracking-wide text-ink-muted">{tl("seeAlso")}</span>
    }
}

/// Who links to the page itself, and how the pagination works.
#[component]
pub fn LinksNote(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] incoming: Signal<Vec<String>>,
) -> impl IntoView {
    let to_hub = move || {
        let names = incoming.with(|incoming| names(incoming, "nobodyYet"));
        tl_args("toHub", &[("name", &name.get()), ("names", &names)])
    };
    view! {
        <p class="text-xs text-ink-muted">{to_hub}</p>
        <p class="text-xs text-ink-faint">{tl("note")}</p>
    }
}

/// «+ Добавить страницу».
#[component]
pub fn AddLink(#[prop(into)] on_click: Callback<()>) -> impl IntoView {
    view! {
        <button type="button" class="self-start rounded border border-line px-2 py-1 text-xs"
            aria-label=tl("addLabel") title=tl("add") on:click=move |_| on_click.run(())>
            <span aria-hidden="true">"+"</span>
            " "
            {tl("add")}
        </button>
    }
}

/// «Страницы проекта» in groups; a pick is applied by «Подтвердить».
#[component]
pub fn PagePicker(
    choices: Memo<Vec<LinkSource>>,
    pending: RwSignal<Option<String>>,
    #[prop(into)] on_confirm: Callback<()>,
) -> impl IntoView {
    let choice = move |source: LinkSource| {
        let key = StoredValue::new(source.key);
        let picked =
            Memo::new(move |_| key.with_value(|key| pending.with(|of| of.as_ref() == Some(key))));
        let path = if source.path.is_empty() {
            tl("noUrl")
        } else {
            source.path
        };
        view! {
            <button type="button" role="menuitemradio" aria-checked=move || if picked.get() { "true" } else { "false" }
                class=move || format!("flex justify-between gap-2 rounded px-2 py-1 text-left {}",
                    if picked.get() { "bg-brand-soft" } else { "hover:bg-canvas" })
                on:click=move |_| pending.set(Some(key.get_value()))>
                <span>{source.name}</span>
                <small class="text-xs text-ink-muted">{path}</small>
            </button>
        }
    };
    let group = move |group: LinkGroup| {
        let items = Memo::new(move |_| {
            choices.with(|all| {
                let of = all.iter().filter(|source| source.group == group);
                of.cloned().collect::<Vec<_>>()
            })
        });
        let any = Memo::new(move |_| items.with(|items| !items.is_empty()));
        move || {
            any.get().then(|| {
                let title = tl(&format!("groups.{}", group.as_str()));
                let label = title.clone();
                view! {
                    <div role="group" aria-label=label class="flex flex-col gap-1">
                        <span class="text-xs font-semibold text-ink-muted">{title}</span>
                        <For each=move || items.get() key=|source| (source.key.clone(), source.name.clone(), source.path.clone()) children=choice />
                    </div>
                }
            })
        }
    };
    view! {
        <div role="menu" aria-label=tl("pages") class="flex flex-col gap-2 rounded-lg border border-line bg-surface p-2">
            {GROUPS.map(group)}
            <button type="button" class="self-end rounded border border-line px-2 py-1 text-xs disabled:opacity-40"
                disabled=move || pending.with(Option::is_none) on:click=move |_| on_confirm.run(())>
                {tl("confirm")}
            </button>
        </div>
    }
}

/// «Товары A-B из N» with page numbers and «Показать ещё».
#[component]
pub fn PaginationPreview(#[prop(into)] total: Signal<u32>) -> impl IntoView {
    let view = RwSignal::new(Shown {
        page: 1,
        ..Default::default()
    });
    let shown = Memo::new(move |_| pagination(total.get(), view.get()));
    let pages = Memo::new(move |_| shown.get().pages);
    let rest = Memo::new(move |_| {
        let shown = shown.get();
        shown.pages > 1 && shown.shown < total.get()
    });
    let count = move || {
        let of = shown.get();
        let [start, end, total] = [of.start, of.end, total.get()].map(|n| n.to_string());
        tl_args(
            "products",
            &[("start", &start), ("end", &end), ("total", &total)],
        )
    };
    let number = move |page: u32| {
        let current = move || (!view.get().more && shown.get().page == page).then_some("page");
        view! {
            <button type="button" class="rounded border border-line px-1.5" aria-current=current
                on:click=move |_| view.set(Shown { page, ..Default::default() })>
                {page}
            </button>
        }
    };
    let more = move |_| {
        let of = shown.get_untracked();
        view.update(|view| {
            *view = Shown {
                page: 1,
                shown: if view.more { of.shown } else { 0 } + of.size,
                more: true,
            };
        });
    };
    view! {
        <div class="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
            <span>{count}{move || (pages.get() == 1).then(|| tl("noPagination"))}</span>
            {move || (pages.get() > 1).then(|| view! {
                <nav aria-label=tl("pagesNav") class="flex gap-1">
                    <For each=move || 1..=pages.get() key=|page| *page children=number />
                </nav>
            })}
            {move || rest.get().then(|| view! {
                <button type="button" class="rounded border border-line px-1.5" on:click=more>{tl("more")}</button>
            })}
        </div>
    }
}
