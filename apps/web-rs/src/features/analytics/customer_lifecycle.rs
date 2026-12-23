//! Read-only `LifecycleSummary` from `customer-lifecycle.tsx`, shown under the
//! Unit Economics calculator. The form is in `lifecycle_research.rs`.

use guru_contracts::{Distribution, LifecycleEntry, LifecycleMeasurement, LifecycleView, Uuid};
use guru_ui::{Alert, Skeleton};
use js_sys::{Array, Intl::NumberFormat, Object, Reflect};
use leptos::prelude::*;
use wasm_bindgen::JsValue;

use super::unit_economics_view::number;
use crate::i18n::t;
use crate::queries::use_api_queries;

const K: &str = "lifecycle";

pub(super) fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn wire<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

thread_local! {
    static PERCENT: NumberFormat = {
        let options = Object::new();
        Reflect::set(&options, &"style".into(), &"percent".into()).expect("percent style");
        Reflect::set(&options, &"maximumFractionDigits".into(), &2.into()).expect("percent digits");
        NumberFormat::new(&Array::of1(&JsValue::from_str("ru-RU")), &options)
    };
}

fn percent(value: f64) -> String {
    PERCENT.with(|format| {
        format
            .format()
            .call1(&JsValue::UNDEFINED, &value.into())
            .ok()
            .and_then(|text| text.as_string())
            .unwrap_or_default()
    })
}

/// JSX makes a text node of every piece of a line, and the browser shapes each
/// on its own: a line joined into one node has other pixels.
fn texts<const N: usize>(parts: [&dyn ToString; N]) -> [String; N] {
    parts.map(|part| part.to_string())
}

fn buckets(d: &Distribution, missing: &str) -> impl IntoView + use<> {
    let share = |count: u64| {
        if d.sample_size > 0 {
            format!("{count} ({})", percent(count as f64 / d.sample_size as f64))
        } else {
            missing.to_owned()
        }
    };
    texts([
        &"0: ",
        &share(d.same_day),
        &" · 1–3: ",
        &share(d.days_1_to_3),
        &" · 4–7:",
        &" ",
        &share(d.days_4_to_7),
        &" · 8–30: ",
        &share(d.days_8_to_30),
        &" · 31+:",
        &" ",
        &share(d.over_30),
    ])
}

fn measurement(
    m: LifecycleMeasurement,
    stage: Option<&'static str>,
    missing: String,
) -> impl IntoView {
    let distributions = [
        ("first_contact_to_lead", &m.first_contact_to_lead),
        ("first_contact_to_order", &m.first_contact_to_order),
        ("first_contact_to_payment", &m.first_contact_to_payment),
        ("first_to_repeat", &m.first_to_repeat),
    ]
    .into_iter()
    .filter(|(name, _)| match stage {
        None => true,
        Some("ask") => *name == "first_contact_to_lead",
        Some("act") => matches!(*name, "first_contact_to_order" | "first_contact_to_payment"),
        Some("advocate") => *name == "first_to_repeat",
        Some(_) => false,
    })
    .map(|(name, d)| {
        let p50 = d.p50_days.clone().unwrap_or_else(|| missing.clone());
        let p75 = d.p75_days.clone().unwrap_or_else(|| missing.clone());
        view! {
            <div>
                <dt>{tk(name)}</dt>
                <dd>{texts([&"P50 ", &p50, &" · P75 ", &p75, &" ", &"· N=", &d.sample_size])}</dd>
                <dd class="text-xs text-ink-muted">{buckets(d, &missing)}</dd>
            </div>
        }
    })
    .collect_view();
    let values = [
        ("contacts_per_customer", &m.contacts_per_customer),
        ("repeat_rate", &m.repeat_rate),
        ("historical_revenue_ltv", &m.historical_revenue_ltv),
        (
            "historical_contribution_ltv",
            &m.historical_contribution_ltv,
        ),
    ]
    .into_iter()
    .filter(|(name, _)| match stage {
        None => true,
        Some("ask") => *name == "contacts_per_customer",
        Some("advocate") => *name != "contacts_per_customer",
        Some(_) => false,
    })
    .map(|(name, value)| {
        let text = match value {
            None => missing.clone(),
            Some(value) if name == "repeat_rate" => percent(number(value)),
            Some(value) if name == "contacts_per_customer" => {
                format!("{value} · N={}", m.linked_customers)
            }
            Some(value) => match (&m.currency, name.starts_with("historical_")) {
                (Some(currency), true) if !currency.is_empty() => format!("{value} {currency}"),
                _ => value.clone(),
            },
        };
        view! { <div><dt>{tk(name)}</dt><dd>{text}</dd></div> }
    })
    .collect_view();
    let channel = wire(&m.channel);
    view! {
        <div class="rounded border border-line p-3">
            <h4 class="font-medium">{texts([&t(&format!("evaluation.tools.{channel}.label")), &" · ", &m.cohort_start, &" —", &" ", &m.cohort_end])}</h4>
            <p>{texts([&tk("linked"), &" ", &m.linked_customers, &" · ", &tk("pending"), &" ", &m.pending_customers, &" · ", &tk("incomplete"), &" ", &m.incomplete_customers])}</p>
            <dl class="grid gap-1 sm:grid-cols-2">{distributions}{values}</dl>
            <p>{texts([&tk("observed"), &" ", &m.observed_customers, &" · ", &m.horizon_days, &" ", &tk("days")])}</p>
            <p class="text-xs text-ink-muted">{m.source_labels.join(" · ")}</p>
        </div>
    }
}

pub(super) fn measurements(
    entry: LifecycleEntry,
    data: &LifecycleView,
    stage: Option<&'static str>,
) -> impl IntoView {
    let missing = tk("unknown");
    let research = &entry.research;
    let segment = data
        .segments
        .iter()
        .find(|s| s.id == research.segment_id)
        .map(|s| s.name.clone())
        .unwrap_or_else(|| research.segment_id.to_string());
    let job = research.jtbd_id.map(|id| {
        let name = data
            .jobs
            .iter()
            .find(|j| j.id == id)
            .map(|j| j.name.clone())
            .unwrap_or_else(|| id.to_string());
        format!(" · {name}")
    });
    let advocate = stage.is_none_or(|stage| stage == "advocate");
    let actions = advocate.then(|| {
        research
            .actions
            .iter()
            .map(|action| {
                let when =
                    action
                        .date
                        .map(|d| d.to_string())
                        .unwrap_or_else(|| match &action.period {
                            Some(period) => format!("{}–{} {}", period.min, period.max, tk("days")),
                            None => missing.clone(),
                        });
                view! {
                    <p class="text-xs">{texts([
                        &tk(&wire(&action.relationship)), &" · ", &action.trigger, &" ·", &" ",
                        &action.offer, &" · ", &action.channel, &" ·", &" ", &when, &" ", &"· ",
                        &action.economic_goal, &" · ", &action.restriction,
                    ])}</p>
                }
            })
            .collect_view()
    });
    let empty = entry
        .measurements
        .is_empty()
        .then(|| view! { <p class="text-ink-muted">{missing.clone()}</p> });
    let forecast = entry.forecast.as_ref().filter(|_| advocate).map(|f| {
        view! {
            <p>{texts([
                &tk("forecast"), &" (", &f.horizon_days, &" ", &tk("days"), &"):", &" ",
                &tk("expected_revenue"), &" ", &f.expected_revenue, &" ·", &" ",
                &tk("expected_contribution"), &" ", f.expected_contribution.as_ref().unwrap_or(&missing),
            ])}</p>
        }
    });
    let header = texts([
        &research.source,
        &" · ",
        &research.source_date,
        &" ·",
        &" ",
        &tk(&wire(&research.kind)),
        &" ·",
        &" ",
        &tk(&wire(&research.confidence)),
    ]);
    let rows = entry
        .measurements
        .iter()
        .cloned()
        .map(|m| measurement(m, stage, missing.clone()))
        .collect_view();
    view! {
        <div class="flex flex-col gap-2 text-sm">
            <p class="font-medium">{segment}{job}</p>
            <p>{header}</p>
            {actions}
            {empty}
            {rows}
            {forecast}
        </div>
    }
}

#[component]
pub fn LifecycleSummary(
    project: Uuid,
    product: Option<Uuid>,
    #[prop(optional)] stage: Option<&'static str>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .lifecycle
        .observe(move || cache.company_product_key(Some(project), product));
    (move || {
        if let Some(error) = query.error() {
            let message = error
                .server_message()
                .map(str::to_owned)
                .unwrap_or_else(|| t("errors.generic"));
            return view! { <Alert>{message}</Alert> }.into_any();
        }
        let Some(data) = query.data() else {
            return view! { <Skeleton class_name="h-12" /> }.into_any();
        };
        let body = if data.entries.is_empty() {
            view! { <p class="text-sm text-ink-muted">{tk("unknown")}</p> }.into_any()
        } else {
            data.entries
                .iter()
                .cloned()
                .map(|entry| measurements(entry, &data, stage))
                .collect_view()
                .into_any()
        };
        view! {
            <section class="flex flex-col gap-2 rounded border border-line p-3">
                <h4 class="font-medium">{tk("title")}</h4>
                {body}
            </section>
        }
        .into_any()
    })
    .into_any()
}
