//! Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга»
//! (docs/domain/01-gates-0-2.md): «Семантика и спрос», the product's phrases with
//! their metrics, JTBD and page. Port of `analytics/product-demand.tsx`.

use std::{collections::HashMap, future::Future, time::Duration};

use guru_api_client::ApiError;
use guru_contracts::{
    Benchmark, Level, Metric, ProductDemand, ProductDemandAssignmentInput, ProductDemandImport,
    ProductDemandImportInput, ProductDemandJtbd, ProductDemandKeyInput, ProductDemandMembership,
    ProductDemandMetricInput, ProductDemandPhrase, ProductDemandPhraseInput,
    ProductDemandRelevanceInput, ProductDemandRenameInput, ProductDemandSource, Relevance, Uuid,
    WordstatInput,
};
use guru_ui::{Alert, Card, Disclosure, Skeleton, disclosure_preference, use_controlled_select};
use leptos::{ev::SubmitEvent, html, prelude::*};

use super::company_demand::{read_table, write_clipboard};
use super::comparison_controls::{chosen, item, restore_radios};
use super::demand_view::demand_csv;
use super::keyed_rows::KeyedRows;
use super::product_comparison::{open_page, scroll};
use super::product_demand_view::{
    METRICS, Narrow, Sort, SortField, export_file_name, visible_phrases,
};
use super::unit_economics_view::download;
use super::wordstat_frequency::{FrequencyReadout, WordstatEditor, WordstatSave};
use crate::features::gates::jump;
use crate::features::starting_point::company::{StatusPill, error_message, ta};
use crate::forms::blur::on_leave;
use crate::forms::serial_save::{Serial, js_trim};
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, use_api_queries};

mod card;
mod cells;
mod context;
mod controls;
mod source;
mod table;

use card::CardCandidates;
use cells::*;
use context::JtbdContext;
use controls::{Controls, FilterBar};
use table::PhraseTable;

const SMALL_BUTTON: &str = "rounded-lg border border-line px-2 py-1 text-xs";
const MUTED: &str = "text-xs text-ink-muted";

fn td(key: &str) -> String {
    t(&format!("analytics.productDemand.{key}"))
}

fn td_args(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("analytics.productDemand.{key}"), args)
}

fn metric_label(metric: Metric) -> String {
    t(&format!("analytics.demand.metrics.{}", metric.as_str()))
}

/// «N фраз» in the Russian form of the number.
fn phrases(count: usize) -> String {
    translate(
        "analytics.productDemand.phrases",
        Options {
            count: Some(count as f64),
            ..Default::default()
        },
    )
}

fn jtbd_label(number: u32) -> String {
    td_args("jtbdN", &[("n", &number.to_string())])
}

/// The product's own API of the block and its queue of writes.
#[derive(Clone, Copy)]
struct Editor {
    project: Uuid,
    product: Uuid,
    queries: StoredValue<ApiQueries, LocalStorage>,
    serial: Serial,
    error: RwSignal<Option<ApiError>>,
}

impl Editor {
    /// Queue a write that answers with the whole block; the other blocks of the
    /// project refetch. `after` learns whether it succeeded. The task outlives
    /// the block, so it holds no handle that it must read.
    fn run(
        self,
        request: impl Future<Output = Result<ProductDemand, ApiError>> + 'static,
        after: impl FnOnce(bool) + 'static,
    ) {
        let Self {
            project,
            product,
            error,
            ..
        } = self;
        let queries = self.queries.get_value();
        self.serial.run(async move {
            error.try_set(None);
            let result = request.await;
            let saved = result.is_ok();
            if let Some(key) = queries.cache.product_key(Some(project), Some(product)) {
                match result {
                    Ok(next) => queries.product_demand_saved(key, next),
                    Err(failure) => {
                        error.try_set(Some(failure));
                        queries.invalidate_project(key.project);
                    }
                }
            }
            after(saved);
        });
    }

    /// Queue a write of a Gate 0 JTBD. It answers with the JTBD, so the block
    /// is read again.
    fn run_jtbd<T: 'static>(
        self,
        request: impl Future<Output = Result<T, ApiError>> + 'static,
        after: impl FnOnce(T) + 'static,
    ) {
        let Self { project, error, .. } = self;
        let queries = self.queries.get_value();
        self.serial.run(async move {
            error.try_set(None);
            match request.await {
                Ok(answer) => after(answer),
                Err(failure) => {
                    error.try_set(Some(failure));
                }
            }
            if let Some(key) = queries.cache.project_key(Some(project)) {
                queries.invalidate_project(key);
            }
        });
    }

    fn save_metric(self, key: String, (metric, value): (Metric, String)) {
        let api = self.queries.get_value().api();
        let body = ProductDemandMetricInput { key, metric, value };
        let request = async move {
            api.set_product_demand_metric(self.project, self.product, &body)
                .await
        };
        self.run(request, |_| ());
    }

    fn save_relevance(self, key: String, (relevance, not_relevant): Rating) {
        let api = self.queries.get_value().api();
        let body = ProductDemandRelevanceInput {
            key,
            not_relevant,
            relevance,
        };
        let request = async move {
            api.set_product_demand_relevance(self.project, self.product, &body)
                .await
        };
        self.run(request, |_| ());
    }

    fn save_wordstat(self, key: String, (observation, finish): WordstatSave) {
        let api = self.queries.get_value().api();
        let request = async move {
            let body = WordstatInput {
                key,
                observation: observation?,
            };
            api.set_product_wordstat(self.project, self.product, &body)
                .await
        };
        self.run(request, move |_| {
            finish.try_run(Ok(()));
        });
    }

    fn rename(self, key: String, value: String) {
        let api = self.queries.get_value().api();
        let body = ProductDemandRenameInput { key, value };
        let request = async move {
            api.rename_product_demand_phrase(self.project, self.product, &body)
                .await
        };
        self.run(request, |_| ());
    }

    fn to_candidates(self, key: String) {
        let api = self.queries.get_value().api();
        let body = ProductDemandKeyInput { key };
        let request = async move {
            api.move_product_demand_phrase_to_candidates(self.project, self.product, &body)
                .await
        };
        self.run(request, |_| ());
    }

    fn set_on_page(self, key: String, on_page: bool) {
        let api = self.queries.get_value().api();
        let body = ProductDemandKeyInput { key };
        let request = async move {
            if on_page {
                api.add_product_demand_phrase_to_page(self.project, self.product, &body)
                    .await
            } else {
                api.remove_product_demand_phrase_from_page(self.project, self.product, &body)
                    .await
            }
        };
        self.run(request, |_| ());
    }

    fn assign(self, key: String, bucket: String, after: impl FnOnce(bool) + 'static) {
        let api = self.queries.get_value().api();
        let body = ProductDemandAssignmentInput {
            bucket: Some(bucket),
            key,
        };
        let request = async move {
            api.set_product_demand_assignment(self.project, self.product, &body)
                .await
        };
        self.run(request, after);
    }
}

/// «Фраза … перенесена. Отменить».
#[derive(Clone)]
struct Undo {
    phrase: String,
    key: String,
    previous: String,
}

/// What React keeps in the block itself: it survives a failed read, which
/// replaces the block with an alert.
#[derive(Clone, Copy)]
struct Screen {
    editor: Editor,
    /// `all`, `primary`, `additional:<jtbd id>` or `outside`.
    filter: RwSignal<String>,
    search: RwSignal<String>,
    narrow: RwSignal<Narrow>,
    sort: RwSignal<Sort>,
    copy: RwSignal<String>,
    undo: RwSignal<Option<Undo>>,
    adding: RwSignal<bool>,
    new_phrase: RwSignal<String>,
}

type Data = Memo<ProductDemand>;

/// Every JTBD but the main one, with its number.
type Additional = Memo<Vec<(Uuid, u32)>>;

fn bucket_of(id: Uuid) -> String {
    format!("additional:{id}")
}

/// The name of a JTBD group; anything else is «Вне JTBD».
fn bucket_label(additional: Additional, bucket: &str) -> String {
    if bucket == "primary" {
        return td("primary");
    }
    let number = additional.with(|additional| {
        let found = additional.iter().find(|(id, _)| bucket_of(*id) == bucket);
        found.map(|(_, number)| *number)
    });
    number.map_or_else(|| td("outside"), jtbd_label)
}

/// «Источник» as one line: the JTBD group and «Семантика страницы» (company
/// moves are not a product source).
fn source_label(additional: Additional, phrase: &ProductDemandPhrase) -> String {
    let group = bucket_label(additional, &phrase.bucket);
    if phrase.on_page {
        format!("{group} · {}", td("source.page"))
    } else {
        group
    }
}

#[component]
pub fn ProductDemandBlock(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let demand = queries
        .product_demand
        .observe(move || cache.product_key(Some(project), Some(product)));
    let screen = Screen {
        editor: Editor {
            project,
            product,
            queries: StoredValue::new_local(queries),
            serial: Serial::new(),
            error: RwSignal::new(None),
        },
        filter: RwSignal::new("all".to_owned()),
        search: RwSignal::default(),
        narrow: RwSignal::default(),
        sort: RwSignal::default(),
        copy: RwSignal::default(),
        undo: RwSignal::new(None),
        adding: RwSignal::new(false),
        new_phrase: RwSignal::default(),
    };
    let phase = Memo::new(move |_| {
        if demand.error().is_some() {
            0
        } else if demand.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || demand.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&ProductDemand>| {
                demand.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Demand screen data /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn Demand(screen: Screen, data: Data) -> impl IntoView {
    let Screen {
        editor,
        search,
        narrow,
        sort,
        ..
    } = screen;
    let additional: Additional = Memo::new(move |_| {
        data.with(|d| d.jtbd.iter().skip(1).map(|j| (j.id, j.number)).collect())
    });
    // A tab whose JTBD is gone, also one that is not in the data yet.
    Effect::new(move |_| {
        let gone = screen.filter.with(|filter| {
            filter.starts_with("additional:")
                && additional.with(|a| !a.iter().any(|(id, _)| bucket_of(*id) == *filter))
        });
        if gone {
            screen.filter.set("all".to_owned());
        }
    });
    let new_count =
        Memo::new(move |_| data.with(|d| d.phrases.iter().filter(|p| p.new_from_import).count()));
    Effect::new(move |_| {
        if new_count.get() == 0 && narrow.with(|narrow| narrow.new_only) {
            narrow.update(|narrow| narrow.new_only = false);
        }
    });
    let filter = Memo::new(move |_| screen.filter.get());
    let visible = Memo::new(move |_| {
        data.with(|d| {
            let mut phrases = filter.with(|filter| {
                search.with(|search| visible_phrases(&d.phrases, filter, search, narrow.get()))
            });
            sort.get().apply(&mut phrases);
            phrases.into_iter().cloned().collect::<Vec<_>>()
        })
    });
    let selection = Memo::new(move |_| {
        data.with(|d| {
            let own = filter.with(|f| d.selections.iter().find(|s| s.filter == *f));
            own.or(d.selections.first()).cloned()
        })
    });
    let totals = Memo::new(move |_| {
        selection.with(|s| s.as_ref().map(|s| s.totals.clone()).unwrap_or_default())
    });
    let benchmarks = Memo::new(move |_| {
        selection.with(|s| s.as_ref().map(|s| s.benchmarks.clone()).unwrap_or_default())
    });
    let has_card = Memo::new(move |_| data.with(|d| d.card.is_some()));
    let name = Signal::derive(move || data.with(|d| d.name.clone()));
    view! {
        <Card class_name="p-0" id="product-demand-block">
            <Disclosure preference="product-demand:ProductDemandBlock" open=true class_name="group">
                <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                    <span>
                        <span class="block font-semibold">{td("title")}</span>
                        <small class=MUTED>{move || data.with(|d| d.progress.clone())}</small>
                    </span>
                    <StatusPill status=Signal::derive(move || data.with(|d| d.status)) />
                </summary>
                <div class="flex flex-col gap-3 border-t border-line p-4 text-sm">
                    <header>
                        <h3 class="font-medium">{td("heading")}</h3>
                        <p class=MUTED>{move || data.with(|d| d.summary.clone())}</p>
                    </header>
                    <FilterBar screen data additional />
                    <Controls screen data additional visible new_count />
                    <Feedback screen />
                    {move || view! { <JtbdContext screen data filter=filter.get() /> }}
                    <PhraseTable screen data additional visible totals />
                    <Benchmarks benchmarks />
                    <AddPhrase screen />
                    {move || has_card.get().then(|| {
                        let card = item(move || data.with(|d| d.card.clone()));
                        view! { <CardCandidates editor name card /> }
                    })}
                </div>
            </Disclosure>
        </Card>
    }
}

#[component]
fn Feedback(screen: Screen) -> impl IntoView {
    let Screen { editor, undo, .. } = screen;
    let moved = Memo::new(move |_| undo.with(Option::is_some));
    let text = move || {
        let phrase = undo.with(|undo| undo.as_ref().map(|undo| undo.phrase.clone()));
        td_args("moved", &[("phrase", &phrase.unwrap_or_default())])
    };
    let back = move |_| {
        if let Some(back) = undo.get_untracked() {
            undo.set(None);
            editor.assign(back.key, back.previous, |_| ());
        }
    };
    view! {
        {move || moved.get().then(|| view! {
            <p aria-live="polite" class="text-xs">
                {text}{" "}
                <button type="button" class="underline" on:click=back>{td("undo")}</button>
            </p>
        })}
        {move || editor.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
    }
}

#[component]
fn Benchmarks(benchmarks: Memo<Vec<Benchmark>>) -> impl IntoView {
    let line = |benchmark: Benchmark| {
        let dot = match benchmark.level {
            Level::Ready => "bg-status-ready",
            Level::Problem => "bg-status-problem",
            Level::Attention => "bg-status-progress",
            _ => "bg-ink-faint",
        };
        let notes = benchmark.notes.into_iter();
        view! {
            <li data-level=benchmark.level.as_str() class="flex gap-2">
                <span aria-hidden="true" class=format!("mt-1 size-2 shrink-0 rounded-full {dot}")></span>
                <div>
                    <strong class="font-medium">{benchmark.title}</strong>
                    {notes.map(|note| view! { <span class="block text-ink-muted">{note}</span> }).collect_view()}
                </div>
            </li>
        }
    };
    view! {
        <ul class="flex flex-col gap-1 text-xs">
            {move || benchmarks.get().into_iter().map(line).collect_view()}
        </ul>
    }
}

/// «+ Добавить запрос в анализ». The form closes when it is left empty.
#[component]
fn AddPhrase(screen: Screen) -> impl IntoView {
    let Screen {
        editor,
        adding,
        new_phrase,
        ..
    } = screen;
    let input = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        if let Some(input) = input.get() {
            let _ = input.focus();
        }
    });
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let value = js_trim(&new_phrase.get_untracked()).to_owned();
        if value.is_empty() {
            return;
        }
        let api = editor.queries.get_value().api();
        let request = async move {
            let body = ProductDemandPhraseInput { value };
            api.add_product_demand_phrase(editor.project, editor.product, &body)
                .await
        };
        editor.run(request, move |saved| {
            if saved {
                new_phrase.try_set(String::new());
                adding.try_set(false);
            }
        });
    };
    let blur = move |event| {
        on_leave(&event, move |value| {
            if js_trim(&value).is_empty() {
                adding.set(false);
            }
        });
    };
    let open = Memo::new(move |_| adding.get());
    move || {
        if open.get() {
            view! {
                <form class="flex gap-2" on:submit=submit>
                    <input node_ref=input aria-label=td("newPhrase") placeholder=td("newPhrase")
                        class="min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 py-1"
                        prop:value=move || new_phrase.get()
                        on:input=move |event| new_phrase.set(event_target_value(&event))
                        on:blur=blur />
                    <button type="submit" class=SMALL_BUTTON>{td("addPhrase")}</button>
                </form>
            }
            .into_any()
        } else {
            view! {
                <button type="button" class=format!("self-start {SMALL_BUTTON}") on:click=move |_| adding.set(true)>
                    {td("addPhrase")}
                </button>
            }
            .into_any()
        }
    }
}
