//! «Фундамент ключевых слов (Финальный)»: the phrases of the open tab.

use guru_contracts::ProductDemandTotal;

use super::source::SourceCell;
use super::*;

#[component]
pub(super) fn PhraseTable(
    screen: Screen,
    data: Data,
    additional: Additional,
    visible: Memo<Vec<ProductDemandPhrase>>,
    totals: Memo<Vec<ProductDemandTotal>>,
) -> impl IntoView {
    let by_key = Memo::new(move |_| {
        visible.with(|visible| {
            let rows = visible.iter().map(|p| (p.key.clone(), p.clone()));
            rows.collect::<HashMap<_, _>>()
        })
    });
    let order = Memo::new(move |_| {
        visible.with(|visible| visible.iter().map(|p| p.key.clone()).collect::<Vec<_>>())
    });
    let rows = KeyedRows::new(order);
    let blocked = Memo::new(move |_| {
        data.with(|d| d.page_blocked)
            .map(|reason| td(&format!("pageBlocked.{}", reason.as_str())))
    });
    let is_empty = Memo::new(move |_| order.with(Vec::is_empty));
    let empty = move || {
        td(if screen.search.with(|search| !search.is_empty()) {
            "emptySearch"
        } else {
            screen.filter.with(|filter| match filter.as_str() {
                "outside" => "emptyOutside",
                "all" => "empty",
                _ => "emptyJtbd",
            })
        })
    };
    view! {
        <section id="gate1-product-jtbd" class="overflow-x-auto">
            <div class="flex min-w-[72rem] flex-col gap-2">
                <div class=format!("{GRID} {MUTED}")>
                    <span>{td("keyword")}</span>
                    {METRICS.into_iter().enumerate().map(|(index, metric)| view! {
                        <SortButton screen field=SortField::Metric(index) label=metric_label(metric) />
                    }).collect_view()}
                    <CopyHead />
                    <SortButton screen field=SortField::Relevance label=td("relevance") />
                    <span>{td("source.title")}</span>
                    <span></span>
                </div>
                <For each=move || rows.mounted() key=|key| key.clone() let:key>
                    <PhraseRow screen additional by_key rows blocked key />
                </For>
                {move || is_empty.get().then(|| view! { <p class="text-ink-muted">{empty}</p> })}
                <Totals totals />
            </div>
        </section>
    }
}

#[component]
fn SortButton(screen: Screen, field: SortField, label: String) -> impl IntoView {
    let sort = screen.sort;
    let own = Memo::new(move |_| Some(sort.get()).filter(|sort| sort.field == field));
    let name = label.clone();
    let title = Memo::new(move |_| {
        let descending = own.get().is_some_and(|sort| !sort.ascending);
        let next = td(if descending { "sortAsc" } else { "sortDesc" });
        td_args("sortBy", &[("label", &name), ("next", &next)])
    });
    let arrow = move || match own.get() {
        None => "↕",
        Some(Sort {
            ascending: true, ..
        }) => "↑",
        Some(_) => "↓",
    };
    view! {
        <button type="button" class="text-left" aria-pressed=move || own.get().is_some().to_string()
            aria-label=move || title.get() title=move || title.get()
            on:click=move |_| sort.update(|sort| *sort = sort.next(field))>
            {label}{" "}<span aria-hidden="true">{arrow}</span>
        </button>
    }
}

#[component]
fn PhraseRow(
    screen: Screen,
    additional: Additional,
    by_key: Memo<HashMap<String, ProductDemandPhrase>>,
    rows: KeyedRows,
    blocked: Memo<Option<String>>,
    key: String,
) -> impl IntoView {
    let Screen { editor, undo, .. } = screen;
    let node = rows.row(key.clone());
    let id = key.clone();
    let row = item(move || by_key.with(|rows| rows.get(&id).cloned()));
    let key = StoredValue::new(key);
    let phrase = Memo::new(move |_| row.with(|p| p.phrase.clone()));
    let stored = Memo::new(move |_| row.with(|p| p.stored));
    let not_relevant = Memo::new(move |_| row.with(|p| p.not_relevant));
    let frequency = Memo::new(move |_| row.with(|p| p.frequency.clone()));
    let struck = move || {
        if not_relevant.get() {
            "text-ink-muted line-through"
        } else {
            ""
        }
    };
    let rename = move |event| {
        on_leave(&event, move |next| {
            let next = js_trim(&next);
            if !next.is_empty() && phrase.with_untracked(|phrase| next != phrase) {
                editor.rename(key.get_value(), next.to_owned());
            }
        });
    };
    let name = move || {
        if stored.get() {
            view! {
                // A saved name replaces the input.
                <For each=move || [phrase.get()] key=|phrase| phrase.clone() let:initial>
                    <input aria-label=td("keyword") value=initial on:blur=rename
                        class=move || format!("rounded-lg border border-line bg-surface px-2 py-1 {}", struck()) />
                </For>
            }
            .into_any()
        } else {
            view! {
                <span class=move || format!("rounded-lg border border-line bg-canvas px-2 py-1 {}", struck())>
                    {move || phrase.get()}
                </span>
            }
            .into_any()
        }
    };
    let assign = move |bucket: String| {
        let moved = row.with_untracked(|p| Undo {
            phrase: p.phrase.clone(),
            key: p.key.clone(),
            previous: p.bucket.clone(),
        });
        editor.assign(key.get_value(), bucket, move |saved| {
            if saved {
                undo.try_set(Some(moved));
            }
        });
    };
    view! {
        <div node_ref=node class=GRID data-phrase=key.get_value()
            data-not-relevant=move || not_relevant.get().then_some("true")>
            <div class="min-w-0 space-y-1">
                {name}
                <FrequencyReadout frequency
                    intent=Signal::derive(move || row.with(|p| p.intent))
                    relevance=Signal::derive(move || row.with(|p| p.relevance)) />
                <WordstatEditor phrase_key=key.get_value() frequency
                    save=Callback::new(move |save| editor.save_wordstat(key.get_value(), save)) />
            </div>
            <MetricInputs values=Signal::derive(move || row.with(|p| p.values.clone()))
                anomaly=Memo::new(move |_| row.with(|p| p.anomaly))
                save=Callback::new(move |save| editor.save_metric(key.get_value(), save)) />
            <CopyButton phrase />
            <RelevanceSelect phrase rating=Signal::derive(move || row.with(|p| (p.relevance, p.not_relevant)))
                save=Callback::new(move |save| editor.save_relevance(key.get_value(), save)) />
            <SourceCell row additional blocked assign=Callback::new(assign)
                set_on_page=Callback::new(move |on| editor.set_on_page(key.get_value(), on)) />
            <button type="button" class="rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink"
                aria-label=move || td_args("removeOf", &[("phrase", &phrase.get())]) title=td("remove")
                on:click=move |_| editor.to_candidates(key.get_value())>
                "×"
            </button>
        </div>
    }
}
