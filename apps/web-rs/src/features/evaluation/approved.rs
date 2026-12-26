//! «Утверждённый план» for a report and its linked campaign.

use guru_contracts::{
    EvalApprovedComparison, EvalImportMetric, EvalPlanLinkInput, EvaluationTool, Uuid,
};
use guru_ui::{Alert, use_controlled_select};
use leptos::html;
use leptos::leptos_dom::helpers::event_target_value;
use leptos::prelude::*;

use super::format::{fmt, fmt_date, fmt_date_time, percent};
use super::plan_fact::columns;
use crate::features::starting_point::company::error_message;
use crate::features::traffic::latest;
use crate::i18n::{t, ta};
use crate::queries::{ApprovedComparisonsKey, ApprovedComparisonsParams, use_api_queries};

fn tr(key: &str) -> String {
    t(&format!("evaluation.approved.{key}"))
}

fn row_key(row: &EvalApprovedComparison) -> String {
    let own = row.product_id.map_or_else(
        || row.page_key.clone().unwrap_or_default(),
        |id| id.to_string(),
    );
    format!(
        "{}:{own}:{}:{}:{}",
        row.campaign_id, row.period_start, row.period_end, row.landing_url
    )
}

#[component]
pub fn ApprovedComparisons(
    project: Uuid,
    product: Option<Uuid>,
    placement: EvaluationTool,
    #[prop(optional)] report: Option<Uuid>,
    #[prop(optional)] link: bool,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return view! { <Alert>{t("errors.generic")}</Alert> }.into_any();
    };
    let cache = queries.cache;
    let key = move || {
        Some(ApprovedComparisonsKey {
            scope: cache.company_product_key(Some(project), product)?,
            params: ApprovedComparisonsParams {
                placement,
                company_only: product.is_none(),
                version: None,
                report,
            },
        })
    };
    let query = queries.approved_comparisons.observe(key);
    let ready = Memo::new(move |_| query.data().is_some_and(|rows| !rows.is_empty()));
    let failure = Memo::new(move |_| query.failure().map(|error| error_message(&error)));
    let queries = StoredValue::new_local(queries);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let confirm = Callback::new(move |(campaign, version, remove)| {
        let queries = queries.get_value();
        busy.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let input = EvalPlanLinkInput {
                approved_version_id: Some(version),
                campaign_id: campaign,
                plan_key: None,
                remove_approved: Some(remove),
                tool: placement,
            };
            match queries
                .api()
                .set_evaluation_plan_link(project, &input)
                .await
            {
                Ok(()) => {
                    if let Some(key) = key() {
                        queries.approved_plan_linked(key.scope.project);
                        queries.approved_comparisons.fetch(key).await;
                    }
                }
                Err(_) => {
                    // The React plan-link handler shows the localized generic failure.
                    error.try_set(Some(t("errors.generic")));
                }
            }
            busy.try_set(false);
        });
    });
    (move || {
        if query.is_pending() {
            return view! { <p role="status">{tr("loading")}</p> }.into_any();
        }
        if let Some(message) = failure.get() {
            return view! { <Alert>{message}</Alert> }.into_any();
        }
        if !ready.get() {
            return view! { <p class="text-xs text-ink-muted">{tr("noPage")}</p> }.into_any();
        }
        view! {
            <div class="flex flex-col gap-2" data-approved-comparisons="true">
                <h5 class="text-sm font-medium">{tr("title")}</h5>
                <For each=move || query.data().unwrap_or_default() key=row_key
                    children=move |row| {
                        let key = row_key(&row);
                        let row = latest(move || query.data()?.into_iter().find(|row| row_key(row) == key));
                        view! { <ComparisonRow row link busy confirm /> }
                    }
                />
                {move || error.get().map(|message| view! { <Alert>{message}</Alert> })}
            </div>
        }.into_any()
    }).into_any()
}

#[component]
fn ComparisonRow(
    row: Memo<EvalApprovedComparison>,
    link: bool,
    busy: RwSignal<bool>,
    confirm: Callback<(Uuid, Uuid, bool)>,
) -> impl IntoView {
    let select = NodeRef::<html::Select>::new();
    let value = move || {
        row.with(|row| {
            row.linked_version_id
                .map(|id| id.to_string())
                .unwrap_or_default()
        })
    };
    if link {
        use_controlled_select(select, value.into());
    }
    let has_versions = Memo::new(move |_| row.with(|row| !row.versions.is_empty()));
    let change = move |event| {
        let next = event_target_value(&event);
        if let Some(select) = select.get_untracked() {
            select.set_value(&row.with_untracked(|row| {
                row.linked_version_id
                    .map(|id| id.to_string())
                    .unwrap_or_default()
            }));
        }
        row.with_untracked(|row| {
            if let Some(version) = next.parse().ok().or(row.linked_version_id) {
                confirm.run((row.campaign_id, version, next.is_empty()));
            }
        });
    };
    view! {
        <section class="flex flex-col gap-1 rounded-md border border-line p-2 text-xs">
            <strong>
                {move || row.with(|row| if row.campaign_name.is_empty() {
                    row.external_id.clone()
                } else {
                    row.campaign_name.clone()
                })}
                {" · "}{move || row.with(|row| row.account_id.clone())}
                {" · №"}{" "}{move || row.with(|row| row.external_id.clone())}
            </strong>
            <span class="text-ink-muted">
                {move || row.with(|row| fmt_date(Some(row.period_start)))}{" — "}
                {move || row.with(|row| fmt_date(Some(row.period_end)))}{" ·"}{" "}
                {move || row.with(|row| row.landing_url.clone())}
            </span>
            {if link {
                view! {
                    <Show when=move || has_versions.get()
                        fallback=|| view! { <p class="text-ink-muted">{tr("noVersion")}</p> }>
                        <label class="flex flex-col gap-1">
                            {tr("version")}
                            <select node_ref=select disabled=move || busy.get() on:change=change
                                class="w-full rounded-md border border-line bg-surface px-2 py-1 text-xs">
                                <option value="">{tr("unlinked")}</option>
                                {move || row.with(|row| row.versions.iter().map(|version| view! {
                                    <option value=version.id.to_string()>{ta(
                                        "evaluation.approved.approvedOn",
                                        &[("date", &fmt_date_time(&version.approved_at))]
                                    )}</option>
                                }).collect_view())}
                            </select>
                        </label>
                    </Show>
                }.into_any()
            } else {
                view! {
                    {move || row.with(|row| row.source.as_ref().map(|source| view! {
                        <p class="text-ink-muted">{source.clone()}</p>
                    }))}
                    {move || row.with(comparison_table)}
                }.into_any()
            }}
        </section>
    }
}

fn comparison_table(row: &EvalApprovedComparison) -> impl IntoView + use<> {
    let rows = row
        .metrics
        .iter()
        .map(|value| {
            let name = t(&format!(
                "evaluation.active.metrics.{}",
                value.metric.as_str()
            ));
            let mut fact = fmt(value.fact.as_deref());
            if value.metric == EvalImportMetric::Spend && value.fact.is_some() {
                fact.push(' ');
                fact.push_str(&row.currency);
            }
            let deviation = match value.reason {
            Some(reason) => view! {
                <span class="text-ink-muted">{tr(&format!("reasons.{}", reason.as_str()))}</span>
            }.into_any(),
            None => {
                let mut absolute = fmt(value.absolute.as_deref());
                if let Some(relative) = percent(value.relative.as_deref()) {
                    absolute.push_str(&format!(" ({} %)", fmt(Some(&relative))));
                }
                absolute.into_any()
            }
        };
            view! {
                <tr class="border-t border-line">
                    <th scope="row" class="px-2 py-1 font-normal">{name}</th>
                    <td class="px-2 py-1">{fmt(value.plan.as_deref())}</td>
                    <td class="px-2 py-1">{fact}</td>
                    <td class="px-2 py-1">{deviation}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="overflow-x-auto">
            <table class="w-full text-left text-xs">
                <thead><tr>{columns().into_iter().map(|column| view! {
                    <th scope="col" class="px-2 py-1">{column}</th>
                }).collect_view()}</tr></thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}
