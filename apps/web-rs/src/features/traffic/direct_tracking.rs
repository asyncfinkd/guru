//! The counter and goal of the page against the settings of its campaigns in
//! Direct, read on request. Port of `product-direct-tracking.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{
    ProductDirectTracking, ProductDirectTrackingState, TrackingField, TrackingOmission,
    TrackingOmissionReason, Uuid,
};
use guru_ui::Alert;
use leptos::prelude::*;

use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;
use crate::queries::{DirectTrackingKey, use_api_queries};

fn tt(key: &str) -> String {
    t(&format!("traffic.productYandex.directTracking.{key}"))
}

fn campaign(id: &str) -> String {
    let key = "traffic.productYandex.directTracking.campaign";
    ta(key, &[("id", id)])
}

/// The API's own text, else that of this check.
fn failure_text(error: &ApiError) -> String {
    error
        .body()
        .map_or_else(|| tt("apiError"), |body| body.error.message.clone())
}

/// Nothing is read before the button. An answer belongs to the values in `key`.
#[component]
pub fn DirectTracking(
    project: Uuid,
    key: Memo<Option<DirectTrackingKey>>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let query = queries.direct_tracking.watch(move || key.get());
    let queries = StoredValue::new_local(queries);
    let fetching = query.fetching;
    let company =
        Memo::new(move |_| key.with(|k| k.as_ref().is_some_and(|k| k.scope.product_id.is_none())));
    let failure = Memo::new(move |_| query.failure());
    let result = Memo::new(move |_| {
        query
            .data()
            .filter(|_| !fetching.get() && failure.with(Option::is_none))
    });
    let check = move |_| {
        if let Some(key) = key.get_untracked() {
            let query = queries.with_value(|queries| queries.direct_tracking.clone());
            leptos::task::spawn_local(async move { query.refetch(key).await });
        }
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line p-2 text-xs">
            <button type="button"
                class="self-start rounded-lg border border-line px-3 py-1.5 disabled:opacity-50"
                disabled=move || disabled.get() || fetching.get() on:click=check>
                {move || tt(if fetching.get() { "checking" } else { "check" })}
            </button>
            {move || failure.get().map(|error| view! { <Alert>{failure_text(&error)}</Alert> })}
            {move || result.with(|result| result.as_ref().map(|result| results(project, company.get(), result)))}
        </div>
    }
    .into_any()
}

/// The same, read by itself and only shown once there is an answer.
#[component]
pub fn TrackingEvidence(project: Uuid, key: Memo<Option<DirectTrackingKey>>) -> impl IntoView {
    let query = use_api_queries()
        .ok()?
        .direct_tracking
        .observe(move || key.get());
    let fetching = query.fetching;
    let failure = Memo::new(move |_| query.failure());
    let result = Memo::new(move |_| {
        let data = query.data();
        data.filter(|_| !fetching.get() && failure.with(Option::is_none))
    });
    let shown = Memo::new(move |_| result.with(Option::is_some) || failure.with(Option::is_some));
    Some(move || {
        shown.get().then(|| view! {
            <div class="flex flex-col gap-2 rounded-lg border border-line p-2 text-xs">
                {move || failure.get().map(|error| view! { <Alert>{failure_text(&error)}</Alert> })}
                {move || result.with(|result| result.as_ref().map(|result| results(project, true, result)))}
            </div>
        })
    })
}

fn results(project: Uuid, company: bool, result: &ProductDirectTracking) -> AnyView {
    let state = match result.state {
        ProductDirectTrackingState::Checked => None,
        ProductDirectTrackingState::NoCampaign if company => {
            Some(t("traffic.companyPageTraffic.noCampaign"))
        }
        state => Some(tt(state.as_str())),
    };
    let campaigns = result.campaigns.iter().map(|item| {
        view! {
            <div class="flex flex-col gap-1">
                <strong>{campaign(&item.campaign_id)}</strong>
                {field("counter", &item.counter)}
                {field("goal", &item.goal)}
            </div>
        }
    });
    view! {
        {state.map(|text| view! { <p role="status">{text}</p> })}
        {campaigns.collect_view()}
        {(!result.omissions.is_empty()).then(|| omissions(project, &result.omissions))}
    }
    .into_any()
}

/// The campaigns that were not checked, each reason once.
fn omissions(project: Uuid, items: &[TrackingOmission]) -> AnyView {
    let mut unique: Vec<&TrackingOmission> = Vec::new();
    for item in items {
        if !unique.contains(&item) {
            unique.push(item);
        }
    }
    let row = |item: &TrackingOmission| {
        let reason = tt(&format!("omission.{}", item.reason.as_str()));
        view! { <li>{campaign(&item.campaign_id)}" ·"{" "}{reason}</li> }
    };
    let rows = unique.into_iter().map(row).collect_view();
    let missing = items
        .iter()
        .any(|item| item.reason == TrackingOmissionReason::MissingFromPassport);
    view! {
        <div class="flex flex-col gap-1">
            <ul class="list-disc pl-5">{rows}</ul>
            {missing.then(|| view! {
                <a class="self-start text-accent underline" href=format!("/projects/{project}/passport")>
                    {tt("refreshPassport")}
                </a>
            })}
        </div>
    }
    .into_any()
}

fn field(label: &str, field: &TrackingField) -> AnyView {
    let actual = match field.actual.as_deref() {
        None => tt("unavailable"),
        Some([]) => tt("empty"),
        Some(values) => values.join(", "),
    };
    let expected = field.expected.clone().unwrap_or_else(|| tt("notSelected"));
    let values = ta(
        "traffic.productYandex.directTracking.values",
        &[
            ("label", &tt(label)),
            ("expected", &expected),
            ("actual", &actual),
        ],
    );
    view! { <p>{values}" "<strong>{tt(field.state.as_str())}</strong></p> }.into_any()
}
