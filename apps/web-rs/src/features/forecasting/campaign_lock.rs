//! Fixes the forecast of an approved campaign before its launch. Port of
//! `CampaignForecastCapture` in `campaign-forecast-lock.tsx`.

use guru_contracts::{
    CampaignForecastCandidate, CampaignForecastInput, CampaignForecasts, ForecastCampaignBinding,
    Uuid,
};
use guru_ui::{Alert, Skeleton, use_controlled_select};
use leptos::{html, prelude::*};

use super::history::{CampaignSnapshot, lock};
use super::page::ForecastScope;
use crate::features::evaluation::format::fmt_date_time;
use crate::features::starting_point::company::error_message;
use crate::features::traffic::save::Save;
use crate::features::traffic::service::latest;
use crate::queries::{CampaignForecastKey, CompanyProductKey, use_api_queries};

#[component]
pub fn CampaignForecastCapture(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let picked = RwSignal::new(None::<Uuid>);
    let query = queries.campaign_forecasts.observe(move || {
        let key = cache.company_product_key(Some(scope.project), scope.product)?;
        Some(CampaignForecastKey {
            scope: key,
            params: picked.get(),
        })
    });
    let save = Save::new(scope.project);
    let failure = Memo::new(move |_| query.failure().map(|error| error_message(&error)));
    let shown = Memo::new(move |_| query.data());
    let ready = Memo::new(move |_| shown.with(Option::is_some));
    (move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-16" /> }.into_any(),
        None => {
            let data = latest(move || shown.get());
            view! { <Capture scope data picked save /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn Capture(
    scope: ForecastScope,
    data: Memo<CampaignForecasts>,
    picked: RwSignal<Option<Uuid>>,
    save: Save,
) -> impl IntoView {
    let campaigns = Memo::new(move |_| data.with(|data| data.campaigns.clone()));
    let choice = Memo::new(move |_| {
        campaigns.with(|campaigns| match campaigns.len() {
            0 => false,
            1 => picked.get().is_some(),
            _ => true,
        })
    });
    let block = Memo::new(move |_| data.with(|data| data.block));
    let candidate = Memo::new(move |_| data.with(|data| data.candidate.clone()));
    // The forecast that is already fixed for the same plan and campaign.
    let saved = Memo::new(move |_| {
        data.with(|data| {
            let shown = &data.candidate.as_ref()?.snapshot;
            let mut locks = data.locks.iter();
            let own = locks.find(|row| {
                (row.snapshot.plan_id, row.snapshot.campaign_id)
                    == (shown.plan_id, shown.campaign_id)
            });
            own.cloned()
        })
    });
    let proposed = Memo::new(move |_| candidate.with(Option::is_some));
    let snapshot = Memo::new(move |_| {
        let own = saved.with(|saved| saved.as_ref().map(|row| row.snapshot.clone()));
        own.or_else(|| candidate.with(|next| next.as_ref().map(|next| next.snapshot.clone())))
    });
    let fixed = Memo::new(move |_| saved.with(|saved| saved.as_ref().map(|row| row.locked_at)));
    let send = move |_| {
        if let Some(candidate) = candidate.get_untracked() {
            fix(scope, save, picked, candidate);
        }
    };
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line p-3 text-sm">
            <h3 class="font-semibold">{lock("title", &[])}</h3>
            <Show when=move || choice.get()>
                <CampaignChoice campaigns picked />
            </Show>
            {move || block.get().map(|block| view! {
                <p class="text-ink-muted">{lock(&format!("block.{}", block.as_str()), &[])}</p>
            })}
            <Show when=move || proposed.get()>
                <div class="flex flex-col gap-2">
                    {move || snapshot.get().map(|snapshot| view! { <CampaignSnapshot snapshot scope /> })}
                    {move || match fixed.get() {
                        Some(time) => {
                            let text = lock("savedAt", &[("date", &fmt_date_time(&time))]);
                            view! { <p>{text}</p> }.into_any()
                        }
                        None => view! {
                            <button type="button" disabled=move || save.pending.get() on:click=send
                                class="self-start rounded-lg border border-line px-3 py-1 disabled:opacity-60">
                                {lock("save", &[])}
                            </button>
                        }.into_any(),
                    }}
                </div>
            </Show>
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        </section>
    }
}

/// As in React, the save stays pending until the shown locks have come.
fn fix(
    scope: ForecastScope,
    save: Save,
    picked: RwSignal<Option<Uuid>>,
    candidate: CampaignForecastCandidate,
) {
    let Some(ready) = save.prepare() else { return };
    let (project, product) = (scope.project, scope.product);
    let body = CampaignForecastInput {
        campaign_id: candidate.snapshot.campaign_id,
        plan_id: candidate.snapshot.plan_id,
        revision: candidate.revision,
    };
    ready.send_then(
        async move |api| {
            api.lock_campaign_forecast(project, product, None, &body)
                .await
        },
        async move |queries, project, _| {
            let scope = CompanyProductKey {
                project,
                product_id: product,
            };
            queries.campaign_forecast_locked(scope);
            // Without its page, nothing shows the locks.
            if let Some(params) = picked.try_get_untracked() {
                queries
                    .campaign_forecasts
                    .fetch(CampaignForecastKey { scope, params })
                    .await;
            }
        },
        || (),
    );
}

#[component]
fn CampaignChoice(
    campaigns: Memo<Vec<ForecastCampaignBinding>>,
    picked: RwSignal<Option<Uuid>>,
) -> impl IntoView {
    let select = NodeRef::<html::Select>::new();
    let value = move || {
        let known = picked.get().filter(|picked| {
            campaigns.with(|campaigns| campaigns.iter().any(|row| row.id == *picked))
        });
        known.map(|id| id.to_string()).unwrap_or_default()
    };
    use_controlled_select(select, value.into());
    view! {
        <label class="flex flex-col gap-1 self-start">
            {lock("campaign", &[])}
            <select node_ref=select
                class="max-w-full rounded-lg border border-line bg-surface px-2 py-1"
                on:change=move |event| picked.set(event_target_value(&event).parse().ok())>
                <option value="">{lock("choose", &[])}</option>
                {move || campaigns.get().into_iter().map(|campaign| view! {
                    <option value=campaign.id.to_string()>
                        {campaign.name}{" · № "}{campaign.external_id}
                    </option>
                }).collect_view()}
            </select>
        </label>
    }
}
