//! «Сравнение · Компания»: the own column and those of the competitors.

use super::*;

#[component]
pub(super) fn Columns(editor: Editor, data: Data) -> impl IntoView {
    let filter = RwSignal::new(None::<Kind>);
    let page = RwSignal::new(0_usize);
    let view =
        Memo::new(move |_| data.with(|d| cv::columns(&d.competitors, filter.get(), page.get())));
    let paged = Memo::new(move |_| view.with(|view| view.count > 3));
    let items = Signal::derive(move || {
        let total = data.with(|d| d.competitors.len());
        view.with(|view| {
            std::iter::once(Segment {
                key: String::new(),
                label: tc_count("columns.all", total),
                pressed: view.filter.is_none(),
            })
            .chain(view.counts.iter().map(|(kind, count)| Segment {
                key: kind.as_str().to_owned(),
                label: tc_count(&format!("columns.{}", kind.as_str()), count),
                pressed: view.filter == Some(*kind),
            }))
            .collect()
        })
    });
    let pick = move |key: String| {
        filter.set(KINDS.into_iter().find(|kind| kind.as_str() == key));
        page.set(0);
    };
    let pager = move || {
        paged.get().then(|| {
            let node = NodeRef::<html::Select>::new();
            use_controlled_select(
                node,
                Signal::derive(move || view.with(|view| view.page.to_string())).into(),
            );
            let count = Memo::new(move |_| view.with(|view| view.count));
            let text = move || {
                view.with(|view| {
                    tc_args(
                        "columns.page",
                        &[
                            ("start", &(view.start + 1).to_string()),
                            ("end", &view.end.to_string()),
                            ("count", &view.count.to_string()),
                        ],
                    )
                })
            };
            view! {
                <nav class="flex items-center gap-2 text-xs" aria-label=tc("columns.pick")>
                    <span>{text}</span>
                    <Button variant=ButtonVariant::Ghost class_name="h-8 px-2" attr:aria-label=tc("columns.prev")
                        attr:disabled=move || view.with(|view| view.page == 0)
                        on:click=move |_| page.set(view.with_untracked(|view| view.page.saturating_sub(1)))>
                        "‹"
                    </Button>
                    <select node_ref=node class="h-8 rounded-lg border border-line bg-surface px-2"
                        aria-label=tc("columns.pick")
                        on:change=move |event| page.set(event_target_value(&event).parse().unwrap_or_default())>
                        {move || cv::page_options(count.get()).into_iter().enumerate()
                            .map(|(i, label)| view! { <option value=i.to_string()>{label}</option> }).collect_view()}
                    </select>
                    <Button variant=ButtonVariant::Ghost class_name="h-8 px-2" attr:aria-label=tc("columns.next")
                        attr:disabled=move || view.with(|view| view.page == view.last_page)
                        on:click=move |_| page.set(view.with_untracked(|view| view.page + 1))>
                        "›"
                    </Button>
                </nav>
            }
        })
    };
    let grid = move || {
        let columns = view.with(|view| view.rows.len() + 1);
        format!("grid-template-columns: repeat({columns}, minmax(16rem, 1fr))")
    };
    view! {
        <section class="flex flex-col gap-3" aria-labelledby="analytics-company-comparison-columns">
            <h3 id="analytics-company-comparison-columns" class="sr-only">{tc("summaryCompetitors")}</h3>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <Segmented items pick=Callback::new(pick) />
                {pager}
            </div>
            <div class="overflow-x-auto">
                <div class="grid min-w-[56rem] gap-3" style=grid>
                    <OwnColumn editor data />
                    <For each=move || view.with(|view| view.rows.clone()) key=|id| *id let:id>
                        <CompetitorColumn editor competitor=competitor(data, id) />
                    </For>
                </div>
            </div>
        </section>
    }
}

#[component]
pub(super) fn OwnColumn(editor: Editor, data: Data) -> impl IntoView {
    let own = Memo::new(move |_| data.with(|d| d.own.clone()));
    let landing = Memo::new(move |_| own.with(|own| own.landing.clone()));
    let no_region = Memo::new(move |_| own.with(|own| own.geography.is_empty()));
    let region = move || {
        if no_region.get() {
            tc("columns.regionMissing")
        } else {
            tc_args(
                "columns.region",
                &[("value", &own.with(|own| own.geography.clone()))],
            )
        }
    };
    let counts = move || {
        data.with(|d| {
            let count = |keep: fn(&ComparisonPhrase) -> bool| {
                d.phrases.iter().filter(|p| keep(p)).count().to_string()
            };
            tc_args(
                "columns.yandexCounts",
                &[
                    ("total", &d.phrases.len().to_string()),
                    ("rated", &count(|p| p.relevance.is_some())),
                    ("selected", &count(|p| p.selected)),
                ],
            )
        })
    };
    let order = Memo::new(move |_| {
        data.with(|d| {
            cv::yandex_order(&d.phrases)
                .into_iter()
                .map(|p| p.key.clone())
                .collect::<Vec<_>>()
        })
    });
    let empty = Memo::new(move |_| order.with(Vec::is_empty));
    // A new relevance moves the row whose select has the focus.
    let rows = KeyedRows::new(order);
    let row = move |key: String| {
        let id = key.clone();
        let phrase = item(move || data.with(|d| d.phrases.iter().find(|p| p.key == id).cloned()));
        let selected = Memo::new(move |_| phrase.with(|p| p.selected));
        let node = rows.row(key.clone());
        view! {
            <div node_ref=node class="flex flex-col gap-1 border-t border-line pt-2 first:border-t-0 first:pt-0">
                <button type="button" aria-pressed=move || selected.get().to_string()
                    title=move || tc(if selected.get() { "columns.pickHide" } else { "columns.pickShow" })
                    class=move || format!(
                        "self-start rounded px-1 text-left font-mono text-xs {}",
                        if selected.get() { "bg-ink text-surface" } else { "bg-canvas" }
                    )
                    on:click=move |_| editor.set_phrase(key.clone(), None, Some(!selected.get_untracked()))>
                    {move || phrase.with(|p| p.value.clone())}
                </button>
                <small class=MUTED>{move || frequency(phrase.with(|p| p.frequency))}</small>
                <div class="flex flex-wrap items-center gap-2">
                    <CopyButton text=Signal::derive(move || phrase.with(|p| p.value.clone())) small=true />
                    <PhraseRelevance editor phrase />
                </div>
            </div>
        }
    };
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-3">
            <header class="flex flex-col">
                <span class="text-xs font-medium tracking-wide text-ink-muted uppercase">{tc("columns.own")}</span>
                <strong>{move || own.with(|own| own.name.clone())}</strong>
                <small class=MUTED>{tc("columns.ownSource")}</small>
            </header>
            <div class="flex flex-col gap-1">
                <h4 class="text-xs font-medium">{tc("columns.serp")}</h4>
                <small class=MUTED>{tc("columns.ownSerpNote")}</small>
                <div class="rounded-lg bg-canvas p-2 text-xs">
                    <p class="text-ink-faint">{tc("columns.serpTitle")}</p>
                    <p class=move || if landing.with(String::is_empty) { "text-ink-faint" } else { "text-ink" }>
                        {move || Some(landing.get()).filter(|url| !url.is_empty()).unwrap_or_else(|| tc("columns.serpUrl"))}
                    </p>
                    <p class="text-ink-faint">{tc("columns.serpDescription")}</p>
                </div>
            </div>
            <small class="text-xs">
                {region}{" "}
                {move || no_region.get().then(|| view! {
                    <button type="button" class=LINK on:click=move |_| jump("basic-info")>{tc("guide.openFoundation")}</button>
                })}
            </small>
            <Disclosure preference="company-comparison:Columns" class_name=BOX>
                <summary class="flex cursor-pointer flex-col px-2 py-1.5 text-xs">
                    <strong>{tc("columns.yandex")}</strong>
                    <span class="text-ink-muted">{counts}</span>
                </summary>
                <div class="flex flex-col gap-2 border-t border-line p-2">
                    {move || empty.get().then(|| view! { <small class=MUTED>{tc("guide.noPhrases")}</small> })}
                    <For each=move || rows.mounted() key=|key| key.clone() let:key>{row(key)}</For>
                </div>
            </Disclosure>
            <div class="flex flex-col gap-1">
                <span class="text-xs font-medium">{tc("columns.positioning")}</span>
                <p class="text-xs whitespace-pre-line">{move || own.with(|own| own.positioning.clone())}</p>
            </div>
        </section>
    }
}

type ReadField = fn(&ComparisonCompetitor) -> String;

const FIELDS: [(Field, ReadField); 5] = [
    (Field::Positioning, |c| c.positioning.clone()),
    (Field::Strengths, |c| c.strengths.clone()),
    (Field::Weaknesses, |c| c.weaknesses.clone()),
    (Field::Takeaway, |c| c.takeaway.clone()),
    (Field::Differentiate, |c| c.differentiate.clone()),
];

#[component]
pub(super) fn CompetitorColumn(
    editor: Editor,
    competitor: Memo<ComparisonCompetitor>,
) -> impl IntoView {
    let c = competitor;
    let id = c.with_untracked(|c| c.id);
    let copied = RwSignal::new(None::<&'static str>);
    let site = Memo::new(move |_| c.with(|c| c.site_domain.clone()));
    let has_site = Memo::new(move |_| !site.with(String::is_empty));
    let direct = Memo::new(move |_| c.with(|c| matches!(c.kind, Some(Kind::Close | Kind::Far))));
    let save = move |field| Callback::new(move |value| editor.set_field(id, field, value, |_| ()));
    let copy = move |_| {
        let link = format!("https://{}/", site.get_untracked());
        leptos::task::spawn_local(async move {
            let done = write_clipboard(&link).await;
            copied.try_set(Some(if done {
                "columns.copied"
            } else {
                "columns.copyFailed"
            }));
        });
    };
    let kind = move || {
        let label = type_label(c.with(|c| c.kind));
        let text = tc_args("columns.type", &[("type", &label)]);
        let (before, inside) = marked(&text, "b");
        view! { {before}<b>{inside}</b> }
    };
    let field = move |(field, read): (Field, ReadField)| {
        let label = tc(&format!("columns.{}", field.as_str()));
        view! {
            <label class="flex flex-col gap-1 text-xs font-medium">
                {label.clone()}
                <SavedInput value=Memo::new(move |_| c.with(read)) label placeholder=tc("columns.answer")
                    multiline=true save=save(field) />
            </label>
        }
    };
    let (always, compared) = FIELDS.split_at(3);
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-3">
            <header class="flex flex-col gap-1">
                <div class="flex items-center justify-between gap-2">
                    <strong>{move || c.with(|c| c.title.clone())}</strong>
                    <Button variant=ButtonVariant::Ghost class_name="h-8 px-2 text-xs"
                        on:click=move |_| editor.remove(&c.get_untracked())>
                        {tc("matches.remove")}
                    </Button>
                </div>
                {move || has_site.get().then(|| view! {
                    <div class="flex items-center gap-2 text-xs">
                        <a class=LINK href=move || format!("https://{}", site.get()) target="_blank" rel="noopener noreferrer">
                            {move || site.get()}
                        </a>
                        <button type="button" class="text-ink-muted hover:text-ink"
                            aria-label=tc("columns.copyLink") title=tc("columns.copyLink") on:click=copy>
                            "⧉"
                        </button>
                        <span role="status" aria-live="polite">{move || copied.get().map(tc)}</span>
                    </div>
                })}
                <small class="text-xs">{kind}</small>
            </header>
            <div class="flex flex-col gap-1">
                <h4 class="text-xs font-medium">{tc("columns.serp")}</h4>
                <small class=MUTED>{tc("columns.serpNote")}</small>
                <SavedInput value=Memo::new(move |_| c.with(|c| c.serp_title.clone())) label=tc("columns.serpTitle")
                    placeholder=tc("columns.serpTitle") save=save(Field::SerpTitle) />
                <SavedInput value=Memo::new(move |_| c.with(|c| c.serp_description.clone())) label=tc("columns.serpDescription")
                    placeholder=tc("columns.serpDescription") multiline=true save=save(Field::SerpDescription) />
            </div>
            {always.iter().copied().map(field).collect_view()}
            {move || direct.get().then(|| compared.iter().copied().map(field).collect_view())}
        </section>
    }
}
