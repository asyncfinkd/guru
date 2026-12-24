//! «Сравнение»: our product and one page of competitors, row by row.

use std::sync::Arc;

use guru_contracts::ProductComparisonOwn;
use wasm_bindgen::closure::Closure;

use super::criteria::Criteria;
use super::photo::PhotoChange;
use super::*;

pub(super) type Columns = Memo<Vec<Uuid>>;

/// What every row needs.
#[derive(Clone, Copy)]
pub(super) struct Rows {
    pub editor: Editor,
    pub data: Data,
    pub columns: Columns,
}

impl Rows {
    /// Tracks share the width and never grow with their text; only a screen
    /// narrower than the minimums scrolls sideways.
    pub fn template(self) -> String {
        let columns = self.columns.with(Vec::len) + 1;
        format!("grid-template-columns: minmax(6rem, 12rem) repeat({columns}, minmax(10rem, 1fr))")
    }

    pub fn row(
        self,
        label: impl IntoView,
        own: impl IntoView,
        cell: impl Fn(Memo<ProductCompetitor>) -> AnyView + Send + Sync + 'static,
    ) -> AnyView {
        let cell = Arc::new(cell);
        view! {
            <div class="grid min-w-fit items-start gap-2 border-t border-line py-2" style=move || self.template()>
                <div class="text-xs font-medium text-ink-muted">{label}</div>
                <div class="min-w-0 [overflow-wrap:anywhere]">{own}</div>
                <For each=move || self.columns.get() key=|id| *id let:id>
                    <div class="min-w-0 [overflow-wrap:anywhere]">{cell(competitor(self.data, id))}</div>
                </For>
            </div>
        }
        .into_any()
    }
}

/// Whether the screen shows one competitor per page.
fn use_narrow() -> Signal<bool> {
    let query = format!("(max-width: {}px)", pv::NARROW_WIDTH);
    let list = window().match_media(&query).ok().flatten();
    let narrow = RwSignal::new(list.as_ref().is_some_and(web_sys::MediaQueryList::matches));
    if let Some(list) = list {
        let watched = list.clone();
        let change = Closure::<dyn FnMut()>::new(move || {
            narrow.try_set(watched.matches());
        });
        let _ = list.add_event_listener_with_callback("change", change.as_ref().unchecked_ref());
        let listener = StoredValue::new_local((list, change));
        on_cleanup(move || {
            listener.try_with_value(|(list, change)| {
                let _ = list
                    .remove_event_listener_with_callback("change", change.as_ref().unchecked_ref());
            });
        });
    }
    narrow.into()
}

#[component]
pub(super) fn Grid(editor: Editor, data: Data) -> impl IntoView {
    let filter = RwSignal::new(None::<ProductCompetitorKind>);
    let page = RwSignal::new(0_usize);
    let narrow = use_narrow();
    let view = Memo::new(move |_| {
        data.with(|d| {
            let kinds = d.competitors.iter().map(|c| c.kind);
            pv::columns_page(kinds, filter.get(), page.get(), pv::page_size(narrow.get()))
        })
    });
    let columns = Memo::new(move |_| {
        view.with(|view| {
            data.with(|d| {
                let ids = view
                    .rows
                    .iter()
                    .filter_map(|index| d.competitors.get(*index));
                ids.map(|c| c.id).collect::<Vec<_>>()
            })
        })
    });
    let rows = Rows {
        editor,
        data,
        columns,
    };
    let own = Memo::new(move |_| data.with(|d| d.own.clone()));
    let own_search =
        Memo::new(move |_| own.with(|own| !own.title.is_empty() || !own.description.is_empty()));
    let own_landing =
        Memo::new(move |_| own.with(|own| !own.about.is_empty() || !own.url.is_empty()));
    let own_url = move || {
        let url = own.with(|own| own.url.clone());
        if url.is_empty() {
            tp("grid.noAddress")
        } else {
            url
        }
    };
    let own_empty = move || {
        view! {
            <div class=MUTED>
                {tp("grid.empty")}" ·"{" "}
                <button type="button" class=LINK on:click=move |_| open_page("product-card-block")>
                    {tp("guide.openSource")}
                </button>
            </div>
        }
        .into_any()
    };
    let search = move |c: Memo<ProductCompetitor>| {
        filled_or_empty(
            editor,
            c,
            &["title", "description", "image"],
            false,
            move || {
                let of = |key| Signal::from(field(c, key));
                view! {
                <SearchCard editor title=of("title") url=of("landingUrl") description=of("description")
                    rating=of("rating") reviews=of("reviews") details=of("details") price=of("price") image=of("image") />
            }
            .into_any()
            },
        )
    };
    let landing = move |c: Memo<ProductCompetitor>| {
        filled_or_empty(
            editor,
            c,
            &["product", "landingUrl", "image"],
            true,
            move || view! { <CompetitorLanding editor competitor=c /> }.into_any(),
        )
    };
    let own_text =
        move |read: fn(&ProductComparisonOwn) -> String| Signal::derive(move || own.with(read));
    view! {
        <section class="flex flex-col gap-2">
            <h3 class="font-semibold">{tp("grid.title")}</h3>
            <Toolbar data filter page view />
            <div class="overflow-x-auto">
                {rows.row(
                    tp("grid.who"),
                    view! {
                        <header class="flex flex-col">
                            <strong>{tp("grid.we")}</strong>
                            <b>{move || own.with(|own| own.name.clone())}</b>
                            <small class=MUTED>{own_url}</small>
                            <span class=MUTED>{tp("grid.ourProduct")}</span>
                        </header>
                    },
                    move |c| view! { <Who editor data competitor=c /> }.into_any(),
                )}
                {rows.row(
                    tp("grid.search"),
                    move || if own_search.get() {
                        view! {
                            <SearchCard editor title=own_text(|own| own.title.clone()) url=own_text(|own| own.url.clone())
                                description=own_text(|own| own.description.clone()) rating=own_text(|_| String::new())
                                reviews=own_text(|own| own.reviews.to_string()) details=own_text(|own| own.details.clone())
                                price=own_text(|own| own.price.clone())
                                image=own_text(|own| own.image.clone().unwrap_or_default()) />
                        }
                        .into_any()
                    } else {
                        own_empty()
                    },
                    search,
                )}
                {rows.row(
                    tp("form.type"),
                    view! { <span class=MUTED>{tp("grid.typeOwn")}</span> },
                    move |c| view! { <KindChoice editor competitor=c name="product-type-grid" /> }.into_any(),
                )}
                {rows.row(
                    tp("grid.landing"),
                    move || if own_landing.get() {
                        view! { <OwnLanding editor own /> }.into_any()
                    } else {
                        own_empty()
                    },
                    landing,
                )}
                {rows.row(
                    tp("form.similarity"),
                    view! { <span class=MUTED>{tp("grid.similarityOwn")}</span> },
                    move |c| view! { <SimilarityChoice editor competitor=c name="product-similarity-grid" /> }.into_any(),
                )}
                <Criteria rows />
                {rows.row(
                    tp("grid.verified"),
                    view! { <span class=MUTED>{tp("grid.verifiedOwn")}</span> },
                    move |c| view! { <Verified editor competitor=c /> }.into_any(),
                )}
            </div>
        </section>
    }
}

/// A card once one of its fields is set, else «Не заполнено · Открыть источник».
fn filled_or_empty(
    editor: Editor,
    c: Memo<ProductCompetitor>,
    fields: &'static [&'static str],
    ctas: bool,
    card: impl Fn() -> AnyView + Send + 'static,
) -> AnyView {
    let filled = Memo::new(move |_| {
        c.with(|c| {
            let set = |key: &&str| c.fields.get(*key).is_some_and(|value| !value.is_empty());
            fields.iter().any(set) || (ctas && !c.ctas.is_empty())
        })
    });
    (move || {
        if filled.get() {
            card()
        } else {
            view! {
                <div class=MUTED>{tp("grid.empty")}" ·"{" "}<SourceLink editor competitor=c /></div>
            }
            .into_any()
        }
    })
    .into_any()
}

#[component]
fn Toolbar(
    data: Data,
    filter: RwSignal<Option<ProductCompetitorKind>>,
    page: RwSignal<usize>,
    view: Memo<pv::ColumnsPage>,
) -> impl IntoView {
    let button = move |kind: Option<ProductCompetitorKind>| {
        let pressed = Memo::new(move |_| filter.get() == kind);
        let label = move || {
            let count = data.with(|d| {
                let of = |c: &&ProductCompetitor| kind.is_none_or(|kind| c.kind == kind);
                d.competitors.iter().filter(of).count()
            });
            match kind {
                None => tp_count("grid.all", count as f64),
                Some(kind) => format!("{} · {count}", tp(&format!("types.{}", kind.as_str()))),
            }
        };
        view! {
            <button type="button" aria-pressed=move || pressed.get().to_string()
                class=move || format!(
                    "rounded-full border px-3 py-1 {}",
                    if pressed.get() { "border-ink bg-ink text-surface" } else { "border-line" }
                )
                on:click=move |_| {
                    filter.set(kind);
                    page.set(0);
                }>
                {label}
            </button>
        }
    };
    let pager = move || {
        view.with(|view| {
            let from = if view.total > 0 { view.start + 1 } else { 0 };
            let to = view.start + view.rows.len();
            tp_args(
                "grid.pager",
                &[
                    ("from", &from.to_string()),
                    ("to", &to.to_string()),
                    ("total", &view.total.to_string()),
                ],
            )
        })
    };
    let first = Memo::new(move |_| view.with(|view| view.page == 0));
    let last = Memo::new(move |_| view.with(|view| view.page == view.last_page));
    view! {
        <div class="flex flex-wrap items-center justify-between gap-2 text-xs">
            <div role="group" aria-label=tp("grid.filterLabel") class="flex flex-wrap gap-1">
                {[None, Some(ProductCompetitorKind::Direct), Some(ProductCompetitorKind::Substitute)]
                    .map(button).collect_view()}
            </div>
            <nav class="flex items-center gap-2" aria-label=tp("grid.filterLabel")>
                <span>{pager}</span>
                <button type="button" class=SMALL_BUTTON aria-label=tp("grid.prev") disabled=move || first.get()
                    on:click=move |_| page.set(view.with_untracked(|view| view.page.saturating_sub(1)))>
                    "‹"
                </button>
                <button type="button" class=SMALL_BUTTON aria-label=tp("grid.next") disabled=move || last.get()
                    on:click=move |_| page.set(view.with_untracked(|view| view.page + 1))>
                    "›"
                </button>
            </nav>
        </div>
    }
}

#[component]
fn Who(editor: Editor, data: Data, competitor: Memo<ProductCompetitor>) -> impl IntoView {
    let c = competitor;
    let id = c.with_untracked(|c| c.id);
    let number = Memo::new(move |previous: Option<&usize>| {
        data.with(|d| d.competitors.iter().position(|c| c.id == id))
            .map(|index| index + 1)
            .or(previous.copied())
            .unwrap_or_default()
    });
    let numbered =
        move |key: &'static str| move || tp_args(key, &[("n", &number.get().to_string())]);
    let name =
        Memo::new(move |_| c.with(|c| if c.name.is_empty() { &c.title } else { &c.name }.clone()));
    let site = Memo::new(move |_| c.with(|c| c.site_domain.clone()));
    let has_site = Memo::new(move |_| !site.with(String::is_empty));
    let copy = move |_| {
        let link = format!("https://{}", site.get_untracked());
        leptos::task::spawn_local(async move {
            write_clipboard(&link).await;
        });
    };
    let summary = move || {
        let summary = c.with(|c| c.summary.clone());
        tp_args(
            "grid.summary",
            &[
                ("up", &summary.up.to_string()),
                ("down", &summary.down.to_string()),
                ("missing", &summary.missing.to_string()),
            ],
        )
    };
    view! {
        <header class="flex flex-col gap-1">
            <span class="flex flex-col gap-1 text-xs text-ink-muted">
                {numbered("grid.competitorN")}
                <SavedInput label=Signal::derive(numbered("grid.nameLabel")) class=INPUT value=name
                    save=editor.save_name(id) />
            </span>
            {move || has_site.get().then(|| view! {
                <span class="flex items-center gap-2 text-xs">
                    <a class=LINK href=move || format!("https://{}", site.get()) target="_blank" rel="noopener noreferrer">
                        {move || site.get()}
                    </a>
                    <button type="button" aria-label=tp("grid.copyLink") title=tp("grid.copyLink") on:click=copy>"⧉"</button>
                </span>
            })}
            <small class=MUTED>{summary}</small>
        </header>
    }
}

#[component]
fn Verified(editor: Editor, competitor: Memo<ProductCompetitor>) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    view! {
        <div class="flex flex-col gap-2 text-xs">
            <span class="flex flex-col gap-1 text-ink-muted">
                {tp("grid.date")}
                <SavedInput label=tp("grid.date") class=INPUT value=field(competitor, "fixedDate")
                    save=editor.save_field(id, "fixedDate") />
            </span>
            <span class="flex flex-col gap-1 text-ink-muted">
                {tp("grid.evidence")}
                <SavedInput multiline=true label=tp("grid.evidence") class=TEXTAREA value=field(competitor, "evidence")
                    save=editor.save_field(id, "evidence") />
            </span>
            <SourceLink editor competitor />
        </div>
    }
}

/// «Открыть источник ↗»: the landing page or the domain, else the editor.
#[component]
fn SourceLink(editor: Editor, competitor: Memo<ProductCompetitor>) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    let url = Memo::new(move |_| {
        competitor.with(|c| {
            let landing = c.fields.get("landingUrl").map_or("", String::as_str);
            let domain = if c.domain.is_empty() {
                &c.site_domain
            } else {
                &c.domain
            };
            pv::source_url(landing, domain)
        })
    });
    let linked = Memo::new(move |_| !url.with(String::is_empty));
    move || {
        if linked.get() {
            view! {
                <a class=LINK href=move || url.get() target="_blank" rel="noopener noreferrer">{tp("grid.openSource")}</a>
            }
            .into_any()
        } else {
            view! {
                <button type="button" class=LINK on:click=move |_| editor.edit(id)>{tp("grid.openSource")}</button>
            }
            .into_any()
        }
    }
}

/// The value, or the text under `key` while it is empty.
fn or_text(value: Signal<String>, key: &'static str) -> impl Fn() -> String + Copy + Send + Sync {
    move || {
        Some(value.get())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| tp(key))
    }
}

/// «Что клиент видит в поиске».
#[component]
fn SearchCard(
    editor: Editor,
    title: Signal<String>,
    url: Signal<String>,
    description: Signal<String>,
    rating: Signal<String>,
    reviews: Signal<String>,
    details: Signal<String>,
    price: Signal<String>,
    image: Signal<String>,
) -> impl IntoView {
    let address = Signal::derive(move || url.with(|url| pv::search_url(url)));
    let or_zero = |value: Signal<String>| {
        Some(value.get())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "0".to_owned())
    };
    let line = move || {
        let (rating, reviews) = (or_zero(rating), or_zero(reviews));
        tp_args(
            "grid.ratingLine",
            &[("rating", &rating), ("reviews", &reviews)],
        )
    };
    let has_details = Memo::new(move |_| !details.with(String::is_empty));
    let has_price = Memo::new(move |_| !price.with(String::is_empty));
    view! {
        <div class="flex gap-3 rounded-lg border border-line p-2 text-xs">
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <strong class="text-sm text-brand">{or_text(title, "grid.searchTitle")}</strong>
                <span class="text-ink-muted">{or_text(address, "grid.searchAddress")}</span>
                <span>{or_text(description, "grid.searchDescription")}</span>
                <span class="text-ink-muted">{line}</span>
                {move || has_details.get().then(|| view! { <span class="text-ink-muted">{move || details.get()}</span> })}
                {move || has_price.get().then(|| view! { <strong>{move || price.get()}" ₽"</strong> })}
            </div>
            <ProductPhoto editor value=image alt=Signal::derive(or_text(title, "grid.photo")) size="h-16 w-16" />
        </div>
    }
}

#[component]
fn CompetitorLanding(editor: Editor, competitor: Memo<ProductCompetitor>) -> impl IntoView {
    let c = competitor;
    let id = c.with_untracked(|c| c.id);
    let address = move || {
        c.with(|c| match c.fields.get("landingUrl") {
            Some(url) if !url.is_empty() => url.clone(),
            _ if !c.site_domain.is_empty() => format!("https://{}", c.site_domain),
            _ => tp("grid.searchAddress"),
        })
    };
    let name = Signal::derive(move || c.with(|c| c.name.clone()));
    let photo: PhotoChange =
        Callback::new(move |(value, done)| editor.set_field(id, "image", value, done));
    view! {
        <Landing editor address=Signal::derive(address) name=Signal::derive(or_text(name, "form.namePlaceholder"))
            about=field(c, "product") ctas=Memo::new(move |_| c.with(|c| c.ctas.clone()))
            price=field(c, "price") image=field(c, "image") photo=Some(photo) website=None />
    }
}

#[component]
fn OwnLanding(editor: Editor, own: Memo<ProductComparisonOwn>) -> impl IntoView {
    let text =
        move |read: fn(&ProductComparisonOwn) -> String| Signal::derive(move || own.with(read));
    let url = text(|own| own.url.clone());
    view! {
        <Landing editor address=Signal::derive(or_text(url, "grid.searchAddress")) name=text(|own| own.name.clone())
            about=text(|own| own.about.clone()) ctas=Memo::new(move |_| own.with(|own| own.ctas.clone()))
            price=text(|own| own.price.clone()) image=text(|own| own.image.clone().unwrap_or_default())
            photo=None website=Some(text(|own| own.website.clone())) />
    }
}

/// «Что клиент видит после клика».
#[component]
fn Landing(
    editor: Editor,
    #[prop(into)] address: Signal<String>,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] about: Signal<String>,
    ctas: Memo<Vec<String>>,
    #[prop(into)] price: Signal<String>,
    #[prop(into)] image: Signal<String>,
    photo: Option<PhotoChange>,
    /// «Ссылка на сайт целиком» of our own site.
    website: Option<Signal<String>>,
) -> impl IntoView {
    let buttons = move || {
        let ctas = ctas.get();
        if ctas.is_empty() {
            return view! { <p>{tp("grid.notSet")}</p> }.into_any();
        }
        let button =
            |cta| view! { <span class="rounded bg-ink px-2 py-0.5 text-surface">{cta}</span> };
        view! { <div class="flex flex-wrap gap-1">{ctas.into_iter().map(button).collect_view()}</div> }
            .into_any()
    };
    let price = move || {
        let price = price.get();
        if price.is_empty() {
            tp("grid.priceNone")
        } else {
            format!("{price} ₽")
        }
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line text-xs">
            <div class="flex gap-2 border-b border-line px-2 py-1 text-ink-muted">
                <span aria-hidden="true">"● ● ●"</span>
                <span class="truncate">{move || address.get()}</span>
            </div>
            <div class="flex gap-3 px-2 pb-2">
                <ProductPhoto editor value=image alt=name size="h-20 w-20" change=photo />
                <div class="flex min-w-0 flex-col gap-1">
                    <small class="text-ink-muted">{tp("grid.landingName")}</small>
                    <h4 class="font-semibold">{move || name.get()}</h4>
                    <small class="text-ink-muted">{tp("grid.about")}</small>
                    <p>{or_text(about, "grid.notSet")}</p>
                    <small class="text-ink-muted">{tp("grid.cta")}</small>
                    {buttons}
                    <small class="text-ink-muted">{tp("grid.price")}</small>
                    <strong>{price}</strong>
                </div>
            </div>
            {website.map(|website| view! {
                <div class="border-t border-line px-2 py-1">
                    <small class="text-ink-muted">{tp("grid.website")}</small>{" "}
                    <span>{or_text(website, "grid.websiteNone")}</span>
                </div>
            })}
        </div>
    }
}
