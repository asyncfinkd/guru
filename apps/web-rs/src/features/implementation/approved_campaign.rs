//! «Кампания Gate 4 для сравнения»: the registry campaign that an approved
//! version is compared with. Port of `ApprovedCampaignLink` in
//! `evaluation/approved-comparison.tsx`.

use guru_contracts::{EvalPlanLinkInput, EvaluationTool, Uuid};
use guru_ui::{Alert, Disclosure, use_controlled_select};
use leptos::{html, prelude::*};

use crate::features::starting_point::company::error_message;
use crate::features::traffic::save::Save;
use crate::i18n::t;
use crate::queries::{ApprovedComparisonsParams, CompanyProductKey, FeatureKey, use_api_queries};

const K: &str = "evaluation.approved";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// A campaign that can be tied to the version.
#[derive(Clone, PartialEq)]
struct Campaign {
    id: Uuid,
    name: String,
    account: String,
    number: String,
}

#[component]
pub fn ApprovedCampaign(
    project: Uuid,
    #[prop(into)] product: Signal<Uuid>,
    placement: EvaluationTool,
    #[prop(into)] version: Signal<Uuid>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let body = move || {
        open.get()
            .then(|| view! { <Campaigns project product placement version /> })
    };
    view! {
        <Disclosure preference="approved-comparison:ApprovedCampaignLink" class_name="rounded border border-line p-2"
            on_toggle=Callback::new(move |next| open.set(next))>
            <summary class="cursor-pointer font-medium">{tk("campaign")}</summary>
            {body}
        </Disclosure>
    }
}

#[component]
fn Campaigns(
    project: Uuid,
    product: Signal<Uuid>,
    placement: EvaluationTool,
    version: Signal<Uuid>,
) -> impl IntoView {
    let queries = use_api_queries().ok()?;
    let cache = queries.cache;
    let query = queries.approved_comparisons.observe(move || {
        Some(FeatureKey {
            scope: CompanyProductKey {
                project: cache.project_key(Some(project))?,
                product_id: Some(product.get()),
            },
            params: ApprovedComparisonsParams {
                placement,
                company_only: false,
                version: Some(version.get()),
                report: None,
            },
        })
    });
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.failure());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let rows = Memo::new(move |_| {
        let rows = data.get().unwrap_or_default().into_iter();
        let rows = rows.map(|row| Campaign {
            id: row.campaign_id,
            name: if row.campaign_name.is_empty() {
                row.external_id.clone()
            } else {
                row.campaign_name
            },
            account: row.account_id,
            number: row.external_id,
        });
        rows.collect::<Vec<_>>()
    });
    let selected = Memo::new(move |_| {
        let version = version.get();
        data.with(|rows| {
            let mut rows = rows.iter().flatten();
            let row = rows.find(|row| row.linked_version_id == Some(version));
            row.map(|row| row.campaign_id)
        })
    });
    let save = Save::new(project);
    let node = NodeRef::<html::Select>::new();
    let value = move || selected.get().map(|id| id.to_string()).unwrap_or_default();
    use_controlled_select(node, value.into());
    let pick = move |event| {
        let picked = event_target_value(&event).parse::<Uuid>().ok();
        if let Some(select) = node.get_untracked() {
            select.set_value(&untrack(value));
        }
        // The empty choice takes the link away from the tied campaign.
        let Some(campaign_id) = picked.or_else(|| selected.get_untracked()) else {
            return;
        };
        let body = EvalPlanLinkInput {
            approved_version_id: Some(version.get_untracked()),
            campaign_id,
            plan_key: None,
            remove_approved: Some(picked.is_none()),
            tool: placement,
        };
        save.send(
            async move |api| api.set_evaluation_plan_link(project, &body).await,
            |queries, key, ()| queries.approved_plan_linked(key),
            || {},
        );
    };
    let option = move |row: Campaign| {
        let id = row.id;
        let other = move || selected.get().is_some_and(|selected| selected != id);
        view! {
            <option value=id.to_string() disabled=other>
                {row.name}" · "{row.account}" · №"" "{row.number}
            </option>
        }
    };
    let some = Memo::new(move |_| rows.with(|rows| !rows.is_empty()));
    let choice = move || {
        if !some.get() {
            return view! { <p class="text-ink-muted">{tk("noCampaign")}</p> }.into_any();
        }
        view! {
            <select node_ref=node class="w-full rounded-md border border-line bg-surface px-2 py-1 text-xs"
                aria-label=tk("campaign") disabled=move || save.pending.get() on:change=pick>
                <option value="">{tk("unlinked")}</option>
                <For each=move || rows.get() key=|row| (row.id, row.name.clone(), row.account.clone(), row.number.clone())
                    children=option />
            </select>
        }
        .into_any()
    };
    let refused = move || {
        // React never shows the server's own text for this save.
        let error = save.error.get();
        error.map(|_| view! { <Alert>{t("errors.generic")}</Alert> })
    };
    Some(move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <p role="status">{tk("loading")}</p> }.into_any();
        }
        view! { <div class="mt-2 flex flex-col gap-2">{choice}{refused}</div> }.into_any()
    })
}
