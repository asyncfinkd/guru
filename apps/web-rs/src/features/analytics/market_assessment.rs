//! «Объём рынка (TAM / SAM / SOM)» of the company or a product. Port of
//! `MarketAssessmentBlock` in `market-assessment.tsx`; `MarketForecastBoundary`
//! belongs to Gate 5.

use guru_api_client::ApiError;
use guru_contracts::{MarketAssessment, MarketEstimate, Uuid};
use guru_ui::{Alert, Button, Skeleton};
use leptos::{ev::SubmitEvent, html, prelude::*};

use crate::features::starting_point::company::error_message;
use crate::forms::uncontrolled::{DefaultInput, DefaultSelect, FormValues};
use crate::i18n::t;
use crate::queries::use_api_queries;

const FIELD: &str = "rounded border border-line bg-surface px-2 py-1 text-sm";
const LABEL: &str = "flex flex-col gap-1 text-sm";

fn tm(key: &str) -> String {
    t(&format!("market.{key}"))
}

fn estimate(form: &FormValues, name: &str) -> Result<Option<MarketEstimate>, ApiError> {
    let field = |field: &str| format!("{name}.{field}");
    let (low, high) = (form.get(&field("low")), form.get(&field("high")));
    if low.is_empty() && high.is_empty() {
        return Ok(None);
    }
    Ok(Some(MarketEstimate {
        low,
        high,
        source: form.get(&field("source")),
        source_date: form.date(&field("source_date"))?,
        method: form.get(&field("method")),
        assumptions: form.get(&field("assumptions")),
        evidence: form.choice(&field("evidence"))?,
        confidence: form.choice(&field("confidence"))?,
    }))
}

fn read(form: &FormValues) -> Result<MarketAssessment, ApiError> {
    Ok(MarketAssessment {
        category: form.get("category"),
        segment: form.get("segment"),
        geography: form.get("geography"),
        service_conditions: form.get("service_conditions"),
        start: form.date("start")?,
        end: form.date("end")?,
        unit: form.choice("unit")?,
        forecast_matches_market: form.has("forecast_matches_market"),
        tam: estimate(form, "tam")?,
        sam: estimate(form, "sam")?,
        capacity: estimate(form, "capacity")?,
    })
}

type Initial = Memo<Option<MarketAssessment>>;

fn options(values: &'static [(&'static str, &'static str)]) -> impl IntoView {
    values
        .iter()
        .map(|(value, label)| view! { <option value=*value>{tm(label)}</option> })
        .collect_view()
}

/// One measure: TAM, SAM or the capacity.
fn estimate_fields(
    name: &'static str,
    initial: Initial,
    get: fn(&MarketAssessment) -> &Option<MarketEstimate>,
) -> impl IntoView {
    let of = move |read: fn(&MarketEstimate) -> String| {
        Memo::new(move |_| {
            initial.with(|a| {
                a.as_ref()
                    .and_then(|a| get(a).as_ref())
                    .map(read)
                    .unwrap_or_default()
            })
        })
    };
    let chosen = |value: Memo<String>, default: &str| {
        Some(value.get_untracked())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| default.to_owned())
    };
    let bound = move |field: &'static str, value: Memo<String>| {
        view! {
            <label class=LABEL>
                {tm(field)}
                <DefaultInput name=format!("{name}.{field}") input_type="number" min=Some("0") step=Some("any") class=FIELD value />
            </label>
        }
    };
    let text = move |field: &'static str, value: Memo<String>| {
        view! {
            <label class="flex flex-col gap-1 text-sm sm:col-span-2">
                {tm(field)}
                <DefaultInput name=format!("{name}.{field}") input_type="text" maxlength=Some("1000") class=FIELD value />
            </label>
        }
    };
    view! {
        <fieldset class="grid gap-2 rounded border border-line p-3 sm:grid-cols-2">
            <legend class="px-1 text-sm font-medium">{tm(name)}</legend>
            {bound("low", of(|e| e.low.clone()))}
            {bound("high", of(|e| e.high.clone()))}
            <label class=LABEL>
                {tm("source_date")}
                <DefaultInput name=format!("{name}.source_date") input_type="date" class=FIELD value=of(|e| e.source_date.to_string()) />
            </label>
            <label class=LABEL>
                {tm("evidence")}
                <DefaultSelect name=format!("{name}.evidence") class=FIELD
                    value=chosen(of(|e| e.evidence.as_str().to_owned()), "hypothesis")>
                    {options(&[("hypothesis", "hypothesis"), ("fact", "fact")])}
                </DefaultSelect>
            </label>
            <label class=LABEL>
                {tm("confidence")}
                <DefaultSelect name=format!("{name}.confidence") class=FIELD
                    value=chosen(of(|e| e.confidence.as_str().to_owned()), "low")>
                    {options(&[("low", "confidence_low"), ("medium", "confidence_medium"), ("high", "confidence_high")])}
                </DefaultSelect>
            </label>
            {text("source", of(|e| e.source.clone()))}
            {text("method", of(|e| e.method.clone()))}
            {text("assumptions", of(|e| e.assumptions.clone()))}
        </fieldset>
    }
}

#[component]
fn AssessmentForm(project: Uuid, product: Option<Uuid>, initial: Initial) -> impl IntoView {
    let queries = StoredValue::new_local(use_api_queries().ok());
    let pending = RwSignal::new(false);
    let saved = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let submit = move |event: SubmitEvent| {
        let Some((form, queries)) = FormValues::submitted(&event).zip(queries.get_value()) else {
            return;
        };
        saved.set(false);
        error.set(None);
        let body = match read(&form) {
            Ok(body) => body,
            Err(failure) => return error.set(Some(failure)),
        };
        pending.set(true);
        let key = queries.cache.company_product_key(Some(project), product);
        // The save outlives the form: leaving the gate does not cancel it.
        leptos::task::spawn_local(async move {
            match queries.api().save_market(project, product, &body).await {
                Ok(next) => {
                    if let Some(key) = key {
                        queries.market_saved(key, next);
                    }
                    saved.try_set(true);
                }
                Err(failure) => {
                    error.try_set(Some(failure));
                }
            }
            pending.try_set(false);
        });
    };
    let of = move |read: fn(&MarketAssessment) -> String| {
        Memo::new(move |_| initial.with(|a| a.as_ref().map(read).unwrap_or_default()))
    };
    let context = move |field: &'static str, input_type: &'static str, value: Memo<String>| {
        view! {
            <label class=LABEL>
                {tm(field)}
                <DefaultInput name=field input_type required=true class=FIELD value
                    maxlength=(input_type == "text").then_some("1000") />
            </label>
        }
    };
    let matches = NodeRef::<html::Input>::new();
    matches.on_load(move |input| {
        input.set_checked(
            initial.with_untracked(|a| a.as_ref().is_some_and(|a| a.forecast_matches_market)),
        )
    });
    let unit = initial.with_untracked(|a| a.as_ref().map_or("orders", |a| a.unit.as_str()));
    view! {
        <form class="flex flex-col gap-3" on:submit=submit>
            <p class="text-sm text-ink-muted">{tm("help")}</p>
            <div class="grid gap-2 sm:grid-cols-2">
                {context("category", "text", of(|a| a.category.clone()))}
                {context("segment", "text", of(|a| a.segment.clone()))}
                {context("geography", "text", of(|a| a.geography.clone()))}
                {context("service_conditions", "text", of(|a| a.service_conditions.clone()))}
                {context("start", "date", of(|a| a.start.to_string()))}
                {context("end", "date", of(|a| a.end.to_string()))}
                <label class=LABEL>
                    {tm("unit")}
                    <DefaultSelect name="unit".to_owned() class=FIELD value=unit>
                        {options(&[("orders", "orders"), ("customers", "customers"), ("revenue", "revenue")])}
                    </DefaultSelect>
                </label>
            </div>
            {estimate_fields("tam", initial, |a| &a.tam)}
            {estimate_fields("sam", initial, |a| &a.sam)}
            {estimate_fields("capacity", initial, |a| &a.capacity)}
            <label class="flex items-start gap-2 text-sm">
                <input node_ref=matches type="checkbox" name="forecast_matches_market" />
                {tm("match")}
            </label>
            {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div>
                <Button button_type="submit" attr:disabled=move || pending.get()>{tm("save")}</Button>
                {move || saved.get().then(|| view! {
                    <span class="ml-2 text-xs text-ink-muted" role="status">{tm("saved")}</span>
                })}
            </div>
        </form>
    }
}

#[component]
pub fn MarketAssessmentBlock(project: Uuid, product: Option<Uuid>) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .market
        .observe(move || cache.company_product_key(Some(project), product));
    let initial = Memo::new(move |_| query.data().and_then(|view| view.assessment));
    let failed = Memo::new(move |_| query.error().is_some());
    let loaded = Memo::new(move |_| query.data().is_some());
    let id = product.map_or_else(|| "company".to_owned(), |id| id.to_string());
    view! {
        <details id=format!("market-assessment-{id}") class="rounded-xl border border-line bg-surface p-4">
            <summary class="cursor-pointer text-sm font-medium">{tm("title")}</summary>
            <div class="mt-3">
                {move || if failed.get() {
                    view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }.into_any()
                } else if loaded.get() {
                    view! { <AssessmentForm project product initial /> }.into_any()
                } else {
                    view! { <Skeleton class_name="h-12" /> }.into_any()
                }}
            </div>
        </details>
    }
    .into_any()
}
