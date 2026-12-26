//! «Рекомендации Aladdin» and «После корректировок · Изменение» of one 5A
//! stage. Port of `StageAladdin` in `company-aladdin.tsx`.

use guru_contracts::{
    AdjustedChange, AdjustedRow, AdjustedUnit, AladdinConfirmInput, AladdinItem, FunnelMetric,
    FunnelStageKey,
};
use guru_ui::{Skeleton, StatusKind, StatusPill};
use leptos::prelude::*;

use super::adjusted::{format_change, format_value};
use super::aladdin::{confirm_or_reset, restore_focus_after_refusal};
use super::aladdin_text::{action, basis, effect};
use super::links::TargetLink;
use super::page::ForecastScope;
use super::targets::{metric_target, rec_name_key, rec_target};
use crate::features::starting_point::company::error_message;
use crate::features::traffic::save::Save;
use crate::features::traffic::service::latest;
use crate::i18n::t;
use crate::queries::use_api_queries;

fn tl(key: &str) -> String {
    t(&format!("forecasting.aladdin.{key}"))
}

/// The measured rows; without them every metric of the stage is unknown.
#[derive(Clone, PartialEq)]
struct Rail {
    rows: Vec<AdjustedRow>,
    missing: bool,
}

#[component]
pub fn StageAladdin(
    scope: ForecastScope,
    stage: FunnelStageKey,
    metrics: Memo<Vec<FunnelMetric>>,
) -> impl IntoView {
    let queries = use_api_queries().ok()?;
    let cache = queries.cache;
    let own = scope.product.is_some();
    let query = queries
        .forecast_aladdin
        .observe(move || cache.company_product_key(Some(scope.project), scope.product));
    let data = Memo::new(move |_| query.data());
    let pending = Memo::new(move |_| query.is_pending());
    let items = Memo::new(move |_| {
        data.with(|data| {
            let all = data.iter().flat_map(|data| &data.recommendations);
            all.filter(|item| item.stage == stage)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let ids =
        move || items.with(|items| items.iter().map(|item| item.id.clone()).collect::<Vec<_>>());
    let none = Memo::new(move |_| items.with(Vec::is_empty));
    let rail = Memo::new(move |_| {
        let measured = data.with(|data| {
            let stages = data.as_ref().map(|data| &data.after.stages)?;
            let own = stages.iter().find(|row| row.stage == stage)?;
            Some(Rail {
                rows: own.rows.clone(),
                missing: own.missing,
            })
        });
        measured.unwrap_or_else(|| Rail {
            rows: metrics.with(|metrics| {
                let unknown = metrics.iter().map(|metric| AdjustedRow {
                    change: AdjustedChange::Unknown,
                    metric: *metric,
                    unit: AdjustedUnit::Count,
                    value: None,
                });
                unknown.collect()
            }),
            missing: true,
        })
    });
    let missing = Memo::new(move |_| rail.with(|rail| rail.missing));
    let list = move || {
        view! {
            <Show when=move || !none.get()
                fallback=|| view! { <p class="text-sm text-ink-muted">{tl("none")}</p> }>
                <ul class="flex flex-col gap-2">
                    <For each=ids key=|id| id.clone() let:id>
                        <Recommendation scope item=latest(move || {
                            items.with(|items| items.iter().find(|item| item.id == id).cloned())
                        }) />
                    </For>
                </ul>
            </Show>
        }
    };
    Some(view! {
        <div class="flex flex-col gap-2">
            <h4 class="text-sm font-semibold">{tl("recommendationsTitle")}</h4>
            <div class="grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]">
                <Show when=move || !pending.get() fallback=|| view! { <Skeleton class_name="h-16" /> }>
                    {list()}
                </Show>
                <div class="flex flex-col gap-2 rounded-lg border border-line p-3">
                    <div class="flex justify-between text-xs font-medium text-ink-muted">
                        <span>{tl("after")}</span>
                        <span>{tl("change")}</span>
                    </div>
                    <dl class="flex flex-col gap-1 text-sm">
                        {move || rail.with(|rail| rail.rows.iter().map(adjusted_row).collect_view())}
                    </dl>
                    <Show when=move || missing.get()>
                        <p class="text-xs text-ink-muted">
                            {tl("afterNeed")}{" "}
                            <TargetLink project=scope.project
                                target=Signal::stored(metric_target(stage, own))
                                label=Signal::stored(t("forecasting.funnel.openSource")) />
                        </p>
                    </Show>
                </div>
            </div>
        </div>
    })
}

fn adjusted_row(row: &AdjustedRow) -> impl IntoView + use<> {
    view! {
        <div class="flex justify-between gap-3">
            <dt>{t(&format!("forecasting.funnel.metric.{}", row.metric.as_str()))}</dt>
            <dd class="flex gap-3 text-ink-muted">
                <span>{format_value(row.value, row.unit, &tl("value"))}</span>
                <span>{format_change(&row.change, row.unit)}</span>
            </dd>
        </div>
    }
}

#[component]
fn Recommendation(scope: ForecastScope, item: Memo<AladdinItem>) -> impl IntoView {
    let confirm = Save::new(scope.project);
    let (confirm_button, remember_focus) = restore_focus_after_refusal(confirm);
    let own = scope.product.is_some();
    let kind = Memo::new(move |_| item.with(|item| item.kind.clone()));
    let confirmed = Memo::new(move |_| item.with(|item| item.confirmed));
    let locked = Memo::new(move |_| item.with(|item| !item.can_confirm));
    let object = move || {
        let name = scope.name.get();
        name.unwrap_or_else(|| tl("companyScope"))
    };
    let send = move |_| {
        remember_focus();
        let id = item.with_untracked(|item| item.id.clone());
        let body = AladdinConfirmInput {
            id,
            iteration_id: None,
        };
        confirm_or_reset(scope, confirm, Some(body));
    };
    view! {
        <li class="flex flex-col gap-1 rounded-lg border border-line p-3 text-sm">
            <span class="flex flex-wrap items-center gap-2">
                <b>{move || kind.with(|kind| t(&format!("forecasting.{}", rec_name_key(kind))))}</b>
                <StatusPill status=StatusKind::InProgress label=tl("check") />
            </span>
            <span>{move || kind.with(|kind| action(kind, &object()))}</span>
            <span class="text-ink-muted">{move || kind.with(basis)}</span>
            <span class="text-ink-muted">{move || kind.with(effect)}</span>
            <span class="flex flex-wrap items-center gap-3">
                <TargetLink project=scope.project
                    target=Signal::derive(move || kind.with(|kind| rec_target(kind, own)))
                    label=Signal::stored(tl("openSource")) />
                <button type="button" node_ref=confirm_button aria-pressed=move || confirmed.get().to_string()
                    disabled=move || locked.get() || confirm.pending.get() on:click=send
                    class="rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-60">
                    {move || tl(if confirmed.get() { "confirmed" } else { "confirm" })}
                </button>
            </span>
            {move || confirm.error.get().map(|error| view! {
                <span class="text-xs text-status-problem">{error_message(&error)}</span>
            })}
        </li>
    }
}
