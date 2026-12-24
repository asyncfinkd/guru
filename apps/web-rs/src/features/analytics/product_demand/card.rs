//! «Кандидаты из карточки · Gate 1»: phrases from the «Карточка товара» texts and
//! the ones «×» moved out of the analysis with their data; «Подтвердить» brings
//! one into the analysis. Port of `product-card-candidates.tsx`.

use guru_contracts::{
    ImportMode, Keyword, ProductCardCandidateData, ProductCardCandidates, ProductCardImportInput,
    SemanticsFile, SemanticsPreview,
};
use guru_ui::{Button, ButtonVariant};

use super::controls::{METRICS_FILES, take_file};
use super::*;
use crate::features::starting_point::goals::{act, response_ignored};
use crate::features::starting_point::keyword_csv::{keywords_csv, product_card_keywords_file_name};
use crate::features::starting_point::keyword_draft::{
    KeywordErrors, KeywordStatus, is_draft, use_keyword_draft,
};
use crate::features::starting_point::keywords::{ImportDialog, KeywordOverlaps, alert};

fn tc(key: &str) -> String {
    td(&format!("card.{key}"))
}

fn tk(key: &str) -> String {
    t(&format!("startingPoint.keywords.{key}"))
}

fn count(key: &str, count: impl ToString) -> String {
    ta(
        &format!("startingPoint.keywords.{key}"),
        &[("count", &count.to_string())],
    )
}

/// A phrase and its data.
type Candidate = (Keyword, ProductCardCandidateData);

#[derive(Clone)]
struct Pending {
    rows: Vec<Vec<String>>,
    preview: SemanticsPreview,
}

#[component]
pub(super) fn CardCandidates(
    editor: Editor,
    name: Signal<String>,
    card: Memo<ProductCardCandidates>,
) -> impl IntoView {
    let Editor {
        project,
        product,
        queries,
        ..
    } = editor;
    let error = RwSignal::new(None::<ApiError>);
    let pending = RwSignal::new(None::<Pending>);
    let focus_id = RwSignal::new(None::<Uuid>);
    let file = NodeRef::<html::Input>::new();
    let can_generate = Memo::new(move |_| card.with(|c| c.can_generate));

    let generate = move |_| {
        let api = queries.get_value().api();
        let request = async move { api.generate_card_candidates(project, product).await };
        editor.run(request, |_| ());
    };
    let add = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, error, async move {
            let row = api.add_card_candidate(project, product).await?;
            focus_id.try_set(Some(row.id));
            Ok(())
        });
    };
    let export = move |_| {
        let csv = card.with_untracked(|c| keywords_csv(&c.keywords));
        let file = product_card_keywords_file_name(&name.get_untracked(), &product.to_string());
        let _ = download(&file, &format!("\u{feff}{csv}"), "text/csv;charset=utf-8");
    };
    let on_file = move |_| {
        let Some(chosen) = take_file(file) else {
            return;
        };
        error.set(None);
        let api = queries.get_value().api();
        leptos::task::spawn_local(async move {
            let read = async {
                let body = SemanticsFile {
                    rows: read_table(&api, &chosen).await?,
                };
                let preview = api.preview_page_semantics_import(project, &body).await?;
                Ok(Pending {
                    rows: body.rows,
                    preview,
                })
            };
            match read.await {
                Ok(read) if read.preview.count == 0 => alert(&tc("emptyFile")),
                Ok(read) => {
                    pending.try_set(Some(read));
                }
                Err(failure) => {
                    error.try_set(Some(failure));
                }
            }
        });
    };
    let apply = Callback::new(move |mode: ImportMode| {
        let Some(Pending { rows, .. }) = pending.get_untracked() else {
            return;
        };
        pending.set(None);
        let api = queries.get_value().api();
        let request = async move {
            let body = ProductCardImportInput { mode, rows };
            api.import_card_candidates(project, product, &body).await
        };
        editor.run(request, |_| ());
    });
    let secondary = ButtonVariant::Secondary;
    view! {
        <div id="product-card-candidates">
            <Disclosure preference="product-card-candidates:CardCandidates" class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 font-medium">{tc("summary")}</summary>
                <section class="flex flex-col gap-3 border-t border-line p-3">
                    <div>
                        <strong class="text-sm">{tc("title")}</strong>
                        <p class="mt-1 text-xs text-ink-muted">{tc("hint")}</p>
                    </div>
                    <p class="flex flex-wrap gap-3 text-xs text-ink-muted">
                        <span>{move || count("total", card.with(|c| c.total))}</span>
                        <span>{move || count("confirmed", card.with(|c| c.confirmed))}</span>
                        <small>{tc("scope")}</small>
                    </p>
                    <div class="flex flex-wrap items-center gap-2">
                        <Button variant=secondary class_name="!h-8" attr:disabled=move || !can_generate.get() on:click=generate>
                            {tk("generate")}
                        </Button>
                        <Button variant=secondary class_name="!h-8" on:click=add>{tk("add")}</Button>
                        <Button variant=secondary class_name="!h-8" on:click=export>{tk("export")}</Button>
                        <Button variant=secondary class_name="!h-8" on:click=move |_| {
                            if let Some(input) = file.get_untracked() { input.click(); }
                        }>{tc("import")}</Button>
                        <input node_ref=file type="file" accept=METRICS_FILES hidden on:change=on_file />
                        {move || card.with(|c| c.last_generation_added).map(|added| view! {
                            <small class=MUTED>{count("lastRun", added)}</small>
                        })}
                    </div>
                    {move || (!can_generate.get()).then(|| view! { <p class="text-sm text-ink-muted">{tc("noSources")}</p> })}
                    {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                    <Candidates editor name card error focus_id />
                </section>
            </Disclosure>
            {move || pending.get().map(|chosen| view! {
                <ImportDialog
                    eyebrow=tc("import")
                    title=td_args("card.importTitle", &[("count", &chosen.preview.count.to_string())])
                    guru_format=chosen.preview.guru_format
                    note=td_args("card.importNote", &[("name", &name.get_untracked())])
                    replace_hint=tc("replaceModeHint")
                    on_cancel=Callback::new(move |()| pending.set(None))
                    on_apply=apply
                />
            })}
        </div>
    }
}

#[component]
fn Candidates(
    editor: Editor,
    name: Signal<String>,
    card: Memo<ProductCardCandidates>,
    error: RwSignal<Option<ApiError>>,
    focus_id: RwSignal<Option<Uuid>>,
) -> impl IntoView {
    let by_id = Memo::new(move |_| {
        card.with(|c| {
            let rows = c.keywords.iter().zip(&c.rows);
            rows.map(|(k, d)| (k.id.to_string(), (k.clone(), d.clone())))
                .collect::<HashMap<_, _>>()
        })
    });
    let order = Memo::new(move |_| {
        card.with(|c| {
            let rows = c.keywords.iter().zip(&c.rows);
            rows.map(|(k, _)| k.id.to_string()).collect::<Vec<_>>()
        })
    });
    let none = Memo::new(move |_| card.with(|c| c.keywords.is_empty()));
    move || {
        if none.get() {
            return view! { <p class="text-sm text-ink-faint">{tk("none")}</p> }.into_any();
        }
        let rows = KeyedRows::new(order);
        view! {
            <section class="overflow-x-auto" aria-label=tc("summary")>
                <div class="flex min-w-[72rem] flex-col gap-2">
                    <div class=format!("{GRID} {MUTED}")>
                        <span>{td("keyword")}</span>
                        {METRICS.map(|metric| view! { <span>{metric_label(metric)}</span> }).collect_view()}
                        <CopyHead />
                        <span>{td("relevance")}</span>
                        <span>{td("source.title")}</span>
                        <span></span>
                    </div>
                    <For each=move || rows.mounted() key=|key| key.clone() let:key>
                        <CandidateRow editor name by_id rows error focus_id key />
                    </For>
                    <Totals totals=Signal::derive(move || card.with(|c| c.totals.clone())) />
                </div>
            </section>
        }
        .into_any()
    }
}

/// One candidate: the phrase (edited as a Gate 0 phrase), its metrics and rating
/// (kept for when it is confirmed), where it came from and «×», which deletes it
/// with its data.
#[component]
fn CandidateRow(
    editor: Editor,
    name: Signal<String>,
    by_id: Memo<HashMap<String, Candidate>>,
    rows: KeyedRows,
    error: RwSignal<Option<ApiError>>,
    focus_id: RwSignal<Option<Uuid>>,
    key: String,
) -> impl IntoView {
    let Editor {
        project,
        product,
        queries,
        ..
    } = editor;
    let node = rows.row(key.clone());
    let row = item(move || by_id.with(|rows| rows.get(&key).cloned()));
    let id = row.with_untracked(|(k, _)| k.id);
    let keyword = Memo::new(move |_| Some(row.with(|(k, _)| k.clone())));
    let data = Memo::new(move |_| row.with(|(_, d)| d.clone()));
    let phrase_key = move || data.with_untracked(|d| d.key.clone());
    let draft = Memo::new(move |_| is_draft(keyword));
    let not_relevant = Memo::new(move |_| data.with(|d| d.not_relevant));
    let stale = Memo::new(move |_| row.with(|(k, _)| k.stale));
    let overlaps = Memo::new(move |_| row.with(|(k, _)| k.overlaps.clone()));
    let overlapping = Memo::new(move |_| overlaps.with(|o| !o.is_empty()));
    let owner = Memo::new(move |_| row.with(|(k, _)| k.owner_product_id));
    let edit = use_keyword_draft(project, keyword, queries);
    let value = edit.value;
    let input = NodeRef::<html::Input>::new();
    // Focus the row just added by «+ Добавить вручную».
    if focus_id.get_untracked() == Some(id) {
        input.on_load(|input| {
            let _ = input.focus();
        });
    }
    let confirm = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, error, async move {
            api.confirm_keyword(project, id).await.map(|_| ())
        });
    };
    let remove = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, error, async move {
            response_ignored(api.delete_keyword(project, id).await)
        });
    };
    let origin = move || {
        data.with(|d| match d.origin.as_str() {
            "analysis" => tc("fromAnalysis"),
            origin => tk(&format!("sources.{origin}")),
        })
    };
    view! {
        <div node_ref=node class=GRID data-candidate=move || data.with(|d| d.key.clone())
            data-not-relevant=move || not_relevant.get().then_some("true")>
            <div class="flex min-w-0 flex-col gap-1">
                <input node_ref=input aria-label=tk("phrase") placeholder=tk("placeholder")
                    prop:value=move || value.get()
                    on:input=move |event| value.set(event_target_value(&event))
                    on:blur=move |event| edit.save.run(event)
                    class=move || format!(
                        "rounded-lg border bg-surface px-2 py-1 {} {}",
                        if draft.get() { "border-dashed border-line" } else { "border-line" },
                        if not_relevant.get() { "text-ink-muted line-through" } else { "" }
                    ) />
                <KeywordErrors draft=edit />
            </div>
            <MetricInputs values=Signal::derive(move || data.with(|d| d.values.clone()))
                anomaly=Memo::new(move |_| data.with(|d| d.anomaly))
                save=Callback::new(move |save| editor.save_metric(phrase_key(), save)) />
            <CopyButton phrase=value />
            <RelevanceSelect phrase=value rating=Signal::derive(move || data.with(|d| (d.relevance, d.not_relevant)))
                save=Callback::new(move |save| editor.save_relevance(phrase_key(), save)) />
            <div class="flex min-w-0 flex-col gap-1 text-xs">
                <span class="text-ink-muted">{origin}</span>
                <span class="flex flex-wrap items-center gap-2">
                    <KeywordStatus keyword product=Some(product) />
                    {move || draft.get().then(|| view! {
                        <Button variant=ButtonVariant::Secondary class_name="!h-7 !px-2 text-xs"
                            attr:title=tc("confirmHint") on:click=confirm>{tk("confirm")}</Button>
                    })}
                </span>
                {move || overlapping.get().then(|| view! {
                    <KeywordOverlaps project product=(product, name) id overlaps owner phrase=value
                        action_error=error queries=queries.get_value() />
                })}
                {move || stale.get().then(|| view! { <small class="text-status-problem">{tk("stale")}</small> })}
            </div>
            <button type="button" class="rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink"
                aria-label=move || td_args("card.removeOf", &[("phrase", &value.get())]) title=tk("remove") on:click=remove>
                "×"
            </button>
        </div>
    }
}
