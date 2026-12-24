//! «Запросы и релевантность».

use super::*;

const ROW: &str =
    "grid grid-cols-[minmax(10rem,2fr)_repeat(3,minmax(6rem,1fr))] items-center gap-2";

fn relevance_label(relevance: Option<Relevance>) -> String {
    let key = relevance.map_or("unrated", Relevance::as_str);
    t(&format!("analytics.comparison.relevance.{key}"))
}

#[component]
pub(super) fn Queries(editor: Editor, data: Data) -> impl IntoView {
    let saved = StoredValue::new(disclosure_preference::<bool>(Some("product-queries")));
    let open = Memo::new(move |_| saved.with_value(DisclosurePreference::get).unwrap_or(false));
    let expanded = StoredValue::new(disclosure_preference::<String>(Some(
        "product-expanded-query",
    )));
    let view = RwSignal::new(pv::QueriesView::default());
    let total = Memo::new(move |_| data.with(|d| d.phrases.len()));
    let keys = Memo::new(move |_| {
        data.with(|d| {
            let rows = view.with(|view| pv::query_rows(&d.phrases, view));
            rows.into_iter().map(|p| p.key.clone()).collect::<Vec<_>>()
        })
    });
    let shown = Memo::new(move |_| keys.with(Vec::len));
    let filtered = Memo::new(move |_| {
        view.with(|view| !js_trim(&view.search).is_empty() || view.rating != Rating::All)
    });
    let rating = move |rating: Rating| {
        let pressed = Memo::new(move |_| view.with(|view| view.rating == rating));
        let label = match rating {
            Rating::All => tp("queries.all"),
            Rating::Rated(relevance) => relevance_label(Some(relevance)),
            Rating::Unrated => relevance_label(None),
        };
        view! {
            <button type="button" aria-pressed=move || pressed.get().to_string()
                class=move || format!(
                    "rounded-full border px-3 py-1 {}",
                    if pressed.get() { "border-ink bg-ink text-surface" } else { "border-line" }
                )
                on:click=move |_| view.update(|view| view.rating = rating)>
                {label}{" "}{move || data.with(|d| d.phrases.iter().filter(|p| rating.matches(p)).count())}
            </button>
        }
    };
    let head = move |sort: QuerySort, label: &str| {
        let arrow = move || {
            view.with(|view| match (view.sort == sort, view.ascending) {
                (false, _) => "",
                (true, true) => " ↑",
                (true, false) => " ↓",
            })
        };
        view! {
            <button type="button" class="text-left" aria-pressed=move || view.with(|view| view.sort == sort).to_string()
                on:click=move |_| view.update(|view| view.sort_by(sort))>
                {tp(label)}{arrow}
            </button>
        }
    };
    let row = move |key: String| {
        let id = key.clone();
        let phrase = item(move || data.with(|d| d.phrases.iter().find(|p| p.key == id).cloned()));
        let id = key.clone();
        let opened = Memo::new(move |_| {
            let saved = expanded.with_value(DisclosurePreference::get);
            saved.is_some_and(|saved| saved == id)
        });
        let id = key.clone();
        let toggle = move |_| {
            let next = if opened.get_untracked() {
                String::new()
            } else {
                id.clone()
            };
            expanded.with_value(|expanded| expanded.set(next));
        };
        let found = move || {
            let text = tp_count("queries.foundCount", phrase.with(|p| p.counts.total));
            let (before, inside) = marked(&text, "strong");
            view! { {before}<strong>{inside}</strong> }
        };
        view! {
            <div class="rounded-md border border-line">
                <button type="button" class=format!("{ROW} w-full px-2 py-1.5 text-left")
                    aria-expanded=move || opened.get().to_string() on:click=toggle>
                    <span>{move || phrase.with(|p| p.phrase.clone())}</span>
                    <span>{move || relevance_label(phrase.with(|p| p.relevance))}</span>
                    <span>{found}</span>
                    <span>{move || phrase.with(|p| p.frequency).map_or_else(|| "—".to_owned(), local_number)}</span>
                </button>
                {move || opened.get().then(|| view! { <Found editor data phrase /> })}
            </div>
        }
    };
    let list = move || {
        view! {
            <div class="flex flex-col gap-2 border-t border-line p-3 text-xs">
                <div class="flex flex-wrap items-center gap-2">
                    <input type="search" class="rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                        placeholder=tp("queries.search") aria-label=tp("queries.search")
                        prop:value=move || view.with(|view| view.search.clone())
                        on:input=move |event| view.update(|view| view.search = event_target_value(&event)) />
                    <div role="group" aria-label=tp("queries.relevance") class="flex flex-wrap gap-1">
                        {Rating::ALL.map(rating).collect_view()}
                    </div>
                </div>
                <div class=format!("{ROW} font-medium text-ink-muted")>
                    {head(QuerySort::Phrase, "queries.phrase")}
                    {head(QuerySort::Relevance, "queries.relevance")}
                    {head(QuerySort::Found, "queries.found")}
                    {head(QuerySort::Frequency, "queries.frequency")}
                </div>
                <For each=move || keys.get() key=|key| key.clone() let:key>{row(key)}</For>
                {move || (shown.get() == 0).then(|| view! { <p class="text-ink-muted">{tp("queries.empty")}</p> })}
                <div class="flex items-center gap-3 text-ink-muted">
                    <span>
                        {move || tp_args(
                            "queries.shown",
                            &[("shown", &shown.get().to_string()), ("total", &total.get().to_string())],
                        )}
                    </span>
                    {move || filtered.get().then(|| view! {
                        <button type="button" class=LINK on:click=move |_| view.update(|view| {
                            view.search.clear();
                            view.rating = Rating::All;
                        })>
                            {tp("queries.reset")}
                        </button>
                    })}
                </div>
            </div>
        }
    };
    view! {
        <div class="rounded-lg border border-line">
            <button type="button" class="w-full px-3 py-2 text-left font-medium"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| saved.with_value(|saved| saved.set(!open.get_untracked()))>
                {move || tp_count("queries.title", total.get() as f64)}
            </button>
            {move || open.get().then(list)}
        </div>
    }
}

/// The competitors found by one phrase.
#[component]
fn Found(editor: Editor, data: Data, phrase: Memo<ProductComparisonPhrase>) -> impl IntoView {
    let found = Memo::new(move |_| {
        let key = phrase.with(|p| p.key.clone());
        data.with(|d| {
            let found = d.competitors.iter().filter(|c| c.found.contains(&key));
            found.map(|c| (c.title.clone(), c.kind)).collect::<Vec<_>>()
        })
    });
    let none = Memo::new(move |_| phrase.with(|p| p.counts.total == 0));
    view! {
        <div class="flex flex-wrap items-center gap-2 border-t border-line px-2 py-2">
            {move || found.get().into_iter().map(|(title, kind)| view! {
                <span>
                    {title}{" "}
                    <small class="text-ink-muted">"· "{tp(&format!("typeOne.{}", kind.as_str()))}</small>
                </span>
            }).collect_view()}
            {move || none.get().then(|| view! { <small class="text-ink-muted">{tp("queries.none")}</small> })}
            <button type="button" class=SMALL_BUTTON
                on:click=move |_| editor.chosen.set(Some(phrase.with_untracked(|p| p.key.clone())))>
                {tp("queries.goTo")}
            </button>
        </div>
    }
}
