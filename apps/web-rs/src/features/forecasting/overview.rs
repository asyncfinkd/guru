//! The first card of Gate 5: goal, fact, forecast and one next action.

use guru_ui::{Alert, Card, Skeleton, StatusKind, StatusPill};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{FocusOptions, HtmlSelectElement, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::links::PrioritySourceLink;
use super::overview_model::{Overview, OverviewStatus, goal_unit, matching_priority, overview};
use super::page::ForecastScope;
use super::plan_context::PLAN_PICKER_ID;
use crate::features::evaluation::format::{fmt, fmt_date};
use crate::features::navigator::open_target::open_details_around;
use crate::features::starting_point::company::error_message;
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;

fn to(key: &str) -> String {
    t(&format!("forecasting.overview.{key}"))
}

const ACTION: &str = "inline-flex min-h-10 shrink-0 items-center justify-center rounded-lg bg-brand px-4 py-2 text-sm font-medium text-on-brand hover:bg-brand-hover";

fn focus_plan_picker() {
    let Some(select) = document()
        .get_element_by_id(PLAN_PICKER_ID)
        .and_then(|element| element.dyn_into::<HtmlSelectElement>().ok())
    else {
        return;
    };
    open_details_around(&select);
    let focus = FocusOptions::new();
    focus.set_prevent_scroll(true);
    let _ = select.focus_with_options(&focus);
    let scroll = ScrollIntoViewOptions::new();
    scroll.set_block(ScrollLogicalPosition::Center);
    select.scroll_into_view_with_scroll_into_view_options(&scroll);
}

fn dated(key: &str, date: chrono::NaiveDate) -> String {
    translate(
        &format!("forecasting.overview.{key}"),
        Options {
            args: &[("date", &fmt_date(Some(date)))],
            ..Default::default()
        },
    )
}

#[component]
pub fn ForecastOverview(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.company_product_key(Some(scope.project), scope.product);
    let forecast = queries.forecast.observe(key);
    let aladdin = queries.forecast_aladdin.observe(key);
    // A failed refresh replaces the shown card.
    let failure = Memo::new(move |_| forecast.failure().map(|error| error_message(&error)));
    let shown = Memo::new(move |_| {
        forecast.data().map(|data| {
            let aladdin = aladdin.data();
            let priority = aladdin
                .as_ref()
                .and_then(|aladdin| matching_priority(&data, &aladdin.forecast));
            overview(&data, priority, scope.product)
        })
    });
    let ready = Memo::new(move |_| shown.with(Option::is_some));
    (move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-48" /> }.into_any(),
        None => {
            let data = Memo::new(move |previous: Option<&Overview>| {
                shown
                    .get()
                    .or_else(|| previous.cloned())
                    .expect("mounted with data")
            });
            view! { <OverviewCard scope data /> }.into_any()
        }
    })
    .into_any()
}

/// One of «Цель», «Факт» and «Прогноз».
#[component]
fn Figure(
    label: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="min-w-0">
            <dt class="text-xs text-ink-muted">{to(label)}</dt>
            <dd class="mt-1 break-words text-lg font-semibold sm:text-2xl">
                {move || value.get()}
                {children.map(|children| children())}
            </dd>
        </div>
    }
}

#[component]
fn OverviewCard(scope: ForecastScope, data: Memo<Overview>) -> impl IntoView {
    let pill = Signal::derive(move || match data.with(|data| data.status) {
        OverviewStatus::Ready => StatusKind::Ready,
        OverviewStatus::Behind => StatusKind::Problem,
        OverviewStatus::Unknown | OverviewStatus::Limited => StatusKind::InProgress,
    });
    let object = move || scope.name.get().unwrap_or_else(|| t("forecasting.company"));
    let campaign = move || {
        data.with(|data| {
            data.campaign.as_ref().map(|(tool, name)| {
                format!(
                    " · {} · {name}",
                    t(&format!("evaluation.tools.{tool}.label"))
                )
            })
        })
    };
    let deadline = move || {
        data.with(|data| data.deadline)
            .map_or_else(|| to("noDeadline"), |date| dated("deadline", date))
    };
    let metric = move || {
        data.with(|data| data.metric).map(|metric| {
            let name = t(&format!("forecasting.goal.metric.{metric}"));
            format!(" · {name}{}", goal_unit(Some(metric)))
        })
    };
    let through = Memo::new(move |_| data.with(|data| data.through));
    let review_on = Memo::new(move |_| data.with(|data| data.review_on));
    let target = Memo::new(move |_| data.with(|data| data.target.clone()));
    // Separate text nodes because the browser shapes each on its own.
    view! {
        <Card id="summary" class_name="flex min-w-0 flex-col gap-3 p-4 sm:p-5">
            <div aria-live="polite" class="flex min-w-0 flex-col gap-2">
                <div class="flex flex-wrap items-center gap-2">
                    <h2 class="text-base font-semibold sm:text-lg">{t("forecasting.aladdin.forecastTitle")}</h2>
                    <StatusPill status=pill label=move || to(data.with(|data| data.status.as_str())) />
                </div>
                <p class="break-words text-xs text-ink-muted sm:text-sm">
                    {object}{campaign}{" "}{"·"}{" "}{deadline}{metric}
                </p>
                <dl class="grid min-w-0 grid-cols-3 gap-2 sm:gap-4">
                    <Figure label="goal" value=Signal::derive(move || data.with(|data| fmt(data.goal.as_deref()))) />
                    <Figure label="fact" value=Signal::derive(move || data.with(|data| fmt(data.fact.as_deref())))>
                        {move || through.get().map(|date| view! {
                            <span class="block text-xs font-normal text-ink-muted">{dated("through", date)}</span>
                        })}
                    </Figure>
                    <Figure label="forecast" value=Signal::derive(move || data.with(|data| fmt(data.forecast.as_deref()))) />
                </dl>
            </div>
            <div aria-live="polite"
                class="flex flex-col gap-3 border-t border-line pt-3 sm:flex-row sm:items-center sm:justify-between">
                <div class="min-w-0">
                    <p class="text-xs text-ink-muted">{to("next")}</p>
                    <p class="mt-0.5 break-words text-sm font-semibold">{move || data.with(|data| t(&data.action))}</p>
                    <p class="mt-1 text-xs text-ink-muted sm:text-sm">
                        {move || data.with(|data| data.basis.iter().map(|key| t(key)).collect::<Vec<_>>().join(" · "))}
                    </p>
                    {move || review_on.get().map(|date| view! {
                        <p class="mt-1 text-xs text-ink-muted">{dated("review", date)}</p>
                    })}
                </div>
                <Show when=move || data.with(|data| data.focus_plan_picker)
                    fallback=move || view! {
                        <PrioritySourceLink project=scope.project product=scope.product target
                            label=Signal::derive(move || data.with(|data| t(&data.open))) class=ACTION />
                    }>
                    <button type="button" class=ACTION on:click=move |_| focus_plan_picker()>
                        {move || data.with(|data| t(&data.open))}
                    </button>
                </Show>
            </div>
        </Card>
    }
}
