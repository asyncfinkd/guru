//! «Компании · N» and «Запросы и релевантность · N».

use super::*;

#[component]
pub(super) fn CompaniesOverview(data: Data, go_to: Callback<String>) -> impl IntoView {
    let view = RwSignal::new(CompaniesView::default());
    let expanded = StoredValue::new(disclosure_preference::<String>(Some(
        "company-expanded-competitor",
    )));
    let is_expanded = move |id: &str| {
        expanded
            .with_value(|e| e.get())
            .is_some_and(|open| open == id)
    };
    let result = Memo::new(move |_| {
        data.with(|d| view.with(|view| cv::companies(&d.phrases, &d.competitors, type_label, view)))
    });
    let filtered = Memo::new(move |_| {
        view.with(|view| !js_trim(&view.search).is_empty() || !view.kind.is_empty())
    });
    let total = Memo::new(move |_| data.with(|d| d.phrases.len()));
    let empty = Memo::new(move |_| result.with(|r| r.rows.is_empty()));
    let unmatched = Memo::new(move |_| result.with(|r| r.unmatched.clone()));
    let has_unmatched = Memo::new(move |_| unmatched.with(|list| !list.is_empty()));
    let items = Signal::derive(move || {
        result.with(|r| {
            view.with(|view| {
                std::iter::once(Segment {
                    key: String::new(),
                    label: tc_count("companies.all", r.total),
                    pressed: view.kind.is_empty(),
                })
                .chain(r.types.iter().map(|(label, count)| Segment {
                    key: label.clone(),
                    label: format!("{label} {count}"),
                    pressed: view.kind == *label,
                }))
                .collect()
            })
        })
    });
    let head = move |label: &'static str, sort: CompaniesSort| {
        view! {
            <button type="button" class="text-left" on:click=move |_| view.update(|v| *v = v.clone().sorted(sort))>
                {tc(label)}
                {move || view.with(|view| arrow(view.sort == sort, view.ascending))}
            </button>
        }
    };
    let row = move |id: Uuid| {
        let row = item(move || {
            result.with(|r| {
                let index = r.rows.iter().position(|row| row.id == id)?;
                Some((index, r.rows[index].clone()))
            })
        });
        let key = StoredValue::new(id.to_string());
        let open = Memo::new(move |_| key.with_value(|key| is_expanded(key)));
        let top = Memo::new(move |_| {
            view.with(|view| view.sort == CompaniesSort::Found && !view.ascending)
                && row.with(|(index, _)| *index < 5)
        });
        let toggle = move |_| {
            let next = if open.get_untracked() {
                String::new()
            } else {
                key.get_value()
            };
            expanded.with_value(|e| e.set(next));
        };
        let domain = move || {
            let domain = row.with(|(_, row)| row.domain.clone());
            if domain.is_empty() {
                tc("companies.noDomain")
            } else {
                domain
            }
        };
        let queries = move || {
            let queries = row.with(|(_, row)| row.queries.clone());
            if queries.is_empty() {
                view! { <small class=MUTED>{tc("companies.noQueries")}</small> }.into_any()
            } else {
                chips(queries, go_to).into_any()
            }
        };
        view! {
            <div class="border-t border-line pt-2">
                <button type="button" aria-expanded=move || open.get().to_string()
                    class="grid w-full grid-cols-[2fr_1fr_1fr] gap-2 text-left" on:click=toggle>
                    <span class="flex flex-col">
                        <strong class="font-medium">{move || row.with(|(_, row)| row.title.clone())}</strong>
                        <small class=MUTED>{domain}</small>
                    </span>
                    <span class="text-xs">{move || row.with(|(_, row)| row.type_label.clone())}</span>
                    <span class="text-xs">
                        <strong>{move || row.with(|(_, row)| row.queries.len())}</strong>
                        {" "}
                        <small class="text-ink-muted">
                            {move || tc_args("companies.of", &[("total", &total.get().to_string())])}
                        </small>
                        {move || top.get().then(|| view! {
                            <small class="ml-1 rounded bg-canvas px-1">{tc("companies.top")}</small>
                        })}
                    </span>
                </button>
                {move || open.get().then(|| view! { <div class="mt-2 flex flex-wrap gap-1">{queries}</div> })}
            </div>
        }
    };
    view! {
        <PhraseDisclosure title=tc("companies.title") count=Signal::derive(move || data.with(|d| d.competitors.len()))>
            <p class=MUTED>{tc("companies.hint")}</p>
            <div class="flex flex-wrap items-center gap-2">
                <input type="search" class=format!("{INPUT} h-9 w-64")
                    placeholder=tc("companies.search") aria-label=tc("companies.search")
                    prop:value=move || view.with(|view| view.search.clone())
                    on:input=move |event| view.update(|view| view.search = event_target_value(&event)) />
                <Segmented items pick=Callback::new(move |kind| view.update(|view| view.kind = kind)) />
            </div>
            {move || filtered.get().then(|| view! {
                <div class="flex items-center gap-2 text-xs">
                    <strong>{tc("companies.active")}</strong>
                    <button type="button" class=LINK on:click=move |_| view.update(|view| {
                        view.search.clear();
                        view.kind.clear();
                    })>
                        {tc("companies.reset")}
                    </button>
                </div>
            })}
            <div class="grid grid-cols-[2fr_1fr_1fr] gap-2 text-xs text-ink-muted">
                {head("companies.competitor", CompaniesSort::Name)}
                <span>{tc("companies.type")}</span>
                {head("companies.found", CompaniesSort::Found)}
            </div>
            <For each=move || result.with(|r| r.rows.iter().map(|row| row.id).collect::<Vec<_>>())
                key=|id| *id let:id>
                {row(id)}
            </For>
            {move || empty.get().then(|| view! { <p class=MUTED>{tc("companies.empty")}</p> })}
        </PhraseDisclosure>
        {move || has_unmatched.get().then(|| view! {
            <Disclosure preference="company-comparison:CompaniesDisclosure" class_name=BOX>
                <summary class="cursor-pointer px-3 py-2 font-medium">
                    {move || tc_count("companies.unmatched", unmatched.with(Vec::len))}
                </summary>
                <div class="flex flex-wrap gap-1 border-t border-line px-3 py-3">
                    {move || chips(unmatched.get(), go_to)}
                </div>
            </Disclosure>
        })}
    }
}

// ---- «Запросы и релевантность · N» ----

#[component]
pub(super) fn QueriesOverview(data: Data, go_to: Callback<String>, unrated: bool) -> impl IntoView {
    let view = RwSignal::new(QueriesView {
        relevance: if unrated { UNRATED } else { "" },
        ..Default::default()
    });
    let expanded = StoredValue::new(disclosure_preference::<String>(Some(
        "company-expanded-query",
    )));
    let result = Memo::new(move |_| {
        data.with(|d| view.with(|view| cv::queries(&d.phrases, &d.competitors, view)))
    });
    let relevance = |key: &str| tc(&format!("relevance.{key}"));
    let active = Memo::new(move |_| view.with(QueriesView::active));
    let empty = Memo::new(move |_| result.with(|r| r.shown == 0));
    let items = Signal::derive(move || {
        result.with(|r| {
            let chosen = view.with(|view| view.relevance);
            let mut counts = r.counts.clone();
            // The filter stays visible after the last phrase has been rated.
            if chosen == UNRATED && counts.iter().all(|(key, _)| *key != UNRATED) {
                counts.push((UNRATED, 0));
            }
            std::iter::once(Segment {
                key: String::new(),
                label: tc_count("companies.all", r.total),
                pressed: chosen.is_empty(),
            })
            .chain(counts.into_iter().map(|(key, count)| Segment {
                key: key.to_owned(),
                label: format!("{} {count}", relevance(key)),
                pressed: chosen == key,
            }))
            .collect()
        })
    });
    let pick = move |key: String| {
        let key = ["high", "medium", "low", UNRATED]
            .into_iter()
            .find(|known| *known == key)
            .unwrap_or_default();
        view.update(|view| view.relevance = key);
    };
    let outcome = ["queries.withClose", "queries.otherOnly", "queries.noData"]
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            view! {
                <div class="flex flex-col">
                    <strong class="text-lg">{move || result.with(|r| r.outcome[i])}</strong>
                    <small class=MUTED>{tc(label)}</small>
                </div>
            }
        })
        .collect_view();
    let head = std::iter::once(None)
        .chain(KINDS.map(Some))
        .map(|column| {
            let on =
                move || view.with(|v| column.is_some() && column == v.sort.or(Some(Kind::Close)));
            let label = format!("queries.{}", column.map_or("query", Kind::as_str));
            view! {
                <button type="button" aria-pressed=move || on().to_string() class="text-left"
                    on:click=move |_| view.update(|v| *v = v.clone().sorted(column))>
                    {tc(&label)}
                    {move || arrow(on(), view.with(|v| v.ascending))}
                </button>
            }
        })
        .collect_view();
    let phrase_row = move |key: String| {
        let id = key.clone();
        let phrase = item(move || data.with(|d| d.phrases.iter().find(|p| p.key == id).cloned()));
        let key = StoredValue::new(key);
        let open = Memo::new(move |_| {
            let open = expanded.with_value(|e| e.get()).unwrap_or_default();
            key.with_value(|key| *key == open)
        });
        let toggle = move |_| {
            let next = if open.get_untracked() {
                String::new()
            } else {
                key.get_value()
            };
            expanded.with_value(|e| e.set(next));
        };
        let found = Memo::new(move |_| {
            data.with(|d| {
                d.competitors
                    .iter()
                    .filter(|c| key.with_value(|key| c.found.contains(key)))
                    .map(|c| (c.title.clone(), c.kind))
                    .collect::<Vec<_>>()
            })
        });
        let companies = move || {
            let found = found.get();
            if found.is_empty() {
                return view! { <small class="text-ink-muted">{tc("queries.noCompanies")}</small> }
                    .into_any();
            }
            found
                .into_iter()
                .map(|(title, kind)| {
                    let kind = tc(&format!("types.{}", kind.map_or("unknown", Kind::as_str)));
                    view! { <span>{title}{" "}<small class="text-ink-muted">"·"{" "}{kind}</small></span> }
                })
                .collect_view()
                .into_any()
        };
        view! {
            <div class="border-t border-line pt-1">
                <button type="button" aria-expanded=move || open.get().to_string()
                    class="grid w-full grid-cols-[3fr_1fr_1fr_1fr] gap-2 py-1 text-left" on:click=toggle>
                    <span>{move || phrase.with(|p| p.value.clone())}</span>
                    <span class="font-medium">{move || phrase.with(|p| cv::cell(p, Kind::Close))}</span>
                    <span>{move || phrase.with(|p| cv::cell(p, Kind::Far))}</span>
                    <span>{move || phrase.with(|p| cv::cell(p, Kind::Neighbor))}</span>
                </button>
                {move || open.get().then(|| view! {
                    <div class="flex flex-wrap items-center gap-2 pb-2 text-xs">
                        {companies}
                        <button type="button" class=LINK on:click=move |_| go_to.run(key.get_value())>
                            {tc("queries.goTo")}
                        </button>
                    </div>
                })}
            </div>
        }
    };
    let group = move |key: &'static str| {
        let rows = Memo::new(move |_| {
            result.with(|r| {
                let group = r.groups.iter().find(|(group, _)| *group == key);
                group.map(|(_, rows)| rows.clone()).unwrap_or_default()
            })
        });
        view! {
            <section class="flex flex-col gap-1">
                <h4 class="text-xs font-medium">
                    {relevance(key)}{" "}<span class="text-ink-muted">"· "{move || rows.with(Vec::len)}</span>
                </h4>
                <For each=move || rows.get() key=|key| key.clone() let:key>{phrase_row(key)}</For>
            </section>
        }
    };
    let shown = move || {
        result.with(|r| {
            let (shown, total) = (r.shown.to_string(), r.total.to_string());
            tc_args("queries.shown", &[("shown", &shown), ("total", &total)])
        })
    };
    view! {
        <PhraseDisclosure id=RELEVANCE_ANCHOR title=tc("queries.title")
            count=Signal::derive(move || data.with(|d| d.phrases.len()))>
            <div class="rounded-lg bg-canvas p-3">
                <strong>{tc("queries.total")}</strong>
                <div class="mt-2 grid grid-cols-3 gap-2">{outcome}</div>
                <p class="mt-2 text-xs text-ink-muted">{tc("queries.hint")}</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <input type="search" class=format!("{INPUT} h-9 w-64")
                    placeholder=tc("queries.search") aria-label=tc("queries.search")
                    prop:value=move || view.with(|view| view.search.clone())
                    on:input=move |event| view.update(|view| view.search = event_target_value(&event)) />
                <Segmented items pick=Callback::new(pick) />
            </div>
            <div class="grid grid-cols-[3fr_1fr_1fr_1fr] gap-2 text-xs text-ink-muted">{head}</div>
            <For each=move || result.with(|r| r.groups.iter().map(|(key, _)| *key).collect::<Vec<_>>())
                key=|key| *key let:key>
                {group(key)}
            </For>
            {move || empty.get().then(|| view! { <p class=MUTED>{tc("companies.empty")}</p> })}
            <div class="flex items-center gap-3 text-xs text-ink-muted">
                <span>{shown}</span>
                {move || active.get().then(|| view! {
                    <span>{tc("companies.active")}</span>
                    <button type="button" class=LINK on:click=move |_| view.set(QueriesView::default())>
                        {tc("companies.reset")}
                    </button>
                })}
            </div>
        </PhraseDisclosure>
    }
}
