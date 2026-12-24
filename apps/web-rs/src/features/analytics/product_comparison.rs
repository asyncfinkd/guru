//! Gate 1 «Сравнение проектов · Продукт/Услуга» (docs/domain/01-gates-0-2.md):
//! the search guide over the product's phrases, the found competitors and the
//! criteria. Port of `analytics/product-comparison.tsx`.

use std::{future::Future, time::Duration};

use guru_api_client::ApiError;
use guru_contracts::{
    ProductComparison, ProductComparisonCounts, ProductComparisonPhrase, ProductCompetitor,
    ProductCompetitorField, ProductCompetitorInput, ProductCompetitorKind, ProductCompetitorPatch,
    ProductCriterion, ProductCriterionAnswer, ProductCriterionSource, ProductCriterionText,
    ProductDemandRelevanceInput, ProductFoundInput, ProductPhraseInput, ProductSelectedInput,
    Relevance, Uuid,
};
use guru_ui::{Alert, Card, Disclosure, DisclosurePreference, Skeleton, disclosure_preference};
use leptos::leptos_dom::helpers::set_timeout_with_handle;
use leptos::{ev::SubmitEvent, html, prelude::*};
use wasm_bindgen::JsCast;

use super::company_demand::write_clipboard;
use super::comparison_controls::*;
use super::comparison_view::looks_like_domain;
use super::product_comparison_view::{self as pv, QuerySort, Rating};
use crate::features::gates::jump;
use crate::features::starting_point::company::{StatusPill, error_message, ta};
use crate::forms::serial_save::{Serial, js_trim};
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, use_api_queries};

mod controls;
mod criteria;
mod form;
mod grid;
mod guide;
mod matches;
mod photo;
mod queries;

use controls::*;
use form::CompetitorForm;
use grid::Grid;
use guide::Guide;
use matches::Matches;
use photo::ProductPhoto;
use queries::Queries;

const KINDS: [ProductCompetitorKind; 5] = [
    ProductCompetitorKind::Direct,
    ProductCompetitorKind::Substitute,
    ProductCompetitorKind::Potential,
    ProductCompetitorKind::Unrelated,
    ProductCompetitorKind::Unclassified,
];
const INPUT: &str = "w-full rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink";
const TEXTAREA: &str =
    "w-full rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink resize-y";
const SMALL_BUTTON: &str = "rounded-lg border border-line px-2 py-1 text-xs disabled:opacity-50";
const LINK: &str = "text-brand hover:underline";
const START_LINK: &str = "self-start text-brand hover:underline";
const MUTED: &str = "text-xs text-ink-muted";
const SECTION: &str = "text-xs font-semibold uppercase text-ink-muted";

fn tp(key: &str) -> String {
    t(&format!("analytics.productComparison.{key}"))
}

fn tp_args(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("analytics.productComparison.{key}"), args)
}

/// With the Russian form of the number.
fn tp_count(key: &str, count: impl Into<f64>) -> String {
    translate(
        &format!("analytics.productComparison.{key}"),
        Options {
            count: Some(count.into()),
            ..Default::default()
        },
    )
}

fn price_label() -> String {
    format!("{}, ₽", tp("form.price"))
}

fn count(counts: &ProductComparisonCounts, kind: ProductCompetitorKind) -> u32 {
    match kind {
        ProductCompetitorKind::Direct => counts.direct,
        ProductCompetitorKind::Substitute => counts.substitute,
        ProductCompetitorKind::Potential => counts.potential,
        ProductCompetitorKind::Unrelated => counts.unrelated,
        ProductCompetitorKind::Unclassified => counts.unclassified,
    }
}

fn local_number(value: f64) -> String {
    js_sys::Number::from(value).to_locale_string("ru-RU").into()
}

pub(super) fn scroll(element: &web_sys::Element, block: web_sys::ScrollLogicalPosition) {
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(block);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

/// Open a card of this page and scroll to it (`openPage`).
pub(super) fn open_page(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    if let Ok(Some(details)) = element.query_selector("details")
        && let Some(details) = details.dyn_ref::<web_sys::HtmlDetailsElement>()
    {
        details.set_open(true);
    }
    scroll(&element, web_sys::ScrollLogicalPosition::Start);
}

/// «Наш источник» of a criterion.
fn open_source(source: ProductCriterionSource) {
    use ProductCriterionSource::{Channels, Geography, Jtbd, Offer, Phrases, Segment};
    match source {
        Geography => jump("basic-info"),
        Segment | Phrases | Jtbd | Offer => jump("product"),
        Channels => {}
        _ => open_page("product-card-block"),
    }
}

/// «… убран из найденных · Отменить».
#[derive(Clone)]
struct Undo {
    id: Uuid,
    key: String,
    name: String,
}

/// What React keeps in the block itself: it survives a failed read, which
/// replaces the block with an alert.
#[derive(Clone, Copy)]
struct Editor {
    project: Uuid,
    product: Uuid,
    queries: StoredValue<ApiQueries, LocalStorage>,
    serial: Serial,
    error: RwSignal<Option<ApiError>>,
    chosen: RwSignal<Option<String>>,
    notice: RwSignal<String>,
    expanded: StoredValue<DisclosurePreference<String>>,
    form_open: RwSignal<bool>,
    undo: RwSignal<Option<Undo>>,
    grid: NodeRef<html::Div>,
}

/// Called once the write and its answer have been handled, also when it failed.
type Done = Box<dyn FnOnce()>;

impl Editor {
    /// Queue a write. Most answer with the whole block, a removal with nothing.
    /// The task outlives the block, so it holds no handle that it must read.
    fn run<T: Into<Option<ProductComparison>>>(
        self,
        request: impl Future<Output = Result<T, ApiError>> + 'static,
        done: Done,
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
            let result = request.await.map(Into::into);
            if let Some(key) = queries.cache.product_key(Some(project), Some(product)) {
                match result {
                    Ok(Some(next)) => queries.product_comparison.set_saved(key, next),
                    Ok(None) => {
                        queries.product_comparison.invalidate_exact(&key);
                    }
                    Err(failure) => {
                        error.try_set(Some(failure));
                        queries.invalidate_project(key.project);
                    }
                }
            }
            done();
        });
    }

    fn patch_then(self, id: Uuid, body: ProductCompetitorPatch, done: Done) {
        let api = self.queries.get_value().api();
        let Self {
            project, product, ..
        } = self;
        self.run(
            async move {
                api.update_product_competitor(project, product, id, &body)
                    .await
            },
            done,
        );
    }

    fn patch(self, id: Uuid, body: ProductCompetitorPatch) {
        self.patch_then(id, body, Box::new(|| ()));
    }

    fn set_field(self, id: Uuid, key: &str, value: String, done: Done) {
        let field = ProductCompetitorField {
            key: key.to_owned(),
            value,
        };
        let body = ProductCompetitorPatch {
            field: Some(field),
            ..Default::default()
        };
        self.patch_then(id, body, done);
    }

    fn save_field(self, id: Uuid, key: &'static str) -> Callback<String> {
        Callback::new(move |value| self.set_field(id, key, value, Box::new(|| ())))
    }

    fn save_name(self, id: Uuid) -> Callback<String> {
        Callback::new(move |name| {
            let body = ProductCompetitorPatch {
                name: Some(name),
                ..Default::default()
            };
            self.patch(id, body);
        })
    }

    fn save_kind(self, id: Uuid) -> Callback<String> {
        Callback::new(move |kind| {
            let body = ProductCompetitorPatch {
                kind: Some(kind),
                ..Default::default()
            };
            self.patch(id, body);
        })
    }

    fn save_similarity(self, id: Uuid) -> Callback<String> {
        Callback::new(move |similarity| {
            let body = ProductCompetitorPatch {
                similarity: Some(similarity),
                ..Default::default()
            };
            self.patch(id, body);
        })
    }

    fn set_found(self, id: Uuid, key: String, found: bool) {
        let api = self.queries.get_value().api();
        let Self {
            project, product, ..
        } = self;
        let body = ProductFoundInput { found, key };
        self.run(
            async move {
                api.set_product_competitor_found(project, product, id, &body)
                    .await
            },
            Box::new(|| ()),
        );
    }

    /// From the menu: «Убрать из найденных» can be undone for six seconds.
    fn mark(self, competitor: &ProductCompetitor, key: String, found: bool) {
        self.set_found(competitor.id, key.clone(), found);
        self.undo.set((!found).then(|| Undo {
            id: competitor.id,
            key,
            name: competitor.title.clone(),
        }));
    }

    fn take_back(self) {
        if let Some(Undo { id, key, .. }) = self.undo.get_untracked() {
            self.set_found(id, key, true);
        }
        self.undo.set(None);
    }

    /// Shared with «Семантика и спрос», so everything is read again.
    fn set_relevance(self, key: String, value: String) {
        let relevance = [Relevance::High, Relevance::Medium, Relevance::Low]
            .into_iter()
            .find(|relevance| relevance.as_str() == value);
        let body = ProductDemandRelevanceInput {
            key,
            not_relevant: false,
            relevance,
        };
        let queries = self.queries.get_value();
        let Self {
            project,
            product,
            error,
            ..
        } = self;
        self.serial.run(async move {
            error.try_set(None);
            let saved = queries
                .api()
                .set_product_demand_relevance(project, product, &body)
                .await;
            if let Err(failure) = saved {
                error.try_set(Some(failure));
            }
            if let Some(key) = queries.cache.project_key(Some(project)) {
                queries.invalidate_project(key);
            }
        });
    }

    fn finish(self, key: String) {
        let api = self.queries.get_value().api();
        let Self {
            project, product, ..
        } = self;
        let body = ProductPhraseInput { key };
        self.run(
            async move { api.finish_product_phrase(project, product, &body).await },
            Box::new(|| ()),
        );
    }

    fn set_selected(self, key: String, selected: bool) {
        let api = self.queries.get_value().api();
        let Self {
            project, product, ..
        } = self;
        let body = ProductSelectedInput { key, selected };
        self.run(
            async move {
                api.set_product_phrase_selected(project, product, &body)
                    .await
            },
            Box::new(|| ()),
        );
    }

    fn set_own(self, criterion: String, value: String) {
        let api = self.queries.get_value().api();
        let Self {
            project, product, ..
        } = self;
        let body = ProductCriterionText { criterion, value };
        self.run(
            async move { api.set_product_own_answer(project, product, &body).await },
            Box::new(|| ()),
        );
    }

    fn remove(self, id: Uuid) {
        let api = self.queries.get_value().api();
        let Self {
            project, product, ..
        } = self;
        self.run(
            async move {
                api.delete_product_competitor(project, product, id)
                    .await
                    .map(|()| None)
            },
            Box::new(|| ()),
        );
    }

    /// The error of an addition belongs to its form.
    fn add(self, body: ProductCompetitorInput, failed: RwSignal<String>) {
        let queries = self.queries.get_value();
        let expanded = self.expanded.get_value();
        let Self {
            project,
            product,
            error,
            notice,
            form_open,
            ..
        } = self;
        self.serial.run(async move {
            error.try_set(None);
            let added = queries
                .api()
                .add_product_competitor(project, product, &body)
                .await;
            match added {
                Ok(added) => {
                    notice.try_set(added.notice);
                    expanded.set(added.id.to_string());
                    form_open.try_set(false);
                }
                Err(failure) => {
                    failed.try_set(error_message(&failure));
                }
            }
            if let Some(key) = queries.cache.product_key(Some(project), Some(product)) {
                queries.product_comparison.invalidate_exact(&key);
            }
        });
    }

    fn choose(self, key: Option<String>) {
        self.chosen.set(key);
        self.notice.set(String::new());
    }

    fn expanded(self) -> String {
        let expanded = self.expanded.with_value(DisclosurePreference::get);
        expanded.unwrap_or_default()
    }

    fn expand(self, id: String) {
        self.expanded.with_value(|expanded| expanded.set(id));
    }

    /// «Редактировать» of a column: the competitor's data in the guide.
    fn edit(self, id: Uuid) {
        self.expand(id.to_string());
        if let Some(element) = document().get_element_by_id(&format!("product-match-{id}")) {
            scroll(&element, web_sys::ScrollLogicalPosition::Center);
        }
    }

    fn to_criteria(self) {
        if let Some(grid) = self.grid.get_untracked() {
            scroll(&grid, web_sys::ScrollLogicalPosition::Start);
        }
    }
}

type Data = Memo<ProductComparison>;

fn competitor(data: Data, id: Uuid) -> Memo<ProductCompetitor> {
    item(move || data.with(|d| d.competitors.iter().find(|c| c.id == id).cloned()))
}

#[component]
pub fn ProductComparisonBlock(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .product_comparison
        .observe(move || cache.product_key(Some(project), Some(product)));
    let editor = Editor {
        project,
        product,
        queries: StoredValue::new_local(queries),
        serial: Serial::new(),
        error: RwSignal::new(None),
        chosen: RwSignal::new(None),
        notice: RwSignal::default(),
        expanded: StoredValue::new(disclosure_preference(Some("product-expanded-competitor"))),
        form_open: RwSignal::new(false),
        undo: RwSignal::new(None),
        grid: NodeRef::new(),
    };
    Effect::new(move |_| {
        if editor.undo.with(Option::is_some)
            && let Ok(timer) =
                set_timeout_with_handle(move || editor.undo.set(None), Duration::from_secs(6))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if query.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any(),
        _ => {
            let data = item(move || query.data());
            view! { <Comparison editor data /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn Comparison(editor: Editor, data: Data) -> impl IntoView {
    let current = Memo::new(move |_| {
        data.with(|d| {
            editor
                .chosen
                .with(|chosen| pv::current_phrase(&d.phrases, chosen.as_deref()).cloned())
        })
    });
    let has_phrase = Memo::new(move |_| current.with(Option::is_some));
    let status = Signal::derive(move || data.with(|d| d.status));
    let answers = move || {
        data.with(|d| {
            tp_args(
                "answers",
                &[
                    ("filled", &d.filled.to_string()),
                    ("total", &d.total.to_string()),
                    ("columns", &d.competitors.len().to_string()),
                ],
            )
        })
    };
    let guide = move || {
        if has_phrase.get() {
            let phrase = item(move || current.get());
            view! { <Guide editor data phrase /> }.into_any()
        } else {
            view! {
                <section class="flex flex-col gap-1 rounded-lg border border-line p-3">
                    <strong>{tp("guide.title")}</strong>
                    <p class="text-ink-muted">{tp("guide.noPhrases")}</p>
                    <button type="button" class=START_LINK on:click=move |_| open_page("product-demand-block")>
                        {tp("guide.openSource")}
                    </button>
                </section>
            }
            .into_any()
        }
    };
    view! {
        <Card class_name="p-0" id="product-comparison-block">
            <Disclosure preference="product-comparison:ProductComparisonBlock" class_name="group">
                <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
                    <span>
                        <span class="block font-semibold">{tp("title")}</span>
                        <small class=MUTED>{move || data.with(|d| d.name.clone())}</small>
                    </span>
                    <span class="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
                        <StatusPill status />
                        <span>{answers}</span>
                        <i class="group-open:hidden">{tp("expand")}</i>
                        <i class="hidden group-open:inline">{tp("collapse")}</i>
                    </span>
                </summary>
                <div class="flex flex-col gap-4 border-t border-line p-4 text-sm">
                    {move || editor.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                    {guide}
                    {move || has_phrase.get().then(|| view! { <Queries editor data /> })}
                    <div node_ref=editor.grid><Grid editor data /></div>
                </div>
            </Disclosure>
        </Card>
    }
}
