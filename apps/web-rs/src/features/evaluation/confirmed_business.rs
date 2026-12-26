//! Confirmed business cohorts in the read-only Gate 6 report.

use guru_contracts::{BusinessPeriodView, BusinessTarget, Uuid};
use guru_ui::Alert;
use leptos::prelude::*;

use super::business_history::ReadOnlyEvents;
use super::business_outcomes::{Outcomes, SoldProducts, business_text};
use super::business_selection::BusinessScope;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, CompanyProductKey, FeatureKey, QueryView, use_api_queries};

pub(crate) fn business_periods(
    queries: &ApiQueries,
    project: Uuid,
    product: Option<Uuid>,
    variants: bool,
) -> QueryView<Vec<BusinessPeriodView>> {
    let cache = queries.cache;
    queries.business.observe(move || {
        Some(FeatureKey {
            scope: CompanyProductKey {
                project: cache.project_key(Some(project))?,
                product_id: product,
            },
            params: variants,
        })
    })
}

fn report_source(period: &BusinessPeriodView) -> String {
    match &period.report_source {
        Some(source) => translate_fallback(
            &format!("evaluation.business.reportSources.{source}"),
            source,
        ),
        None => business_text("reportSourceUnknown"),
    }
}

fn translate_fallback(key: &str, fallback: &str) -> String {
    translate(
        key,
        Options {
            default_value: Some(&serde_json::Value::String(fallback.to_owned())),
            ..Default::default()
        },
    )
}

fn tool_name(target: &BusinessTarget) -> String {
    t(&format!(
        "evaluation.tools.{}.label",
        target.placement.as_str()
    ))
}

fn identity(period: &BusinessPeriodView) -> String {
    let context = &period.period.context;
    let campaign = if context.campaign.is_empty() {
        &context.external_campaign_id
    } else {
        &context.campaign
    };
    format!(
        "{} · {campaign} · № {} · {}",
        tool_name(&context.target),
        context.external_campaign_id,
        context.account_id
    )
}

fn place_and_dates(period: &BusinessPeriodView) -> String {
    let context = &period.period.context;
    format!(
        "{} · {} — {}",
        context.page_url, context.period_start, context.period_end
    )
}

fn option_label(period: &BusinessPeriodView) -> String {
    format!(
        "{} · {} · {} · {}",
        identity(period),
        place_and_dates(period),
        report_source(period),
        period.period.context.target.report_id
    )
}

fn period_key(target: &BusinessTarget) -> String {
    format!(
        "{}:{}:{}:{}",
        target.campaign_id,
        target.placement.as_str(),
        target.report_id,
        target.page_key
    )
}

#[component]
pub fn PeriodIdentity(period: BusinessPeriodView) -> impl IntoView {
    let context = &period.period.context;
    let report_source = report_source(&period);
    let id = context.target.report_id.to_string();
    let identifier = ta("evaluation.business.reportIdentifier", &[("id", &id)]);
    let vat = context.vat.as_str();
    let vat = ta(
        "evaluation.business.vatMode",
        &[("value", if vat.is_empty() { "—" } else { vat })],
    );
    let tool = tool_name(&context.target);
    let campaign = if context.campaign.is_empty() {
        context.external_campaign_id.clone()
    } else {
        context.campaign.clone()
    };
    let number = context.external_campaign_id.clone();
    let account = context.account_id.clone();
    let url = context.page_url.clone();
    let start = context.period_start.to_string();
    let end = context.period_end.to_string();
    let read_only = period.read_only_variant.unwrap_or_default();
    let older = period
        .period
        .records
        .iter()
        .any(|entry| entry.target.report_id != context.target.report_id);
    view! {
        <div class="space-y-1 break-words text-xs text-ink-muted">
            <p>{tool}" ·"{" "}{campaign}" · № "{number}" ·"{" "}{account}</p>
            <p>{url}" · "{start}" — "{end}</p>
            <p>{report_source}" ·"{" "}{identifier}" ·"{" "}{vat}</p>
            {read_only.then(|| view! { <p>{business_text("historicalVariant")}</p> })}
            {(!read_only && older).then(|| view! { <p>{business_text("cohortVersions")}</p> })}
            {period.report_status.map(|status| view! {
                <p>{business_text("reportImportStatus")}" ·"{" "}{translate_fallback(&format!("evaluation.imports.status.{status}"), &status)}</p>
            })}
        </div>
    }
}

#[derive(Clone, PartialEq, Default)]
struct Periods {
    options: Vec<(BusinessTarget, String)>,
    current: Option<BusinessPeriodView>,
    anchor: Option<String>,
    unavailable: bool,
}

#[component]
pub fn ConfirmedBusiness(
    project: Uuid,
    product: Option<Uuid>,
    query: QueryView<Vec<BusinessPeriodView>>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let catalog = queries
        .catalog
        .observe(move || cache.project_key(Some(project)));
    let products = Memo::new(move |_| {
        catalog
            .data()
            .map(|catalog| catalog.products)
            .unwrap_or_default()
    });
    let selected = RwSignal::new(None::<BusinessTarget>);
    let failure = Memo::new(move |_| query.failure());
    let loaded = Memo::new(move |_| {
        query
            .value
            .with(|record| record.as_ref().is_some_and(|record| record.data.is_some()))
    });
    let periods = Memo::new(move |_| {
        let scope = BusinessScope {
            product,
            ..Default::default()
        };
        let selected = selected.get();
        query.value.with(|record| {
            let Some(data) = record.as_ref().and_then(|record| record.data.as_ref()) else {
                return Periods::default();
            };
            let selection = scope.select(data, "", None, selected.as_ref());
            Periods {
                options: selection
                    .periods
                    .into_iter()
                    .map(|period| (period.period.context.target.clone(), option_label(period)))
                    .collect(),
                current: selection.current.cloned(),
                anchor: selection.anchor,
                unavailable: selection.unavailable,
            }
        })
    });
    let period = Memo::new(move |_| {
        periods.with(|periods| periods.current.as_ref().map(|period| period.period.clone()))
    });
    let visible = Memo::new(move |_| periods.with(|periods| periods.current.is_some()));
    (move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <p role="status">{business_text("loading")}</p> }.into_any();
        }
        view! {
            <section
                id=move || periods.with(|periods| periods.anchor.clone())
                class="flex min-w-0 flex-col gap-3 text-sm" aria-label=business_text("title")
                data-business-report-id=move || period.with(|period| period.as_ref().map(|period| period.context.target.report_id.to_string()))
                data-business-campaign-id=move || period.with(|period| period.as_ref().map(|period| period.context.target.campaign_id.to_string()))
            >
                <Show when=move || periods.with(|periods| periods.unavailable)>
                    <p role="status" class="text-status-work">{business_text("linkedUnavailable")}</p>
                </Show>
                <PeriodPicker periods selected />
                <Show when=move || visible.get()>
                    {move || periods.with(|periods| periods.current.clone()).map(|period| {
                        let attribution = &period.period.context.attribution;
                        let attribution = if attribution.is_empty() {
                            String::new()
                        } else {
                            ta("evaluation.business.attribution", &[("value", attribution)])
                        };
                        let cohort = business_text("cohort");
                        let timezone = period.period.context.time_zone.clone();
                        view! { <PeriodIdentity period /><p class="break-words text-xs text-ink-muted">{attribution}" "{cohort}" "{timezone}</p> }
                    })}
                    {move || period.get().filter(|period| product.is_none_or(|id| period.context.product_id == Some(id))).map(|period| view! { <Outcomes period /> })}
                    {move || period.get().map(|period| view! { <SoldProducts period product products=products.get() /> })}
                    <ReadOnlyEvents period products product />
                </Show>
                <Show when=move || periods.with(|periods| periods.current.is_none() && (!periods.unavailable || periods.options.is_empty()))>
                    <p class="text-sm text-ink-muted">{business_text("noFacts")}</p>
                </Show>
            </section>
        }.into_any()
    }).into_any()
}

#[component]
fn PeriodPicker(
    periods: Memo<Periods>,
    selected: RwSignal<Option<BusinessTarget>>,
) -> impl IntoView {
    view! {
        <Show when=move || periods.with(|periods| !periods.options.is_empty())>
            <label class="flex min-w-0 flex-col gap-1 text-xs">
                {business_text("period")}
                <select
                    class="rounded border border-line bg-surface px-2 py-1 text-sm min-w-0 w-full"
                    prop:value=move || periods.with(|periods| periods.current.as_ref().map(|current| period_key(&current.period.context.target)).unwrap_or_default())
                    on:change=move |event| {
                        let key = event_target_value(&event);
                        let target = periods.with(|periods| periods.options.iter().find(|(target, _)| period_key(target) == key).map(|(target, _)| target.clone()));
                        selected.set(target);
                    }
                >
                    <Show when=move || periods.with(|periods| periods.current.is_none())>
                        <option value="" disabled>{business_text("choosePeriod")}</option>
                    </Show>
                    <For each=move || periods.with(|periods| periods.options.clone())
                        key=|(target, label)| (period_key(target), label.clone())
                        children=|(target, label)| view! { <option value=period_key(&target)>{label}</option> } />
                </select>
            </label>
        </Show>
    }
}
