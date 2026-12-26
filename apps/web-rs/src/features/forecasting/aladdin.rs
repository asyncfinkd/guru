//! «Прогноз Aladdin» and «Рекомендации Aladdin» with «После корректировок ·
//! совместная модель» (docs/domain/02-gates-3-5.md «Прогноз и рекомендации
//! Aladdin · Компания», «Прогноз · Продукт/Услуга»). Port of
//! `CompanyAladdinParts` in `company-aladdin.tsx`.

use guru_contracts::{
    AdjustedStatus, AladdinConfirmInput, CompanyAladdin, CurrentForecast, GateSlug,
    QueryLandingStatus,
};
use guru_ui::{Alert, Skeleton, StatusKind, StatusPill};
use leptos::{html, prelude::*};
use leptos_router::components::A;

use super::adjusted::{format_change, format_value};
use super::aladdin_text::{basis, missing_text};
use super::current_forecast::CurrentForecastDetails;
use super::links::TargetLink;
use super::overview_model::evaluated_priority;
use super::page::ForecastScope;
use super::priority_card::PriorityDetails;
use super::targets::{Target, rec_name_key, rec_target};
use crate::features::evaluation::links::webmaster_query_hash;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::service::latest;
use crate::i18n::t;
use crate::queries::{CompanyProductKey, use_api_queries};

fn tl(key: &str) -> String {
    t(&format!("forecasting.aladdin.{key}"))
}

pub(super) fn restore_focus_after_refusal(save: Save) -> (NodeRef<html::Button>, impl Fn() + Copy) {
    let button = NodeRef::<html::Button>::new();
    let was_focused = StoredValue::new(false);
    let remember =
        move || {
            was_focused.set_value(button.get_untracked().is_some_and(|button| {
                document().active_element().as_ref() == Some(button.as_ref())
            }));
        };
    Effect::new(move |_| {
        if save.error.with(Option::is_some)
            && was_focused.get_value()
            && document()
                .active_element()
                .is_some_and(|element| element.tag_name() == "BODY")
            && let Some(button) = button.get_untracked()
        {
            // Disabling a focused button during the request moves focus to the body.
            // If the request fails, return focus so the user can retry in place.
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = button.focus_with_options(&options);
        }
    });
    (button, remember)
}

/// «Подтвердить» (`body`) or «Сброс подтверждений».
pub fn confirm_or_reset(scope: ForecastScope, save: Save, body: Option<AladdinConfirmInput>) {
    let Some(ready) = save.prepare() else { return };
    let (project, product) = (scope.project, scope.product);
    ready.send_then(
        async move |api| match (product, body) {
            (Some(product), Some(body)) => {
                api.confirm_product_recommendation(project, product, &body)
                    .await
            }
            (Some(product), None) => api.reset_product_confirmations(project, product).await,
            (None, Some(body)) => api.confirm_company_recommendation(project, &body).await,
            (None, None) => api.reset_company_confirmations(project).await,
        },
        async move |queries, project, next| {
            let key = CompanyProductKey {
                project,
                product_id: product,
            };
            queries.forecast_aladdin_saved(key, next);
        },
        || (),
    );
}

#[component]
pub fn CompanyAladdinParts(
    scope: ForecastScope,
    current: Memo<Option<CurrentForecast>>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .forecast_aladdin
        .observe(move || cache.company_product_key(Some(scope.project), scope.product));
    let failure = Memo::new(move |_| query.failure().map(|error| error_message(&error)));
    let shown = Memo::new(move |_| query.data());
    let ready = Memo::new(move |_| shown.with(Option::is_some));
    // The answer of a reset belongs to the block, also while it shows an error.
    let reset = Save::new(scope.project);
    (move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-40" /> }.into_any(),
        None => {
            let data = latest(move || shown.get());
            view! {
                <Forecast scope current data />
                <Recommendations scope data reset />
            }
            .into_any()
        }
    })
    .into_any()
}

#[component]
fn Forecast(
    scope: ForecastScope,
    current: Memo<Option<CurrentForecast>>,
    data: Memo<CompanyAladdin>,
) -> impl IntoView {
    let planned = Memo::new(move |_| current.with(Option::is_some));
    let note = move || {
        data.with(|data| {
            let next = data.forecast.next.as_ref();
            let next = data.recommendations.iter().find(|r| Some(&r.id) == next);
            let texts = [
                missing_text(&data.forecast.missing),
                next.map(|next| basis(&next.kind)).unwrap_or_default(),
            ];
            texts
                .into_iter()
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
    };
    let priority = Memo::new(move |_| {
        data.with(|data| {
            current.with(|current| evaluated_priority(current.as_ref(), &data.forecast).cloned())
        })
    });
    let recommended = Memo::new(move |_| priority.with(Option::is_some));
    view! {
        <div id="forecast-evidence" class="flex flex-col gap-3">
            <h2 class="text-lg font-semibold">{t("forecasting.overview.evidence")}</h2>
            <div class="flex flex-col gap-3">
                <p class="text-sm text-ink-muted">
                    {tl("probability")}{": "}{tl("noProbability")}{" ·"}{" "}{tl("noSample")}
                </p>
                <Show when=move || planned.get()
                    fallback=move || view! { <p class="text-sm text-ink-muted">{note}</p> }>
                    <CurrentForecastDetails scope current=latest(move || current.get()) />
                </Show>
            </div>
            <Show when=move || recommended.get()>
                <PriorityDetails scope current priority=latest(move || priority.get()) />
            </Show>
        </div>
    }
}

#[component]
fn Recommendations(scope: ForecastScope, data: Memo<CompanyAladdin>, reset: Save) -> impl IntoView {
    let (reset_button, remember_focus) = restore_focus_after_refusal(reset);
    let own = scope.product.is_some();
    let command = Memo::new(move |_| {
        data.with(|data| {
            let named = |id: &String| {
                let items = data.recommendations.iter().filter(move |r| r.id == *id);
                items.map(|r| r.kind.clone()).collect::<Vec<_>>()
            };
            data.command.iter().flat_map(named).collect::<Vec<_>>()
        })
    });
    let link = move |kind: &_| {
        let label = t(&format!("forecasting.{}", rec_name_key(kind)));
        view! {
            <TargetLink project=scope.project target=Signal::stored(rec_target(kind, own))
                label=Signal::stored(label) />
        }
    };
    let list = move || {
        command.with(|command| {
            let items = command.iter().enumerate().map(|(i, kind)| {
                view! { <span>{(i > 0).then_some(" · ")}{link(kind)}</span> }
            });
            (!command.is_empty()).then(|| view! { <p class="text-sm">{items.collect_view()}</p> })
        })
    };
    let after = Memo::new(move |_| {
        data.with(|data| {
            (
                data.after.status,
                data.after.unit,
                data.after.value,
                data.after.change.clone(),
            )
        })
    });
    let next = Memo::new(move |_| {
        data.with(|data| {
            let next = data.forecast.next.as_ref();
            let item = data.recommendations.iter().find(|r| Some(&r.id) == next);
            item.map(|item| item.kind.clone())
        })
    });
    let metric = move || {
        data.with(|data| data.forecast.metric).map_or_else(
            || tl("kpi"),
            |metric| t(&format!("forecasting.goal.metric.{}", metric.as_str())),
        )
    };
    let status = Signal::derive(move || match after.get().0 {
        AdjustedStatus::Below => StatusKind::Problem,
        _ => StatusKind::InProgress,
    });
    view! {
        <div id="command-recommendations" class="flex flex-col gap-3">
            <div class="flex flex-wrap items-center gap-3">
                <h2 class="text-lg font-semibold">{tl("recommendationsTitle")}</h2>
                <button type="button" node_ref=reset_button disabled=move || reset.pending.get()
                    on:click=move |_| {
                        remember_focus();
                        confirm_or_reset(scope, reset, None);
                    }
                    class="rounded-lg border border-line bg-surface px-3 py-1 text-sm">
                    {tl("reset")}
                </button>
            </div>
            {move || reset.error.get().map(|error| view! {
                <span class="text-xs text-status-problem">{error_message(&error)}</span>
            })}
            {list}
            <OrganicLandings scope />
            <div class="rounded-lg border border-line px-4 py-3">
                <div aria-live="polite" class="flex flex-col gap-3">
                    <span class="text-sm font-medium text-ink-muted">{tl("afterTitle")}</span>
                    <div>
                        <StatusPill status
                            label=move || tl(&format!("afterStatus.{}", after.get().0.as_str())) />
                    </div>
                    <div class="flex flex-wrap gap-8 text-sm">
                        <div class="flex flex-col">
                            <small class="text-ink-muted">{metric}</small>
                            <b>{move || {
                                let (_, unit, value, _) = after.get();
                                format_value(value, unit, &tl("value"))
                            }}</b>
                        </div>
                        <div class="flex flex-col">
                            <small class="text-ink-muted">{tl("probability")}</small>
                            <b>{tl("noProbability")}</b>
                            <small class="text-ink-muted">{tl("noSample")}</small>
                        </div>
                    </div>
                    <p class="text-sm text-ink-muted">
                        {move || {
                            let (_, unit, value, change) = after.get();
                            if value.is_some() {
                                return format_change(&change, unit).into_any();
                            }
                            let next = move || next.with(|next| next.as_ref().map(link));
                            view! { {tl("afterNote")}{" "}{next} }.into_any()
                        }}
                    </p>
                </div>
            </div>
        </div>
    }
}

/// Queries that lead to another page than the one chosen for them.
#[component]
fn OrganicLandings(scope: ForecastScope) -> impl IntoView {
    let queries = use_api_queries().ok()?;
    let cache = queries.cache;
    let query = queries
        .evaluation_data
        .observe(move || cache.company_product_key(Some(scope.project), scope.product));
    let rows = Memo::new(move |_| {
        let Some(data) = query.data() else {
            return vec![];
        };
        let mut rows = vec![];
        for page in &data.webmaster_landings {
            for row in &page.queries {
                let relevant = row
                    .target
                    .as_ref()
                    .is_none_or(|target| !target.not_relevant);
                let other = matches!(
                    row.status,
                    QueryLandingStatus::OtherPage | QueryLandingStatus::SeveralPages
                );
                if !(relevant && other) {
                    continue;
                }
                let shown = row
                    .urls
                    .iter()
                    .filter(|url| url.current.totals.impressions > 0);
                let urls: Vec<_> = shown.map(|url| url.url.clone()).collect();
                let hash = webmaster_query_hash(scope.product, &page.key, &row.key);
                rows.push((hash, row.phrase.clone(), urls.join(", ")));
            }
        }
        rows
    });
    let listed = Memo::new(move |_| rows.with(|rows| !rows.is_empty()));
    let text = |key: &str, args: &[(&str, &str)]| {
        ta(&format!("evaluation.webmasterLanding.queries.{key}"), args)
    };
    Some(view! {
        <Show when=move || listed.get()>
            <ul class="flex flex-col gap-2">
                <For each=move || rows.get() key=|row| row.clone() let:row>
                    <li class="rounded-lg border border-line p-3 text-sm">
                        <p>{text("recommendation", &[("phrase", &row.1), ("urls", &row.2)])}</p>
                        <A href=Target::at(GateSlug::Evaluation, row.0.clone()).href(scope.project)
                            attr:class="font-medium text-brand underline underline-offset-2">
                            {text("openFact", &[])}
                        </A>
                    </li>
                </For>
            </ul>
        </Show>
    })
}
