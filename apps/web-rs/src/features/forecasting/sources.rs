//! «Источники» (docs/domain/02-gates-3-5.md «Источники»): the methodology links,
//! then every source the page links to, once each, with its gate.

use guru_ui::{Alert, Card};
use leptos::prelude::*;

use super::links::{LINK, TargetLink};
use super::page::ForecastScope;
use super::targets::{SourceRow, forecast_sources};
use crate::features::starting_point::company::error_message;
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;

fn ts(key: &str) -> String {
    t(&format!("forecasting.sources.{key}"))
}

fn origin(gate: Option<u8>) -> String {
    match gate {
        None => t("forecasting.inputs.passportLink"),
        Some(gate) => translate(
            "gates.number",
            Options {
                args: &[("n", &gate.to_string())],
                ..Default::default()
            },
        ),
    }
}

#[component]
pub fn ForecastSources(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.company_product_key(Some(scope.project), scope.product);
    let forecast = queries.forecast.observe(key);
    let funnel = queries.forecast_funnel.observe(key);
    let aladdin = queries.forecast_aladdin.observe(key);
    let rows = Memo::new(move |_| {
        let planned = forecast.data().is_some_and(|data| data.timing.planned);
        let stages = funnel.data().map(|data| data.stages).unwrap_or_default();
        forecast_sources(
            scope.product.is_some(),
            planned,
            &stages,
            aladdin.data().as_ref(),
        )
    });
    // A link keeps its place in the page while only its name changes.
    let row = move |SourceRow {
                        label,
                        gate,
                        target,
                    }: SourceRow| {
        let own = target.clone();
        let label = Memo::new(move |previous: Option<&String>| {
            let named = rows.with(|rows| {
                let row = rows.iter().find(|row| row.target == own)?;
                Some(row.label.clone())
            });
            named
                .or_else(|| previous.cloned())
                .unwrap_or_else(|| label.clone())
        });
        view! {
            <li class="flex flex-wrap gap-2">
                <TargetLink project=scope.project target=Signal::stored(target)
                    label=Signal::derive(move || t(&format!("forecasting.{}", label.get()))) />
                <span class="text-ink-muted">{origin(gate)}</span>
            </li>
        }
    };
    view! {
        <Card id="sources-panel" class_name="flex flex-col gap-3 p-6">
            <h2 class="text-lg font-semibold">{ts("title")}</h2>
            <p class="flex flex-wrap gap-x-3 text-sm">
                <a class=LINK href=ts("aladdinUrl") target="_blank" rel="noopener noreferrer">{ts("aladdin")}</a>
                <span aria-hidden="true">"·"</span>
                <a class=LINK href=ts("yandexUrl") target="_blank" rel="noopener noreferrer">{ts("yandex")}</a>
            </p>
            <ul class="flex flex-col gap-1 text-sm">
                <For each=move || rows.get() key=|row| row.target.href(guru_contracts::Uuid::nil()) children=row />
            </ul>
            <p class="text-xs text-ink-muted">{ts("model")}</p>
        </Card>
    }
    .into_any()
}
